"""Generate anomalous diffraction references; no crate code is invoked."""
import argparse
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
NAMES = ("anomalous_diffraction_q_ext", "anomalous_diffraction_q_abs")
XS = (1e-3, 1e-2, 0.1, 1, 10, 20, 100, 1e3, 1e4)
INDICES = (1.001, 1.05, 1.05 + 0.01j, 1.1 + 0.05j, 1.33, 1.5 + 0.1j, 0.8, 2 + 1j)


def k_o(w: complex) -> mp.mpc:
    """K(w) at the working precision of mpmath."""
    w = mp.mpc(w)
    if w == 0:
        return mp.mpc(0)
    e = mp.exp(-w)
    return mp.mpf(1) / 2 + e / w + (e - 1) / (w * w)


def k_mirror(w: complex, typ: type) -> complex:
    """Evaluate the method of the crate in numpy arithmetic of the given type."""
    ctyp = np.complex64 if typ is np.float32 else np.complex128
    w = ctyp(w)
    if abs(w) ** 2 < typ(0.25):
        term = w / typ(3)
        total = term
        for j in range(1, 60):
            term = term * w * typ(-(j + 2) / ((j + 1) * (j + 3)))
            total = total + term
            if abs(term) ** 2 <= float(np.finfo(typ).eps) ** 2 * abs(total) ** 2:
                break
        return total
    with np.errstate(all="ignore"):
        e = ctyp(np.exp(-w))
        return ctyp(typ(0.5) + e / w + (e - 1) / (w * w))


def args_of(name: str, x: object, m: object) -> tuple:
    """Return the factor and the argument w of K."""
    s = 2 * x
    if name.endswith("q_ext"):
        return 4, complex(s * m.imag, -s * (m.real - 1))
    return 2, complex(4 * x * m.imag, 0.0)


def mie(x: float, m: complex, name: str) -> float:
    """Return the full Mie efficiency for route X."""
    a, b, r = formulas.coefficients_o(mp.mpf(x), mp.mpc(m.real, m.imag))
    v = formulas.sums(mp.mpf(x), a, b, r)[0]
    return float(v["q_ext" if name.endswith("q_ext") else "q_abs"])


def row(name: str, x: float, m: complex, *, single: bool) -> str:
    """Return one data row."""
    typ = np.float32 if single else np.float64
    x, m = float(typ(x)), complex(float(typ(m.real)), float(typ(m.imag)))
    factor, w = args_of(name, mp.mpf(x), mp.mpc(m.real, m.imag))
    o = factor * mp.re(k_o(w))
    factor, wm = args_of(name, typ(x), complex(typ(m.real), typ(m.imag)))
    measured = factor * float(k_mirror(wm, typ).real)
    scale = abs(o) if o != 0 else mp.mpf(1)
    units = abs(mp.mpf(measured) - o) / (mp.mpf(fixtures.eps_of(single)) * scale)
    k = fixtures.pow2_at_least(float(units) * 4)
    cross = "-"
    if 20 <= x <= 100 and abs(m.real - 1) <= 0.1 and m.imag <= 0.05 and (
            name.endswith("q_ext") or m.imag > 0):
        y = mie(x, m, name)
        if abs(float(o) / y - 1) > 0.15:
            msg = f"ADA differs from Mie by more than 15 %: {name} {x} {m}"
            raise SystemExit(msg)
        cross = repr(y)
    return "\t".join([name, repr(x), repr(m.real), repr(m.imag), str(o), cross,
                      str(scale), str(k), "-"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(50):
        for single in (False, True):
            rows = [row(n, x, complex(m), single=single)
                    for n in NAMES for m in INDICES for x in XS]
            for n in NAMES:
                for x, re, im, err in (("0", "1.05", "0", "x"), ("-1", "1.05", "0", "x"),
                                       ("nan", "1.05", "0", "x"), ("inf", "1.05", "0", "x"),
                                       ("10", "0", "0", "m"), ("10", "-1", "0", "m"),
                                       ("10", "1.05", "-0.1", "m"), ("10", "nan", "0", "m")):
                    rows.append(f"{n}\t{x}\t{re}\t{im}\t0\t-\t1\t0\t{err}")
            header = (f"# gen_anomalous_diffraction.py v1; date {args.date}; "
                      f"Python {platform.python_version()}; mpmath {mp.__version__}; "
                      f"numpy {np.__version__}; scipy {scipy.__version__}; dps 50\n"
                      "# function x m_re m_im O X scale k error (tab separated)\n"
                      "# Bound: |y-O| <= k eps scale; X (full Mie) within 15 %; "
                      "k = power-of-two ceiling of max(16,4*mirror error/eps/scale).\n")
            suffix = "_f32" if single else ""
            path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
            out = path / f"anomalous_diffraction{suffix}.tsv"
            out.write_text(header + "\n".join(rows) + "\n")
