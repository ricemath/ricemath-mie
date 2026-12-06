"""Generate fresh independent release checks; run with the local oracle environment."""

import argparse
import datetime as dt
import importlib
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
F: Any = importlib.import_module("formulas")
G: Any = importlib.import_module("gen_fixtures")
mp: Any = importlib.import_module("mpmath")
np: Any = importlib.import_module("numpy")
EXT = {
    p.stem: importlib.import_module(p.stem)
    for p in (ROOT / "tools/oracle").glob("gen_*.py")
}


def emit(
    name: str,
    args: list,
    value: object,
    scale: object,
    k: int = 16,
    *,
    cross: object = None,
    selection: tuple = (0, "-"),
) -> str:
    """Format a value with the same bound columns as the fixture reader."""
    z = complex(value)
    x = complex(cross) if cross is not None else None
    fields = [
        name,
        *[format(v, ".17g") for v in args],
        *["-"] * (4 - len(args)),
        str(selection[0]),
        selection[1],
        "-",
        format(z.real, ".17g"),
        format(z.imag, ".17g"),
        str(value),
        str(float(scale)),
        str(k),
        "-" if x is None else format(x.real, ".17g"),
        "-" if x is None else format(x.imag, ".17g"),
    ]
    return "\t".join(fields)


def extras(*, single: bool) -> list[str]:
    """Evaluate extension formulas and physical helpers independently of Rust."""
    cast = np.float32 if single else float
    rows = []
    for seed in (
        0.000137,
        0.0137,
        0.137,
        0.737,
        1.137,
        7.137,
        21.137,
        73.137,
        99.137,
        113.137,
    ):
        x, re, im = (float(cast(v)) for v in (seed, 1.473, 0.073))
        m = mp.mpc(re, im)
        a, b, r = F.coefficients_o(x, m)
        v, _, _, _ = F.sums(x, a, b, r)
        values = {
            "lidar_ratio": 4 * mp.pi * v["q_ext"] / v["q_back"],
            "single_scattering_albedo": v["q_sca"] / v["q_ext"],
        }
        for name, value in values.items():
            rows.append(emit(name, [x, re, im], value, max(abs(value), 1), 256))
        for name in ("mean_q_ext", "mean_q_sca", "mean_q_abs"):
            value = v[name.removeprefix("mean_")]
            rows.append(emit(name, [x, re, im], value, max(abs(value), 1), 256))
        for name, mu in (("forward_amplitude", 1), ("back_amplitude", -1)):
            value = F.angle_values(
                x, a, b, r, mu, F.sums(x, a, b, r)[2], 0, F.angular_o
            )[0]["amplitude_s1"]
            rows.append(emit(name, [x, re, im], value, max(abs(value), 1), 256))
        rows.append(
            emit(
                "q_ext_optical_theorem",
                [x, re, im],
                v["q_ext"],
                max(abs(v["q_ext"]), 1),
                256,
            )
        )
        for n in (1, 2):
            for part, value in zip(
                ("c", "d"),
                EXT["gen_internal_coefficients"].oracle(x, complex(m), n),
                strict=True,
            ):
                rows.append(
                    emit(
                        "internal_coefficients",
                        [x, re, im],
                        value,
                        max(abs(value), 1),
                        256,
                        selection=(n, part),
                    )
                )
        for name, value in F.rayleigh(x, m).items():
            cond = getattr(G, "_rayleigh_condition")(x, (re, im), F.rayleigh(x, m))
            rows.append(emit(name, [x, re, im], value, abs(value) + abs(cond[name])))
        for name, value in zip(
            ("rayleigh_q_back", "rayleigh_q_ext_second_order"),
            EXT["gen_rayleigh_more"].formula(mp.mpf(x), m),
            strict=True,
        ):
            rows.append(emit(name, [x, re, im], value, max(abs(value), 1), 256))
        for name in EXT["gen_anomalous_diffraction"].NAMES:
            factor, w = (
                (4, mp.mpc(2 * x * im, -2 * x * (re - 1)))
                if name.endswith("ext")
                else (2, mp.mpc(4 * x * im))
            )
            value = factor * mp.re(EXT["gen_anomalous_diffraction"].k_o(w))
            rows.append(emit(name, [x, re, im], value, max(abs(value), 1), 256))
        rows += helpers(x, re, im, seed, cast)
    return rows


def helpers(x: float, re: float, im: float, seed: float, cast: type) -> list[str]:
    """Generate physical and sampling references."""
    rows = []
    physical = {
        **getattr(G, "_physical_tables")()[1],
        **{n: forms[1] for n, forms in EXT["gen_physical_more"].FUNCTIONS.items()},
    }
    for name, formula in physical.items():
        args = (
            [x, re]
            if name in ("cross_section", "efficiency_from_cross_section")
            else [x, re, im]
        )
        _, value, scale, _, cross = (
            getattr(G, "_physical_case")(name, tuple(args), formula)
            if name in G.PHYSICAL
            else (None, formula(list(map(mp.mpf, args))), 1, None, None)
        )
        rows.append(emit(name, args, value, max(scale, abs(value)), 32, cross=cross))
    z = float(cast(seed / (seed + 1)))
    for kind, name in enumerate(EXT["gen_phase_sampling"].NAMES):
        value = EXT["gen_phase_sampling"].o_value(kind, z, z)
        args = [z, z] if kind < 2 else [z]
        rows.append(
            emit(
                name,
                args,
                value,
                max(abs(value), 1),
                32,
                cross=EXT["gen_phase_sampling"].x_value(kind, z, z),
            )
        )
    return rows


def main() -> None:
    """Write both precisions and reject any old fixture input tuple."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    args = parser.parse_args()
    if args.upstream_src:
        parser.error("SKIPPED: upstream source requires an approved provenance update")
    mp.mp.dps = 50
    points = [
        2**-20,
        2**-20 * 1.125,
        0.000137,
        0.0137,
        0.137,
        0.99,
        1.01,
        1.99,
        2.01,
        3.17,
        7.3,
        19.3,
        33.3,
        77.3,
        99.9,
        100.1,
        999.9,
        1000.1,
        2000,
        10000,
    ]
    results = [
        G.case(
            (
                float(np.float32(x)),
                (float(np.float32(1.473)), float(np.float32(0.073))),
                1,
            )
        )
        for x in points
    ]
    tables, _ = G.mie_rows(results)
    lines = [
        (
            f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
            f"mpmath {mp.__version__} upstream none"
        ),
        "type\t" + "\t".join(G.COLUMNS),
    ]
    for single in (False, True):
        kind = "f32" if single else "f64"
        rows = [G.fmt_row(r, is32=single) for r in tables[single]]
        rows += extras(single=single)
        for seed in points:
            x = float(np.float32(seed))
            n = F.n_max(x)
            rows.extend(
                emit(name, [x], value, value)
                for name, value in (("terms", n), ("work_len", 2 * n))
            )
        old = G.FIX / ("values_f32.tsv" if single else "values.tsv")
        known = {
            tuple(line.split("\t")[:5])
            for line in old.read_text().splitlines()
            if not line.startswith("#")
        }
        for row in rows:
            assert row is not None
            assert tuple(row.split("\t")[:5]) not in known, row
            lines.append(kind + "\t" + row)
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
