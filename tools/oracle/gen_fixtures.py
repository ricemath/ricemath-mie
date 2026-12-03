"""Writes the fixtures of ricemath-mie and their MANIFEST.

Run from the repository root (about 2 minutes; 4 worker processes):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the oracle series has not converged, when the
float mirror of a stated method gives no finite value where the oracle has one, or when a
grid point of `terms` is near an integer boundary.

Every grid value is an f32 value, so both files hold the same inputs and the same oracle
values; they differ in eps, in k and in the rows outside the range of f32.
"""

import argparse
from collections.abc import Callable
import hashlib
import importlib
import itertools
import math
import multiprocessing
import pathlib
import platform
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

# Oracle dependencies are required at generation time, not by the offline gate.
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")

VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
S_TOL = mp.mpf(10) ** -40  # largest difference of routes O and S, in units of the scale
X_DROP = 1e-6  # a route X value farther than X_DROP * scale from o is dropped
H = mp.mpf(2) ** -40  # relative step of the central differences of the condition scale


class GenError(Exception):
    """A check of the generator failed."""


def f32(v: float) -> float:
    """Round a value to the nearest f32 value, as a float."""
    return float(np.float32(v))


X_GRID = [f32(v) for v in [1e-6, 1e-3, 0.1, 0.5, 1.0, 2.0, math.pi, 5.0, 10.0, 10 * math.pi,
                           50.0, 100.0]]
X_BIG = [f32(2000.0), f32(1e4)]
M_GRID = [(1.33, 0.0), (1.5, 0.0), (1.5, 0.01), (1.5, 1.0), (1.01, 0.0), (0.2, 3.0), (10.0, 10.0),
          (4.0, 0.0), (0.75, 0.0)]
M_GRID = [(f32(a), f32(b)) for a, b in M_GRID]
BIG_CASES = {X_BIG[0]: [*M_GRID[:4], M_GRID[5]], X_BIG[1]: [M_GRID[0]]}
MU_GRID = [1.0, f32(math.cos(math.radians(1.0))), 0.5, 0.0, -0.5, -1.0]
X_MIN, X_MAX, M_ABS_MAX = 2.0 ** -20, 1e4, 1e3

COEF = ["coefficients"]
SUMS = ["q_ext", "q_sca", "q_abs", "q_back", "asymmetry", "q_pr"]
ANGLE = ["amplitude_s1", "amplitude_s2", "mueller_s11", "mueller_s12", "mueller_s33",
         "mueller_s34", "phase_function", "linear_polarization"]
RAYLEIGH = ["rayleigh_q_sca", "rayleigh_q_abs", "rayleigh_q_ext"]
PHYSICAL = ["size_parameter", "relative_index", "cross_section"]
COMPLEX_FNS = {"coefficients", "amplitude_s1", "amplitude_s2", "relative_index"}
COLUMNS = ["function", "a1", "a2", "a3", "a4", "n", "part", "error", "o_re", "o_im", "o_dec",
           "scale", "k", "x_re", "x_im"]

# The input error rows: (arguments, the name in InvalidInput).
BAD_X = [(0.0, "x"), (-1.0, "x"), (float("nan"), "x"), (float("inf"), "x"), (f32(2e4), "x"),
         (f32(1e-7), "x")]
BAD_M = [((f32(-0.1), 0.0), "m"), ((1.5, f32(-0.01)), "m"), ((float("nan"), 0.0), "m"),
         ((1.5, float("inf")), "m"), ((0.0, 0.0), "m"), ((2000.0, 0.0), "m")]
BAD_MU = [(1.5, "mu"), (f32(-1.0001), "mu"), (float("nan"), "mu")]


def _interpolate(left: float | tuple, right: float | tuple, fraction: float) -> float | tuple:
    """Return the f32 point between two grid points (a value or a tuple of values)."""
    if isinstance(left, tuple):
        return tuple(
            f32(a + (b - a) * fraction) for a, b in zip(left, right, strict=True)
        )
    return f32(left + (right - left) * fraction)


