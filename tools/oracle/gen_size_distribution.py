"""Generate independent size-distribution references; no crate code is invoked."""
import argparse
import functools
import importlib
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
formulas = importlib.import_module("formulas")
fixtures = importlib.import_module("gen_fixtures")
mirror = importlib.import_module("mirror")
NAMES = ("mean_q_ext", "mean_q_sca", "mean_q_abs")
@functools.cache
def node(x: float, re: float, im: float, *, single: bool) -> tuple:
    """Return O, X and the numpy mirror efficiencies at rounded inputs."""
    a, b, r = formulas.coefficients_o(mp.mpf(x), mp.mpc(re, im))
    oracle = formulas.sums(mp.mpf(x), a, b, r)[0]
    cross = formulas.x_values(x, complex(re, im), [])[2]
    if not np.isfinite(cross["q_ext"]):
        # Avoid complex Bessel overflow with equally scaled adjacent J orders.
        m = complex(re, im)
        n = np.arange(1, formulas.n_max(x) + 1)
        z = m * x
        with np.errstate(all="ignore"):
            d = scipy.special.jve(n - .5, z) / scipy.special.jve(n + .5, z) - n / z
        if not np.all(np.isfinite(d)):
            # Scaled J also underflows at high order; converge the ratio downward.
            ratio = 0j
            for order in range(int(abs(z)) + len(n) + 100, 0, -1):
                ratio = order / z - 1 / (ratio + order / z)
                if order <= len(n):
                    d[order - 1] = ratio
        p = x * scipy.special.spherical_jn(np.arange(len(n) + 1), x)
        xi = p + 1j * x * scipy.special.spherical_yn(np.arange(len(n) + 1), x)
        da, db = d / m + n / x, m * d + n / x
        a = (da * p[1:] - p[:-1]) / (da * xi[1:] - xi[:-1])
        b = (db * p[1:] - p[:-1]) / (db * xi[1:] - xi[:-1])
        ext = 2 * np.sum((2 * n + 1) * (a + b).real) / (x * x)
        sca = 2 * np.sum((2 * n + 1) * (abs(a)**2 + abs(b)**2)) / (x * x)
        cross = dict(zip(("q_ext", "q_sca", "q_abs"), (ext, sca, ext - sca), strict=True))
    typ = mirror.Typ(np.float32 if single else np.float64)
    a, b = mirror.coefficients(typ, x, complex(re, im))
    measured = mirror.sums(typ, x, a, b)[0]
    return tuple([values[k] for k in ("q_ext", "q_sca", "q_abs")]
                 for values in (oracle, cross, measured))
def case(xs: list, ws: list, m: complex, *, single: bool, albedo: bool = False) -> list:
    """Combine independent efficiencies and measure a rounding bound."""
    typ = np.float32 if single else np.float64
    xs, ws = list(map(typ, xs)), list(map(typ, ws))
    re, im = float(typ(m.real)), float(typ(m.imag))
    values = [node(float(x), re, im, single=single) for x in xs]
    outputs = []
    for route in range(3):
        cast = (mp.mpf, float, typ)[route]
        if albedo:
            outputs.append([values[0][route][1] / values[0][route][0]])
            continue
        weights = [cast(float(w)) for w in ws]
        weights = [w / max(weights) for w in weights]
        areas = [w * cast(float(x)) * cast(float(x)) for w, x in zip(weights, xs, strict=True)]
        outputs.append([sum((v[route][j] * w for v, w in zip(values, areas, strict=True)), cast(0))
                        / sum(areas, cast(0)) for j in range(3)])
    rows = []
    for j, name in enumerate(("single_scattering_albedo",) if albedo else NAMES):
        o, cross, measured = (v[j] for v in outputs)
        scale = max(abs(o), mp.mpf(1))
        units = abs(mp.mpf(float(measured)) - o) / (mp.mpf(fixtures.eps_of(single)) * scale)
        k = fixtures.pow2_at_least(float(units) * 4)
        assert abs(cross - float(o)) <= 1e-6 * float(scale), (xs, m, name, o, cross)
        args = [name, ",".join(map(str, map(float, xs))), ",".join(map(str, map(float, ws))),
                str(re), str(im), str(2 * formulas.n_max(float(max(xs))) + 1)]
        rows.append("\t".join([*args, str(o), str(cross), str(scale), str(k), "-"]))
    return rows
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    # Restore the original mpmath precision after generation.
    with mp.workdps(60):
        nodes, weights = np.polynomial.hermite.hermgauss(16)
        indices = [complex(1.33), complex(1.5, 0.01), complex(0.2, 3)]
        for single in (False, True):
            rows = []
            for i in range(20):
                rows += case([(.001, .1, 1, 10, 100)[i // 4]], [1],
                             [*indices, complex(4)][i % 4], single=single, albedo=True)
            for median in (.5, 5, 50):
                for sigma in (1.2, 1.5, 2):
                    xs = median * np.exp(np.sqrt(2) * np.log(sigma) * nodes)
                    for m in indices:
                        rows += case(list(xs), list(weights), m, single=single)
            for xs, ws in (([2], [3]), ([.5, 5], [1, 2]), ([.5, 5], [0, 1])):
                rows += case(xs, ws, indices[1], single=single)
            errors = [("", "", "1.5", "0", "100", "xs"),
                      ("1,2", "1", "1.5", "0", "100", "weights"),
                      ("nan", "1", "1.5", "0", "100", "x"),
                      ("1", "-1", "1.5", "0", "100", "weights"),
                      ("1", "inf", "1.5", "0", "100", "weights"),
                      ("1", "nan", "1.5", "0", "100", "weights"),
                      ("1", "1", "0", "0", "100", "m"),
                      ("1", "1", "1.5", "0", "0", "work"),
                      ("1", "0", "1.5", "0", "100", "NoValue")]
            for name in NAMES:
                rows += ["\t".join([name, *e[:5], "0", "0", "1", "0", e[5]]) for e in errors]
            rows += ["single_scattering_albedo\t1\t1\t1\t0\t100\t0\t0\t1\t0\tNoValue"]
            header = (f"# gen_size_distribution.py v1; date {args.date}; "
                      f"Python {platform.python_version()}; "
                      f"mpmath {mp.__version__}; numpy {np.__version__}; "
                      f"scipy {scipy.__version__}; dps 60\n"
                      "# function xs weights m_re m_im work O X scale k error (tab separated)\n"
                      "# Bound: |y-O| <= k eps scale; "
                      "k = power-of-two ceiling of max(16,4*mirror error/eps/scale).\n")
            suffix = "_f32" if single else ""
            path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
            (path / f"size_distribution{suffix}.tsv").write_text(header + "\n".join(rows) + "\n")
