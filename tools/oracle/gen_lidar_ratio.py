"""Generate lidar-ratio oracle and float-mirror fixtures; never calls crate code."""

import argparse
import datetime as dt
import importlib
import math
import platform
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
F = importlib.import_module("formulas")
M = importlib.import_module("mirror")
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")

CASES = [(x, m) for x in (1e-3, 0.1, 1.0, 5.0, 20.0, 100.0)
         for m in ((1.33, 0.0), (1.5, 0.01), (1.33, 0.5), (2.0, 1.0))]


def calculate(x: float, re: float, im: float, single: bool) -> tuple[float, float, float, int]:
    """Return high precision oracle, float mirror, scale and bound multiplier."""
    if single:
        x, re, im = map(lambda v: float(np.float32(v)), (x, re, im))
    with mp.workdps(50):
        a, b, r = F.coefficients_o(mp.mpf(x), mp.mpc(re, im))
        values = F.sums(x, a, b, r)[0]
        oracle = 4 * mp.pi * values["q_ext"] / values["q_back"]
    ax, bx = F.coefficients_x(x, complex(re, im))
    n = np.arange(1, len(ax))
    c = 2 * n + 1
    ext = np.sum(c * (ax[1:] + bx[1:]).real)
    back = np.sum(c * (-1.0) ** n * (ax[1:] - bx[1:]))
    cross = float(8 * np.pi * ext / (abs(back) ** 2))
    T = M.Typ(np.float32 if single else np.float64)
    ma, mb = M.coefficients(T, x, complex(re, im))
    sums, _ = M.sums(T, x, ma, mb)
    mirror = float(T(4) * T(np.pi) * sums["q_ext"] / sums["q_back"])
    o, scale = float(oracle), max(abs(float(oracle)), 1e-300)
    eps = 2**-23 if single else 2**-52
    ratio = abs(mirror - o) / (eps * scale)
    k = max(16, 2 ** math.ceil(math.log2(max(1.0, ratio * 4))))
    if abs(cross - o) > 1e-6 * scale:
        raise ValueError(f"route X mismatch at {x}, {re}, {im}")
    return o, cross, scale, k


def main() -> None:
    """Write f64 and f32 lidar-ratio data tables."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    date = parser.parse_args().date
    out = Path(__file__).resolve().parents[2] / "tests" / "data"
    for single in (False, True):
        typ = "f32" if single else "f64"
        eps = 2**-23 if single else 2**-52
        rows = []
        for x, (re, im) in CASES:
            o, cross, scale, k = calculate(x, re, im, single)
            rows.append("\t".join(map(str, ("lidar_ratio", repr(x), repr(re), repr(im), "-",
                                                 repr(o), repr(scale), str(k), repr(cross)))))
        errors = [("nan", "1.5", "0", "InvalidInput:x"), ("1", "1.5", "-0.1", "InvalidInput:m"),
                  ("1", "1.5", "0", "InvalidInput:work")]
        rows.extend("\t".join(("lidar_ratio", x, re, im, err, "-", "-", "-", "-"))
                    for x, re, im, err in errors)
        header = (f"# generator: tools/oracle/gen_lidar_ratio.py 1.0; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
                  f"date {date}; precision 50; bound k eps scale (eps {eps})\n"
                  "# columns: function x m_re m_im error oracle scale k route_x")
        suffix = "_f32" if single else ""
        (out / f"lidar_ratio{suffix}.tsv").write_text(header + "\n" + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