def dense_grid(points: list, density: int) -> list:
    """Keep the original f32 points and insert distinct points between adjacent pairs."""
    if density == 1 or len(points) < 2:
        return points
    result = list(points)
    seen = set(points)
    target = len(points) * density
    divisions = 2
    while len(result) < target:
        added = False
        for left, right in itertools.pairwise(points):
            for j in range(1, divisions, 2):
                fraction = j / divisions
                value = _interpolate(left, right, fraction)
                if value not in seen:
                    seen.add(value)
                    result.append(value)
                    added = True
                    if len(result) == target:
                        return result
        if not added:
            break  # All intervening f32 values have been sampled.
        divisions *= 2
    return result


def eps_of(*, is32: bool) -> float:
    """Return the unit rounding of the type."""
    return 2.0 ** -23 if is32 else 2.0 ** -52


def text(v: float | None) -> str:
    """Return the text of an argument ('-' for none)."""
    if v is None:
        return "-"
    return repr(float(v))


def cplx(v: object) -> complex:
    """Return an mpmath number as a complex float."""
    return complex(float(mp.re(v)), float(mp.im(v)))


def mag(v: object) -> float:
    """Return the modulus of an mpmath number."""
    return abs(cplx(v)) if isinstance(v, mp.mpc) else abs(float(v))


# ---- one (x, m) case, computed in a worker process ------------------------------------------
def all_values(x: float, coefs: tuple, angular: Callable, x_orders: float | None = None,
               density: int = 1) -> tuple:
    """Return every Mie value of the case: {(function, n, part, mu): value} and the term sizes."""
    a, b, r = coefs
    xo = x if x_orders is None else x_orders
    nm = F.n_max(xo)
    vals, terms = {}, {}
    for n in coef_orders(xo, nm, density):
        vals[("coefficients", n, "a", None)] = a[n]
        vals[("coefficients", n, "b", None)] = b[n]
        terms[("coefficients", n, "a", None)] = r[n]
        terms[("coefficients", n, "b", None)] = r[n]
    v, t, s_sca, t_sca = F.sums(x, a, b, r)
    for name in SUMS:
        vals[(name, None, None, None)] = v[name]
        terms[(name, None, None, None)] = t[name]
    for mu in dense_grid(MU_GRID, density):
        v, t = F.angle_values(x, a, b, r, mu, s_sca, t_sca, angular)
        for name in ANGLE:
            vals[(name, None, None, mu)] = v[name]
            terms[(name, None, None, mu)] = t[name]
    return vals, terms


