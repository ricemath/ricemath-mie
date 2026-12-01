"""Generate value and error fixtures for the extended physical helpers."""

import argparse
import datetime as dt
import math
import sys
from collections.abc import Callable
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy

FUNCTIONS = {
    "radius_from_size_parameter": (
        3, lambda a: a[0] * a[1] / (2 * mp.pi * a[2]),
        lambda a: a[0] * a[1] / (2 * np.pi * a[2]),
    ),
    "wavelength_from_size_parameter": (
        3, lambda a: 2 * mp.pi * a[1] * a[2] / a[0],
        lambda a: 2 * np.pi * a[1] * a[2] / a[0],
    ),
    "efficiency_from_cross_section": (
        2, lambda a: a[0] / (mp.pi * a[1] * a[1]),
        lambda a: a[0] / (np.pi * a[1] * a[1]),
    ),
    "mass_extinction_coefficient": (
        3, lambda a: 3 * a[0] / (4 * a[1] * a[2]),
        lambda a: 3 * a[0] / (4 * a[1] * a[2]),
    ),
}
BAD = [("0", 0.0), ("-1", -1.0), ("nan", math.nan), ("inf", math.inf)]
VALUES = [1e-6, 1e-3, 0.1, 0.5, 1.0, 10.0, 1e3, 1e6]
ARGUMENTS = {
    "radius_from_size_parameter": ["x", "wavelength", "n_medium"],
    "wavelength_from_size_parameter": ["x", "radius", "n_medium"],
    "efficiency_from_cross_section": ["c", "radius"],
    "mass_extinction_coefficient": ["q_ext", "radius", "density"],
}


def fields(name: str, vals: list[float], count: int) -> list[str]:
    """Format arguments, including unused fourth column for binary functions."""
    return [name, *map(repr, vals), *( ["-"] if count == 2 else [])]


def append_function(lines: list[str], name: str, count: int, formulas: tuple,
                    output: tuple[str, float]) -> None:
    """Append oracle values, argument errors, and one overflow case."""
    formula_o, formula_x = formulas
    typ, eps = output
    for seed in VALUES:
        vals = [seed, seed * 0.73 + 1e-6, seed * 1.2 + 0.5][:count]
        if typ == "f32":
            vals = [float(np.float32(v)) for v in vals]
        oracle = float(formula_o([mp.mpf(v) for v in vals]))
        if not math.isfinite(oracle):
            lines.append("\t".join([*fields(name, vals, count), "NoValue", "-", "-", "-"]))
            continue
        dtype = np.float32 if typ == "f32" else np.float64
        mirror = float(formula_x(np.array(vals, dtype=dtype)))
        scale = max(abs(oracle), 1e-300)
        ratio = abs(mirror - oracle) / (eps * scale)
        k = max(16, 2 ** math.ceil(math.log2(max(ratio * 4, 1))))
        row = [*fields(name, vals, count), "-", repr(oracle), repr(scale), repr(k)]
        lines.append("\t".join(row))
    append_errors(lines, name, count, formula_o)
    append_overflow(lines, name, count, typ)


def append_errors(lines: list[str], name: str, count: int,
                  formula_o: Callable[[list[mp.mpf]], mp.mpf]) -> None:
    """Append zero, negative, NaN, and infinity cases for each argument."""
    for i, arg_name in enumerate(ARGUMENTS[name]):
        for label, bad in BAD:
            vals = [1.0] * count
            vals[i] = bad
            allows_zero = name in ("efficiency_from_cross_section", "mass_extinction_coefficient")
            if bad == 0.0 and allows_zero and i == 0:
                args = fields(name, vals, count)
                oracle = float(formula_o([mp.mpf(v) for v in vals]))
                lines.append("\t".join([*args, "-", repr(oracle), repr(1e-300), "16"]))
            else:
                args = [name, *(label if j == i and not math.isfinite(v) else repr(v)
                                for j, v in enumerate(vals))]
                if count == 2:
                    args.append("-")
                lines.append("\t".join([*args, arg_name, "-", "-", "-"]))


def append_overflow(lines: list[str], name: str, count: int, typ: str) -> None:
    """Append finite inputs whose formula overflows the target type."""
    limit = float(np.finfo(np.float32 if typ == "f32" else np.float64).max)
    vals = {
        "radius_from_size_parameter": [limit, limit, 1.0],
        "wavelength_from_size_parameter": [1e-6, limit, limit],
        "efficiency_from_cross_section": [limit, 1e-6],
        "mass_extinction_coefficient": [limit, 1e-6, 1e-6],
    }[name]
    if typ == "f32":
        vals = [float(np.float32(v)) for v in vals]
    lines.append("\t".join([*fields(name, vals, count), "NoValue", "-", "-", "-"]))


def main() -> None:
    """Write f64 and f32 fixtures to tests/data."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    date = parser.parse_args().date
    mp.mp.dps = 60
    out = Path("tests/data")
    for typ, eps in (("f64", 2**-52), ("f32", 2**-23)):
        path = out / ("physical_more.tsv" if typ == "f64" else "physical_more_f32.tsv")
        header = (
            f"# generator: tools/oracle/gen_physical_more.py 1.0; python {sys.version.split()[0]}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            f"date {date}; precision 60; bound k eps scale"
        )
        lines = [
            header,
            "# columns: function a1 a2 a3 error oracle scale k",
        ]
        for name, (count, formula_o, formula_x) in FUNCTIONS.items():
            append_function(lines, name, count, (formula_o, formula_x), (typ, eps))
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
