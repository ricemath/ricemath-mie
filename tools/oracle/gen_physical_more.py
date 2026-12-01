"""Generate value and error fixtures for the extended physical helpers."""
import argparse
import datetime
import math
import sys
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy

FUNCTIONS = {
    "radius_from_size_parameter": (3, lambda a: a[0] * a[1] / (2 * mp.pi * a[2]), lambda a: a[0] * a[1] / (2 * np.pi * a[2])),
    "wavelength_from_size_parameter": (3, lambda a: 2 * mp.pi * a[1] * a[2] / a[0], lambda a: 2 * np.pi * a[1] * a[2] / a[0]),
    "efficiency_from_cross_section": (2, lambda a: a[0] / (mp.pi * a[1] * a[1]), lambda a: a[0] / (np.pi * a[1] * a[1])),
    "mass_extinction_coefficient": (3, lambda a: 3 * a[0] / (4 * a[1] * a[2]), lambda a: 3 * a[0] / (4 * a[1] * a[2])),
}
BAD = [("0", 0.0), ("-1", -1.0), ("nan", math.nan), ("inf", math.inf)]
VALUES = [1e-6, 1e-3, 0.1, 0.5, 1.0, 10.0, 1e3, 1e6]


def name_arg(function, index):
    return {
        "radius_from_size_parameter": ["x", "wavelength", "n_medium"],
        "wavelength_from_size_parameter": ["x", "radius", "n_medium"],
        "efficiency_from_cross_section": ["c", "radius"],
        "mass_extinction_coefficient": ["q_ext", "radius", "density"],
    }[function][index]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    date = parser.parse_args().date
    mp.mp.dps = 60
    out = Path("tests/data")
    for typ, eps in (("f64", 2**-52), ("f32", 2**-23)):
        path = out / ("physical_more.tsv" if typ == "f64" else "physical_more_f32.tsv")
        lines = [
            f"# generator: tools/oracle/gen_physical_more.py 1.0; python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}; precision 60; bound k eps scale",
            "# columns: function a1 a2 a3 error oracle scale k",
        ]
        for name, (count, formula_o, formula_x) in FUNCTIONS.items():
            for seed in VALUES:
                vals = [seed, seed * 0.73 + 1e-6, seed * 1.2 + 0.5][:count]
                if typ == "f32":
                    vals = [float(np.float32(v)) for v in vals]
                high_values = [mp.mpf(v) for v in vals]
                oracle = float(formula_o(high_values))
                if not math.isfinite(oracle):
                    args = [*map(repr, vals)] + (["-"] if count == 2 else [])
                    lines.append("\t".join([name, *args, "NoValue", "-", "-", "-"]))
                    continue
                mirror = float(np.float32(formula_x(np.array(vals, dtype=np.float32))) if typ == "f32" else formula_x(np.array(vals, dtype=np.float64)))
                scale = max(abs(oracle), 1e-300)
                ratio = abs(mirror - oracle) / (eps * scale)
                k = max(16, 2**math.ceil(math.log2(max(ratio * 4, 1))))
                lines.append("\t".join([name, *map(repr, vals), *(["-"] if count == 2 else []), "-", repr(oracle), repr(scale), repr(k)]))
            defaults = [1.0] * count
            for i in range(count):
                for label, bad in BAD:
                    vals = defaults.copy()
                    vals[i] = bad
                    # c and q_ext allow zero; record it as a value row, not an error.
                    if bad == 0.0 and name in ("efficiency_from_cross_section", "mass_extinction_coefficient") and i == 0:
                        args = [repr(v) if math.isfinite(v) else label for v in vals]
                        if count == 2:
                            args.append("-")
                        oracle = float(formula_o([mp.mpf(v) for v in vals]))
                        lines.append("\t".join([name, *args, "-", repr(oracle), repr(max(abs(oracle), 1e-300)), "16"]))
                        continue
                    args = [label if not math.isfinite(v) else repr(v) for v in vals]
                    if count == 2:
                        args.append("-")
                    lines.append("\t".join([name, *args, name_arg(name, i), "-", "-", "-"]))
            limit = float(np.finfo(np.float32 if typ == "f32" else np.float64).max)
            overflow = {
                "radius_from_size_parameter": [limit, limit, 1.0],
                "wavelength_from_size_parameter": [1e-6, limit, limit],
                "efficiency_from_cross_section": [limit, 1e-6],
                "mass_extinction_coefficient": [limit, 1e-6, 1e-6],
            }[name]
            if typ == "f32":
                overflow = [float(np.float32(v)) for v in overflow]
            args = [*map(repr, overflow)] + (["-"] if count == 2 else [])
            lines.append("\t".join([name, *args, "NoValue", "-", "-", "-"]))
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