def coef_orders(x: float, nm: int, density: int = 1) -> list:
    """Return the orders of the coefficient rows of a case."""
    want = [1, 2, 3, 5, 10, int(x // 2), int(x), nm - 1, nm]
    orders = sorted({n for n in want if 1 <= n <= nm})
    if density == 1:
        return orders
    target = min(nm, len(orders) * density)
    want = set(orders)
    while len(want) < target:
        ordered = sorted(want)
        left, right = max(itertools.pairwise(ordered), key=lambda pair: pair[1] - pair[0])
        want.add((left + right) // 2)
    return sorted(want)


def _perturbed_values(x: float, mm_args: tuple, no: int, density: int) -> dict:
    """Return the values of the perturbed cases of the condition scale: {(arg, f): values}."""
    mre, mim = mm_args
    perturb = [("x", 1 + H), ("x", 1 - H), ("re", 1 + H), ("re", 1 - H)]
    if mim != 0:
        perturb += [("im", 1 + H), ("im", 1 - H)]
    got = {}
    for arg, f in perturb:
        xx = mp.mpf(x) * f if arg == "x" else mp.mpf(x)
        mm = mp.mpc(mp.mpf(mre) * (f if arg == "re" else 1),
                    mp.mpf(mim) * (f if arg == "im" else 1))
        a_, b_, r_ = F.coefficients_s(xx, mm, dps=30, terms=no)
        with mp.workdps(30):
            got[(arg, f)] = all_values(xx, (a_, b_, r_), F.angular_o, x_orders=x,
                                       density=density)[0]
    return got


def _angle_condition(cond: dict, x: float, abr: tuple, density: int) -> None:
    """Add the angle terms of the condition scale to cond (inside the 30 digit context)."""
    a_, b_, r_ = abr
    _, _, s_sca, t_sca = F.sums(x, a_, b_, r_)
    for mu in dense_grid(MU_GRID, density):
        if mu == 0:
            continue
        lo = mp.mpf(mu) * (1 - H)
        hi = min(mp.mpf(mu) * (1 + H), 1) if mu > 0 else max(mp.mpf(mu) * (1 + H), -1)
        vl, _ = F.angle_values(x, a_, b_, r_, lo, s_sca, t_sca, F.angular_o)
        vh, _ = F.angle_values(x, a_, b_, r_, hi, s_sca, t_sca, F.angular_o)
        for name in ANGLE:
            cond[(name, None, None, mu)] += abs(vh[name] - vl[name]) * abs(mu) / abs(hi - lo)


def _condition_scale(x: float, mm_args: tuple, oracle: tuple, density: int) -> dict:
    """Return the condition scale: sum over the arguments of |arg * d value / d arg|."""
    ao, bo, ro, vo = oracle
    no = len(ao) - 1
    cond = {k: mp.mpf(0) for k in vo}
    got = _perturbed_values(x, mm_args, no, density)
    with mp.workdps(30):
        for arg in ["x", "re", "im"]:
            if (arg, 1 + H) in got:
                for k in cond:
                    cond[k] += abs(got[(arg, 1 + H)][k] - got[(arg, 1 - H)][k]) / (2 * H)
        _angle_condition(cond, x, (ao, bo, ro), density)
    return cond


def _x_values(x: float, m: complex, vo: dict, density: int) -> dict:
    """Return the route X (scipy, float64) value of each key of vo."""
    _, _, xv = F.x_values(x, m, dense_grid(MU_GRID, density))
    ax, bx = F.coefficients_x(x, m)
    xvals = {}
    for k in vo:
        name, n, part, mu = k
        if name == "coefficients":
            xvals[k] = (ax if part == "a" else bx)[n]
        elif mu is None:
            xvals[k] = xv[name]
        else:
            xvals[k] = xv[(name, mu)]
    return xvals


def _mirror_values(x: float, m: complex, vo: dict, density: int) -> dict:
    """Return the float mirror values of each key of vo: {is32: {key: value}}."""
    mir = {}
    for t in (np.float64, np.float32):
        T = M.Typ(t)
        a, b = M.coefficients(T, x, m)
        mv, s_sca_t = M.sums(T, x, a, b)
        vals = {}
        for k in vo:
            name, n, part, mu = k
            if name == "coefficients":
                vals[k] = (a if part == "a" else b)[n]
            elif mu is None:
                vals[k] = mv[name]
            else:
                vals[k] = None
        for mu in dense_grid(MU_GRID, density):
            av = M.angle(T, x, a, b, mu, s_sca_t)
            for name in ANGLE:
                vals[(name, None, None, mu)] = av[name]
        mir[T.f32] = vals
    return mir


def _case_rows(case_data: tuple, x: float, m: complex) -> list:
    """Return (key, o, scale, mirror errors, route X value) for each key of the case."""
    vo, scale, xvals, mir = case_data
    out = []
    for k in vo:
        o = vo[k]
        xk = xvals[k]
        xc = complex(xk) if xk is not None else None
        if xc is not None and (not np.isfinite(xc) or abs(xc - cplx(o)) > X_DROP * scale[k]):
            xc = "drop"
        errs = {}
        for is32, vals in mir.items():
            y = vals[k]
            yc = complex(float(y[0]), float(y[1])) if isinstance(y, tuple) else complex(float(y), 0)
            if not np.isfinite(yc):
                msg = f"mirror gives no value: {k} x={x} m={m} f32={is32}"
                raise GenError(msg)
            errs[is32] = abs(yc - cplx(o)) / float(scale[k]) / eps_of(is32=is32)
        out.append((k, o, float(scale[k]), errs, xc))
    return out


def case(job: tuple) -> tuple:
    """Compute one (x, m) case in a worker process."""
    x, (mre, mim), density = job
    m = complex(mre, mim)
    mp.mp.dps = F.DPS
    # The oracle arrays hold mpmath numbers at n >= 1; index 0 is unused.
    ao, bo, ro = F.coefficients_o(x, m)
    no = len(ao) - 1
    # convergence of the oracle series: the last 10 terms are below 1e-40 of the term sizes
    size = sum((2 * n + 1) * (abs(ao[n]) + abs(bo[n])) for n in range(1, no + 1))
    tail = sum((2 * n + 1) * (abs(ao[n]) + abs(bo[n])) for n in range(no - 9, no + 1))
    if tail > mp.mpf(10) ** -40 * size:
        msg = f"oracle series not converged at x={x} m={m}: {mp.nstr(tail / size, 3)}"
        raise GenError(msg)
    vo, to = all_values(x, (ao, bo, ro), F.angular_o, density=density)
    as_, bs, rs = F.coefficients_s(x, m, terms=no)
    vs, _ = all_values(x, (as_, bs, rs),
                       F.angular_s if no <= F.S_ANGULAR_MAX else F.angular_o, density=density)
    cond = _condition_scale(x, (mre, mim), (ao, bo, ro, vo), density)
    scale = {k: max(mag(vo[k]) + mag(cond[k]), mag(to[k])) for k in vo}
    s_diff = max(mag(vo[k] - vs[k]) / scale[k] for k in vo)
    if s_diff > S_TOL:
        msg = f"routes O and S differ at x={x} m={m}: {s_diff}"
        raise GenError(msg)
    xvals = _x_values(x, m, vo, density)
    mir = _mirror_values(x, m, vo, density)
    out = _case_rows((vo, scale, xvals, mir), x, m)
    return (x, (mre, mim)), out, float(s_diff)


# ---- the rows --------------------------------------------------------------------------
def row(function: str, args: list, **fields: object) -> dict:
    """Return a fixture row; fields: n, part, error, o, scale, k, x (default none, error '-')."""
    values = {"n": None, "part": None, "error": "-", "o": None, "scale": None, "k": None,
              "x": None}
    values.update(fields)
    return {"function": function, "args": [*list(args), *([None] * (4 - len(args)))], **values}


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two that is at least v and at least 16."""
    k = 16
    while k < v:
        k *= 2
    return k


def bad_rows(function: str, *, angle: bool = False, xs_only: bool = False) -> list:
    """Return the input error rows of a function."""
    mu_arg = [0.5] if angle else []
    rows = [
        row(function, [bx] if xs_only else [bx, 1.5, 0.0, *mu_arg], error=f"InvalidInput:{name}")
        for bx, name in BAD_X
    ]
    if xs_only:
        return rows
    rows += [row(function, [1.0, re_, im_, *mu_arg], error=f"InvalidInput:{name}")
             for (re_, im_), name in BAD_M]
    if angle:
        rows += [row(function, [1.0, 1.5, 0.0, mu], error=f"InvalidInput:{name}")
                 for mu, name in BAD_MU]
    return rows


def mie_rows(results: list) -> tuple:
    """Return the rows of the Mie functions for both types ({is32: [rows]}) and worst errors."""
    by_type = {False: [], True: []}
    worst = {}
    for (x, (mre, mim)), out, _ in results:
        kmax = {False: {}, True: {}}
        for (name, *_), o, _scale, errs, _xc in out:
            for t in (False, True):
                if not in_range(o, is32=t):
                    continue
                kmax[t][name] = max(kmax[t].get(name, 0.0), errs[t])
                w = worst.setdefault((name, t), (0.0, None))
                if errs[t] > w[0]:
                    worst[(name, t)] = (errs[t], f"x={x:g} m={mre:g}+{mim:g}i")
        for t in (False, True):
            for (name, n, part, mu), o, scale, _errs, xc in out:
                args = [x, mre, mim, *([mu] if mu is not None else [])]
                k = pow2_at_least(4 * kmax[t].get(name, 0.0))
                by_type[t].append(row(name, args, n=n, part=part, o=o, scale=scale, k=k,
                                      x=None if xc == "drop" else xc))
    return by_type, worst


def terms_rows(density: int = 1) -> list:
    """Return the rows of terms and work_len."""
    rows = []
    for x in dense_grid(X_GRID + X_BIG, density):
        v = mp.mpf(x) + 8 * mp.cbrt(mp.mpf(x)) + 3
        if abs(v - mp.nint(v)) < 1e-6 and x != 1.0:
            msg = f"terms: x={x} is near an integer boundary"
            raise GenError(msg)
        nm = F.n_max(x)
        rows.append(row("terms", [x], o=mp.mpf(nm), scale=float(nm), k=16, x=float(nm)))
        rows.append(row("work_len", [x], o=mp.mpf(2 * nm), scale=float(2 * nm), k=16,
                        x=float(2 * nm)))
    return rows + bad_rows("terms", xs_only=True) + bad_rows("work_len", xs_only=True)


def _rayleigh_condition(x: float, mm_args: tuple, o: dict) -> dict:
    """Return the condition scale of the Rayleigh values."""
    mre, mim = mm_args
    cond = {k: mp.mpf(0) for k in o}
    for arg in ["x", "re", "im"]:
        if arg == "im" and mim == 0:
            continue
        vals = []
        for f in (1 + H, 1 - H):
            xx = mp.mpf(x) * f if arg == "x" else mp.mpf(x)
            mm = mp.mpc(mp.mpf(mre) * (f if arg == "re" else 1),
                        mp.mpf(mim) * (f if arg == "im" else 1))
            vals.append(F.rayleigh(xx, mm))
        for k in cond:
            cond[k] += abs(vals[0][k] - vals[1][k]) / (2 * H)
    return cond


def _rayleigh_case(x: float, mre: float, mim: float) -> list:
    """Return the (name, x, mre, mim, o, scale, errors, route X value) tuples of one case."""
    m = complex(mre, mim)
    o = F.rayleigh(x, m)
    s = F.rayleigh_s(x, m)
    xv = F.rayleigh_x(x, m)
    cond = _rayleigh_condition(x, (mre, mim), o)
    found = []
    for name in RAYLEIGH:
        sc = abs(o[name]) + cond[name]
        if sc and abs(o[name] - s[name]) > S_TOL * sc:
            msg = f"{name}: routes O and S differ at x={x} m={m}"
            raise GenError(msg)
        errs = {}
        for t in (np.float64, np.float32):
            T = M.Typ(t)
            y = float(M.rayleigh(T, x, m)[name])
            errs[T.f32] = (0.0 if sc == 0 and y == 0
                           else abs(y - float(o[name])) / float(sc) / eps_of(is32=T.f32))
        xx = xv[name] if abs(xv[name] - float(o[name])) <= X_DROP * float(sc) else None
        found.append((name, x, mre, mim, o[name], float(sc), errs, xx))
    return found


def rayleigh_rows(density: int = 1) -> tuple:
    """Return the Rayleigh rows for both types and the worst mirror errors."""
    rows = []
    worst = {}
    xs = [f32(v) for v in [1e-6, 1e-3, 0.01, 0.1, 0.5, 1.0, 10.0]]
    for x in dense_grid(xs, density):
        for mre, mim in dense_grid([*M_GRID, (f32(0.0), f32(math.sqrt(2.0)))], density):
            rows += _rayleigh_case(x, mre, mim)
    out = {False: [], True: []}
    for t in (False, True):
        kmax = {}
        for name, x, mre, mim, o, _sc, errs, _xx in rows:
            if not in_range(o, is32=t):
                continue
            kmax[name] = max(kmax.get(name, 0.0), errs[t])
            w = worst.setdefault((name, t), (0.0, None))
            if errs[t] > w[0]:
                worst[(name, t)] = (errs[t], f"x={x:g} m={mre:g}+{mim:g}i")
        for name, x, mre, mim, o, sc, _errs, xx in rows:
            out[t].append(row(name, [x, mre, mim], o=o, scale=sc,
                              k=pow2_at_least(4 * kmax.get(name, 0.0)), x=xx))
        for name in RAYLEIGH:
            out[t] += [row(name, [bx, 1.5, 0.0], error=f"InvalidInput:{en}")
                       for bx, en in BAD_X[:4]]
            out[t] += [row(name, [1.0, re_, im_], error=f"InvalidInput:{en}")
                       for (re_, im_), en in BAD_M]
    return out, worst


def _physical_tables() -> tuple:
    """Return the grid, the exact formulas and the error cases of the physical functions."""
    grid = {
        "size_parameter": [(f32(r), f32(w), f32(nm)) for r in [1e-9, 5e-7, 1e-3, 2.5]
                           for w in [4e-7, 5.5e-7, 1e-2] for nm in [1.0, 1.33]],
        "relative_index": [(f32(a), f32(b), f32(nm))
                           for a, b in [(1.5, 0.0), (1.5, 0.01), (0.2, 3.0)]
                           for nm in [1.0, 1.33, 1.5]],
        "cross_section": [(f32(q), f32(r)) for q in [0.0, 1e-20, 2.0, 3.9]
                          for r in [1e-9, 5e-7, 2.5]],
    }
    exact = {
        "size_parameter": lambda a: 2 * mp.pi * a[0] * a[2] / a[1],
        "relative_index": lambda a: mp.mpc(a[0], a[1]) / a[2],
        "cross_section": lambda a: a[0] * mp.pi * a[1] ** 2,
    }
    bad = {
        "size_parameter": [((0.0, 5e-7, 1.0), "radius"), ((float("nan"), 5e-7, 1.0), "radius"),
                           ((1e-6, -1.0, 1.0), "wavelength"),
                           ((1e-6, float("inf"), 1.0), "wavelength"),
                           ((1e-6, 5e-7, 0.0), "n_medium"),
                           ((1e-6, 5e-7, float("nan")), "n_medium")],
        "relative_index": [((-1.0, 0.0, 1.0), "m"), ((1.5, -0.1, 1.0), "m"),
                           ((float("nan"), 0.0, 1.0), "m"), ((1.5, 0.0, 0.0), "n_medium"),
                           ((1.5, 0.0, float("inf")), "n_medium")],
        "cross_section": [((-1.0, 1e-6), "q"), ((float("nan"), 1e-6), "q"),
                          ((1.0, 0.0), "radius"), ((1.0, float("inf")), "radius")],
    }
    return grid, exact, bad


def _physical_case(name: str, args: tuple, exact_fn: Callable) -> tuple:
    """Return (args, o, scale, errors, route X value) of one physical case."""
    am = [mp.mpf(v) for v in args]
    o = exact_fn(am)
    cond = mp.mpf(0)
    for i in range(len(am)):
        if am[i] == 0:
            continue
        hi = list(am)
        lo = list(am)
        hi[i] *= 1 + H
        lo[i] *= 1 - H
        cond += abs(exact_fn(hi) - exact_fn(lo)) / (2 * H)
    sc = abs(o) + cond
    errs = {}
    for t in (np.float64, np.float32):
        T = M.Typ(t)
        y = M.physical(T, name, args)
        yc = complex(float(y[0]), float(y[1])) if isinstance(y, tuple) else complex(float(y), 0)
        errs[T.f32] = abs(yc - cplx(o)) / float(sc) / eps_of(is32=T.f32) if sc else 0.0
    if name == "size_parameter":
        xx = 2 * np.pi * args[0] * args[2] / args[1]
    elif name == "relative_index":
        xx = complex(args[0], args[1]) / args[2]
    else:
        xx = args[0] * np.pi * args[1] ** 2
    return args, o, float(sc), errs, xx


def physical_rows(density: int = 1) -> tuple:
    """Return the rows of the physical functions for both types and the worst errors.

    The functions are size_parameter(radius, wavelength, n_medium),
    relative_index(m_re, m_im, n_medium) and cross_section(q, radius).
    """
    grid, exact, bad = _physical_tables()
    out = {False: [], True: []}
    worst = {}
    for name in PHYSICAL:
        rows = [_physical_case(name, args, exact[name])
                for args in dense_grid(grid[name], density)]
        for t in (False, True):
            kmax = max(r[3][t] for r in rows if in_range(r[1], is32=t))
            worst[(name, t)] = (kmax, "")
            for args, o, sc, _errs, xx in rows:
                out[t].append(row(name, args, o=o, scale=sc, k=pow2_at_least(4 * kmax), x=xx))
            for args, en in bad[name]:
                out[t].append(row(name, [f32(v) for v in args], error=f"InvalidInput:{en}"))
    return out, worst


# ---- writing ---------------------------------------------------------------------------
def in_range(o: object, *, is32: bool) -> bool:
    """Return False when a nonzero part of o is outside the normal range of the type."""
    if o is None:
        return True
    fi = np.finfo(np.float32 if is32 else np.float64)
    parts = (mp.re(o), mp.im(o)) if isinstance(o, mp.mpc) else (o,)
    return all(p == 0 or fi.tiny <= abs(p) <= fi.max for p in parts)


def _value_columns(r: dict, *, cx: bool) -> list:
    """Return the columns o_re o_im o_dec scale k x_re x_im of a row that has a value."""
    o = r["o"]
    if cx:
        o = mp.mpc(o)
        ore, oim = repr(float(mp.re(o))), repr(float(mp.im(o)))
        odec = mp.nstr(mp.re(o), 30) + ";" + mp.nstr(mp.im(o), 30)
    else:
        ore, oim, odec = repr(float(o)), "-", mp.nstr(o, 30)
    scale, k = repr(r["scale"]), str(r["k"])
    xv = r["x"]
    if xv is None:
        xre = xim = "-"
    elif cx:
        xre, xim = repr(complex(xv).real), repr(complex(xv).imag)
    else:
        xre, xim = repr(float(complex(xv).real)), "-"
    return [ore, oim, odec, scale, k, xre, xim]


def fmt_row(r: dict, *, is32: bool) -> str | None:
    """Return the text line of a row, or None when the value is outside the range of the type."""
    o = r["o"]
    if not in_range(o, is32):
        return None
    cx = r["function"] in COMPLEX_FNS
    columns = ["-"] * 7 if o is None else _value_columns(r, cx=cx)
    a = [text(v) for v in r["args"]]
    return "\t".join([r["function"], *a,
                      "-" if r["n"] is None else str(r["n"]), r["part"] or "-", r["error"],
                      *columns])


def header(counts: tuple, worst: dict, args: argparse.Namespace, *, is32: bool) -> list:
    """Return the header lines of a fixture file; counts: rows, s_diff, dropped, x_dropped."""
    n_rows, s_diff, dropped, x_dropped = counts
    eps = "2^-23" if is32 else "2^-52"
    w = ", ".join(f"{name} {e:.1f} ({where})" if where else f"{name} {e:.1f}"
                  for (name, t), (e, where) in sorted(worst.items()) if t == is32)
    return ([f"# density: {args.density}"] if args.density > 1 else []) + [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()}; "
         f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
         f"date {args.date}"),
        (f"# file: {'f32' if is32 else 'f64'} values of every function of the plan; "
         f"{n_rows} rows; eps = {eps}"),
        ("# inputs: every grid value is an f32 value (both files hold the same inputs); route O: "
         f"mpmath {mp.__version__} at {F.DPS} digits; an oracle value is the nearest binary64 "
         "value"),
        ("# columns: function a1 a2 a3 a4: the arguments in the order of the signature ('-': "
         "none); Mie functions: "
         "a1 = x, a2 = m_re, a3 = m_im, a4 = mu; n: the order of a coefficient row; part: a or b "
         "('-': none)"),
        ("# error: '-' (a value) or InvalidInput:<name> (Error::InvalidInput with that name); "
         "o_re o_im: the oracle "
         "value (o_im '-' for a real function); o_dec: 30 digits (re;im for a complex value)"),
        ("# route O check: |y - o| <= k * eps * scale (|y - o| is the modulus for a complex "
         "value). scale = max(|o| + "
         "sum over the arguments a of |a * d o / d a| (the condition: a relative rounding of an "
         "argument), the size of "
         "the terms of the stated series); the term sizes are in tools/oracle/formulas.py (sums, "
         "angle_values; "
         "|psi_n(x) / xi_n(x)| for a coefficient)"),
        ("# k: the smallest power of two >= 4 * (largest error of the float mirror of the stated "
         "method in this type, "
         "tools/oracle/mirror.py, in units of eps * scale) per function and case (x, m), at "
         "least 16"),
        ("# x_re x_im (route X): scipy.special spherical Bessel functions and numpy in float64 "
         "('-': none, or dropped: "
         f"farther than {X_DROP:g} * scale from o); check |y - x| <= k * eps * scale + |x - o|"),
        f"# largest difference of routes O and S (units of scale): {s_diff:.2e}",
        f"# largest error of the float mirror per function (units of eps * scale; case): {w}",
        (f"# rows not written because the value is outside the normal range of the type: "
         f"{dropped}; "
         f"x values dropped: {x_dropped}"),
    ]


def parse_args(argv: list | None = None) -> argparse.Namespace:
    """Validate density and destination before any oracle work or filesystem writes."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    p.add_argument("--jobs", type=int, default=4)
    p.add_argument("--density", type=int, default=1)
    p.add_argument("--out", type=pathlib.Path)
    args = p.parse_args(argv)
    if args.density < 1:
        p.error("--density must be a positive integer")
    if args.jobs < 1:
        p.error("--jobs must be a positive integer")
    if args.density > 1 and args.out is None:
        p.error("--out is required when --density is greater than 1")
    args.out = FIX if args.out is None else args.out.resolve()
    if args.density > 1 and (args.out == FIX or FIX in args.out.parents):
        p.error("dense output must be outside tests/fixtures/")
    return args


def _run_cases(args: argparse.Namespace) -> list:
    """Compute every (x, m) case in a pool of worker processes; stop (exit 1) on a failed check."""
    density = args.density
    indices = dense_grid(M_GRID, density)
    jobs = [(x, m, density) for x in dense_grid(X_GRID, density) for m in indices]
    jobs += [(x, m, density) for x in dense_grid(X_BIG, density)
             for m in dense_grid(BIG_CASES.get(x, [M_GRID[0]]), density)]
    jobs.sort(key=lambda j: -j[0])  # the large cases first
    try:
        with multiprocessing.Pool(args.jobs) as pool:
            results = pool.map(case, jobs, chunksize=1)
    except GenError as e:
        print(f"gen_fixtures: {e}", file=sys.stderr)
        sys.exit(1)
    results.sort(key=lambda r: (r[0][0], M_GRID.index(r[0][1]) if density == 1 else r[0][1]))
    return results


def _write_values(args: argparse.Namespace, tables: tuple, worst: dict) -> list:
    """Write the two value files; return [(file name, rows)]."""
    mie, ray, phys, s_diff, base = tables
    files = []
    for is32 in (False, True):
        rows = list(base)
        for name in COEF + SUMS + ANGLE:
            rows += [r for r in mie[is32] if r["function"] == name]
            angle = name in ANGLE
            rows += bad_rows(name, angle=angle)
        rows += ray[is32] + phys[is32]
        lines, dropped = [], 0
        for r in rows:
            t = fmt_row(r, is32=is32)
            if t is None:
                dropped += 1
            else:
                lines.append(t)
        x_dropped = sum(1 for r in rows if r["o"] is not None and r["x"] is None)
        name = "values_f32.tsv" if is32 else "values.tsv"
        counts = (len(lines), s_diff, dropped, x_dropped)
        out = header(counts, worst, args, is32=is32) + ["\t".join(COLUMNS)] + lines
        (args.out / name).write_text("\n".join(out) + "\n", encoding="utf-8")
        print(f"{name}: {len(lines)} rows; O-S {s_diff:.2e}; dropped {dropped}; "
              f"x dropped {x_dropped}")
        files.append((name, len(lines)))
    return files


def _write_manifest(args: argparse.Namespace, files: list) -> None:
    """Write the MANIFEST: the sha256 of each fixture file and of the generator sources."""
    sources = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
    m = ["# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a "
         "source file). "
         "Written by tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py."]
    for name, n in files:
        path = args.out / name
        shown = path.relative_to(ROOT) if args.out.is_relative_to(ROOT) else path
        m.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {n}  {shown}")
    for s in sources:
        m.append(f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}")
    (args.out / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


def main() -> None:
    """Generate the fixture files and the MANIFEST."""
    args = parse_args()
    density = args.density
    mp.mp.dps = F.DPS
    results = _run_cases(args)
    s_diff = max(r[2] for r in results)
    mie, worst = mie_rows(results)
    ray, w2 = rayleigh_rows(density)
    phys, w3 = physical_rows(density)
    worst.update(w2)
    worst.update(w3)
    args.out.mkdir(parents=True, exist_ok=True)
    base = terms_rows(density)
    files = _write_values(args, (mie, ray, phys, s_diff, base), worst)
    _write_manifest(args, files)


if __name__ == "__main__":
    main()
