"""Generate independent Rayleigh extension fixtures (routes O, S, X and mirror).

Run from the repository root with the oracle environment and a fixed date.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import importlib.util
import pathlib
import platform
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from formulas import Val
    from mirror import Pair, Real, Scalar
    from mirror import Typ as MirrorTyp

mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
ROOT = pathlib.Path(__file__).resolve().parents[2]


helpers = []
for name in ("formulas", "mirror"):
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / "oracle" / f"{name}.py")
    if spec is None or spec.loader is None:
        message = f"cannot load oracle helper {name}"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    helpers.append(module)
formulas, mirror = helpers
coefficients_o, coefficients_s, sums = (
    formulas.coefficients_o,
    formulas.coefficients_s,
    formulas.sums,
)
Typ, cadd, cdiv, cmul, cscale, cnorm = (
    mirror.Typ,
    mirror.cadd,
    mirror.cdiv,
    mirror.cmul,
    mirror.cscale,
    mirror.cnorm,
)

XS = [1e-6, 1e-4, 1e-3, 0.01, 0.05, 0.1]
MS = [1.33 + 0j, 1.5 + 0.01j, 2 + 1j, 10 + 10j, 0.5 + 3j]


def formula(x: Val, m: Val) -> tuple[Val, Val]:
    """Return the high-precision Rayleigh extension values."""
    m2 = m * m
    k = (m2 - 1) / (m2 + 2)
    back = 4 * x**4 * abs(k) ** 2
    ext = 4 * x * mp.im(k * (1 + x * x * k * (m**4 + 27 * m2 + 38) / (15 * (2 * m2 + 3)))) + mp.mpf(
        8
    ) / 3 * x**4 * mp.re(k * k)
    return back, ext


def mirror_values(T: MirrorTyp, x: Real, m: Pair) -> tuple[Scalar, Scalar]:
    """Mirror each Rayleigh operation in the selected scalar type."""
    x, m = T(x), (T(m[0]), T(m[1]))
    m2 = cmul(m, m)
    k = cdiv((m2[0] - T(1), m2[1]), (m2[0] + T(2), m2[1]))
    back = T(4) * x * x * x * x * cnorm(k)
    m4 = cmul(m2, m2)
    poly = cadd(cadd(m4, cscale(m2, T(27))), (T(38), T(0)))
    num = cmul(k, poly)
    den = (T(2) * m2[0] + T(3), T(2) * m2[1])
    corr = cadd((T(1), T(0)), cscale(cdiv(num, den), x * x / T(15)))
    lead = T(4) * x * cmul(k, corr)[1]
    scat = T(8 / 3) * x * x * x * x * cmul(k, k)[0]
    return back, lead + scat


def full_ext(x: Val, m: Val) -> tuple[Val, Val]:
    """Return full-series extinction from the independent O and S routes."""
    a, b, r = coefficients_o(x, m)
    o = sums(x, a, b, r)[0]["q_ext"]
    a, b, r = coefficients_s(x, m)
    s = sums(x, a, b, r)[0]["q_ext"]
    return o, s


def main() -> None:
    """Write the Rayleigh extension fixtures for both scalar types."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).astimezone().date().isoformat())
    args = parser.parse_args()
    mp.mp.dps = 60
    for suffix, cast, T, eps in [
        ("", float, Typ(np.float64), 2**-52),
        ("_f32", lambda v: float(np.float32(v)), Typ(np.float32), 2**-23),
    ]:
        header = (
            f"# generator: gen_rayleigh_more.py 1.0; python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            f"date {args.date}; precision 60; bound abs(y-o)<=k eps scale; "
            "route S relative truncation must decrease as x^2"
        )
        rows = [header, "function\tx\tm_re\tm_im\terror\to\tscale\tk"]
        for x0 in XS:
            for m0 in MS:
                x = mp.mpf(cast(x0))
                m = mp.mpc(cast(m0.real), cast(m0.imag))
                vals = formula(x, m)
                if x <= mp.mpf("0.01"):
                    full_o, full_s = full_ext(x, m)
                    rel = abs(vals[1] - full_o) / max(abs(full_o), mp.mpf("1e-100"))
                    rels = abs(vals[1] - full_s) / max(abs(full_s), mp.mpf("1e-100"))
                    if rels > max(rel * 1.01, mp.mpf(x) ** 2 * mp.mpf("100")):
                        message = f"route S second-order check failed at x={x}, m={m}"
                        raise ValueError(message)
                xv = T(x0)
                mv = (T(m0.real), T(m0.imag))
                mirrors = mirror_values(T, xv, mv)
                for name, oracle, mirror in zip(
                    ("rayleigh_q_back", "rayleigh_q_ext_second_order"), vals, mirrors, strict=True
                ):
                    o = float(oracle)
                    y = float(mirror)
                    err = abs(y - o)
                    scale = max(abs(o), 1e-300)
                    k = max(2, int(err / (eps * scale)) + 4)
                    rows.append(
                        f"{name}\t{float(xv):.17g}\t{float(mv[0]):.17g}\t{float(mv[1]):.17g}\t-\t"
                        f"{mp.nstr(oracle, 40)}\t{scale:.17g}\t{k}"
                    )
                rows.extend(
                    f"{name}\t0\t1.5\t0\tInvalidInput:x\t-\t-\t-"
                    for name in ("rayleigh_q_back", "rayleigh_q_ext_second_order")
                )
        (ROOT / "tests" / "data" / f"rayleigh_more{suffix}.tsv").write_text(
            "\n".join(rows) + "\n", encoding="utf-8"
        )


if __name__ == "__main__":
    main()
