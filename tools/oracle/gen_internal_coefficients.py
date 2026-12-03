"""Generate internal-field references from Bessel definitions and a numpy mirror."""

import argparse
import importlib
import math
import runpy
import sys
from pathlib import Path
from types import SimpleNamespace

# Oracle dependencies are required at generation time, not by the offline gate.
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")

M = SimpleNamespace(**runpy.run_path(str(Path(__file__).with_name("mirror.py"))))


def mirror(dtype: type, x: float, index: complex) -> list[tuple[complex, complex]]:
    """Evaluate the recurrence in numpy scalars, independently of Rust."""
    T = dtype
    x, m = T(x), (T(index.real), T(index.imag))
    z = M.cscale(m, x)
    xf = float(x)
    nm = math.floor(xf + 8.0 * float(np.cbrt(np.float64(xf))) + 3.0)
    up = math.floor(x)
    dz, dr = {}, {}
    v, r = (T(0), T(0)), T(0)
    for n in range(M.start_index(nm, T(np.hypot(z[0], z[1]))), 0, -1):
        if n <= nm:
            dz[n] = v
        nz = M.cdiv((T(n), T(0)), z)
        v = M.csub(nz, M.cdiv((T(1), T(0)), M.cadd(v, nz)))
    for n in range(M.start_index(nm, x), 0, -1):
        if n <= nm:
            dr[n] = r
        nx = T(n) / x
        r = nx - T(1) / (r + nx)
    s, co = T(np.sin(x)), T(np.cos(x))
    p0, h0, p1, h1 = s, co, s / x - co, co / x + s
    pm = (T(np.sin(z[0])) * T(np.cosh(float(z[1]))),
          T(np.cos(z[0])) * T(np.sinh(float(z[1]))))
    result = []
    for n in range(1, nm + 1):
        nt = T(n)
        if n >= 2:
            k = T(2 * n - 1) / x
            p0, p1 = p1, k * p1 - p0 if n <= up else p1 / (dr[n] + nt / x)
            h0, h1 = h1, k * h1 - h0
        elif up < 1:
            p1 = p0 / (dr[1] + T(1) / x)
        dn, xi = dz[n], (p1, -h1)
        pm = M.cdiv(pm, M.cadd(dn, M.cdiv((nt, T(0)), z)))
        dx = M.csub((p0, -h0), M.cscale(xi, nt / x))
        dc = M.cmul(pm, M.csub(dx, M.cmul(M.cmul(m, dn), xi)))
        dd = M.cmul(pm, M.csub(M.cmul(m, dx), M.cmul(dn, xi)))
        result.append((complex(*M.cdiv((-m[1], m[0]), dc)),
                       complex(*M.cdiv((-m[1], m[0]), dd))))
    return result


def oracle(x: float, m: complex, n: int) -> tuple[complex, complex]:
    """Use half-integer Bessel values and derivatives at 60 digits (route O)."""
    x, m = mp.mpf(x), mp.mpc(m)
    z = m * x
    p = mp.sqrt(mp.pi * z / 2) * mp.besselj(n + mp.mpf("0.5"), z)
    dp = mp.sqrt(mp.pi * z / 2) * mp.besselj(n - mp.mpf("0.5"), z) - n * p / z
    def outgoing(order: int) -> complex:
        return mp.sqrt(mp.pi * x / 2) * (
            mp.besselj(order + mp.mpf("0.5"), x)
            + 1j * mp.bessely(order + mp.mpf("0.5"), x))
    xi = outgoing(n)
    dx = outgoing(n - 1) - n * xi / x
    return complex(1j * m / (p * dx - m * dp * xi)), complex(1j * m / (m * p * dx - dp * xi))


def cross(x: float, m: complex, n: int) -> tuple[complex, complex]:
    """Use scipy spherical Bessel values and derivatives (route X)."""
    z = m * x
    jn, yn = special.spherical_jn, special.spherical_yn
    p = z * jn(n, z)
    dp = jn(n, z) + z * jn(n, z, derivative=True)
    xi = x * (jn(n, x) + 1j * yn(n, x))
    dx = (jn(n, x) + 1j * yn(n, x)
          + x * (jn(n, x, derivative=True) + 1j * yn(n, x, derivative=True)))
    return complex(1j * m / (p * dx - m * dp * xi)), complex(1j * m / (m * p * dx - dp * xi))


def generate(dtype: type, date: str) -> None:
    """Write value rows and ordered input errors for one float type."""
    eps = np.finfo(dtype).eps
    lines = [(f"# generator: gen_internal_coefficients.py 1.0; python {sys.version.split()[0]}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
             f"date {date}; precision 60 digits; bound |y-o| <= k eps scale; "
             "scale=max(|c|,|d|,1e-300); k=max(64,next_power_of_two(4*mirror_error/(eps*scale)))"),
             "# function x mr mi n error c_re c_im d_re d_im xc_re xc_im xd_re xd_im k scale"]
    for seed in (1e-3, 0.01, 0.1, 0.5, 1.0, 3.0, 10.0, 100.0):
        x = float(dtype(seed))
        for index in (1.01, 1.33, 1.5 + 0.01j, 2 + 1j, 4, 0.75, 0.2 + 3j):
            m = complex(float(dtype(index.real)), float(dtype(index.imag)))
            args = ["internal_coefficients", repr(x), repr(m.real), repr(m.imag)]
            with np.errstate(all="ignore"):
                values = mirror(dtype, x, m)
            if not all(math.isfinite(abs(v)) for pair in values for v in pair):
                lines.append("\t".join([*args, "1", "NoValue", *(["0"] * 10)]))
                continue
            nm = math.floor(x + 8.0 * float(np.cbrt(np.float64(x))) + 3.0)
            for n in sorted({1, 2, 5, nm}):
                if n > len(values):
                    continue
                o, v = oracle(x, m, n), cross(x, m, n)
                scale = max(1e-300, *map(abs, o))
                assert max(abs(a - b) for a, b in zip(o, v, strict=True)) <= 1e-6 * scale
                ratio = max(abs(a - b) for a, b in zip(o, values[n - 1], strict=True))
                k = max(64, 2 ** math.ceil(math.log2(max(1, 4 * ratio / (eps * scale)))))
                fields = [part for y in (*o, *v) for part in (float(y.real), float(y.imag))]
                row = [*args, str(n), "-", *map(repr, fields), str(k), repr(scale)]
                lines.append("\t".join(row))
    for x, re, im, error in (("nan", "-1", "0", "x"), ("0", "1", "0", "x"),
                             ("1", "-1", "0", "m"), ("1", "0", "0", "m"),
                             ("1", "1", "0", "c"), ("1", "1", "0", "d"),
                             ("100", "1", "100", "NoValue")):
        lines.append("\t".join(["internal_coefficients", x, re, im, "1", error, *(["0"] * 10)]))
    suffix = "_f32" if dtype is np.float32 else ""
    Path(f"tests/data/internal_coefficients{suffix}.tsv").write_text(
        "\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Generate both precisions with an explicit reproducible date."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        for dtype in (np.float64, np.float32):
            generate(dtype, date)


if __name__ == "__main__":
    main()
