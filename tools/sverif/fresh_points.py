"""Generate fresh independent release checks; run with the local oracle environment."""
import argparse
import datetime as dt
import importlib
import multiprocessing
import sys
from pathlib import Path
from types import SimpleNamespace
from typing import SupportsFloat, cast

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
F, G, mp, np, M = map(importlib.import_module,
    ("formulas", "gen_fixtures", "mpmath", "numpy", "mirror"))
EXT = {p.stem: importlib.import_module(p.stem) for p in (ROOT / "tools/oracle").glob("gen_*.py")}
def emit(name: str, args: list, value: object, scale: SupportsFloat, k: int=16,
         **options: object) -> str:
    """Format a value with the same bound columns as the fixture reader."""
    order, part = cast("tuple[int, str]", options.get("selection", (0, "-")))
    G.COMPLEX_FNS.add(name)
    row = G.fmt_row(G.row(name, args, o=value, scale=float(scale), k=k,
                         n=order, part=part, x=options.get("cross")), is32=False)
    assert row is not None
    return row

def calibrated(name: str, args: list, value: object, measured: object, *, single: bool,
               **options: object) -> str:
    """Use the spec mirror rule: four measured errors, rounded up to a power of two."""
    oracle = mp.mpc(value)
    scale = max(abs(oracle) + abs(mp.mpc(options.get("term_size", 0))), mp.mpf("1e-300"))
    measured_value = cast("complex", measured)
    error = abs(mp.mpc(float(measured_value.real), float(measured_value.imag)) - oracle)
    eps = mp.mpf(2) ** (-23 if single else -52)
    k = max(16, G.pow2_at_least(float(4 * error / (eps * scale))))
    return emit(name, args, value, scale, k, selection=options.get("selection", (0, "-")))

def extras(*, single: bool) -> list[str]:
    """Evaluate extension formulas and physical helpers independently of Rust."""
    cast = np.float32 if single else float
    rows = []
    typ = np.float32 if single else np.float64
    mirror_typ = M.Typ(typ)
    for seed in (2 ** -20, 1.0, 0.000137, 0.0137, 0.137, 0.737, 1.137, 7.137, 21.137, 73.137,
                 99.137, 113.137,
                 .00093, .0093, .093, .293, .493, .993, 1.993, 9.93, 49.93, 93.93):
        x, re, im = (float(cast(v)) for v in (seed, 1.473, 0.073))
        m = mp.mpc(re, im)
        a, b, r = F.coefficients_o(x, m)
        v, term_sizes, _, _ = F.sums(x, a, b, r)
        ma, mb = M.coefficients(mirror_typ, x, complex(m))
        mv = M.sums(mirror_typ, x, ma, mb)[0]
        mirrors = {"lidar_ratio": typ(4) * typ(np.pi) * mv["q_ext"] / mv["q_back"],
            "single_scattering_albedo": mv["q_sca"] / mv["q_ext"],
            **{"mean_"+n: mv[n] for n in ("q_ext", "q_sca", "q_abs")}}
        values = {"lidar_ratio": 4 * mp.pi * v["q_ext"] / v["q_back"],
            "single_scattering_albedo": v["q_sca"] / v["q_ext"],
            **{"mean_"+n: v[n] for n in ("q_ext", "q_sca", "q_abs")},
            "q_ext_optical_theorem": v["q_ext"]}
        for name, value in values.items():
            if name != "q_ext_optical_theorem":
                rows.append(calibrated(name, [x, re, im], value, mirrors[name], single=single,
                    term_size=(abs(value) * (term_sizes["q_ext"] / abs(v["q_ext"])
                        + term_sizes["q_back"] / abs(v["q_back"])))
                    if name == "lidar_ratio" else 0))
        rows += edges(x, re, im, SimpleNamespace(a=a, b=b, r=r, v=v, ma=ma, mb=mb), single=single)
        internal = EXT["gen_internal_coefficients"].mirror(typ, x, complex(m))
        for n in (1, 2):
            for part, value in zip(("c", "d"), EXT["gen_internal_coefficients"].oracle(x,
                complex(m), n), strict=True):
                rows.append(calibrated("internal_coefficients", [x, re, im], value,
                    internal[n - 1][0 if part == "c" else 1], single=single, selection=(n, part)))
        for name, value in F.rayleigh(x, m).items():
            cond = vars(G)["_rayleigh_condition"](x, (re, im), F.rayleigh(x, m))
            rows.append(emit(name, [x, re, im], value, abs(value) + abs(cond[name])))
        rayleigh_mirror = EXT["gen_rayleigh_more"].mirror_values(mirror_typ, x, (re, im))
        for i, (name, value) in enumerate(zip(("rayleigh_q_back", "rayleigh_q_ext_second_order"),
            EXT["gen_rayleigh_more"].formula(mp.mpf(x), m), strict=True)):
            rows.append(calibrated(name, [x, re, im], value, rayleigh_mirror[i], single=single))
        for name in EXT["gen_anomalous_diffraction"].NAMES:
            factor, w = (4, mp.mpc(2 * x * im, -2 * x * (re - 1))) if name.endswith("ext") else (2,
                mp.mpc(4 * x * im))
            value = factor * mp.re(EXT["gen_anomalous_diffraction"].k_o(w))
            measured = factor * EXT["gen_anomalous_diffraction"].k_mirror(complex(w), typ).real
            rows.append(calibrated(name, [x, re, im], value, measured, single=single))
        rows += helpers(x, re, im, seed, cast)
    return rows + sampling_endpoints(single=single)

def sampling_endpoints(*, single: bool) -> list[str]:
    """Evaluate endpoint references at new anisotropies, including the isotropic regime."""
    rows = []
    for kind, name in enumerate(EXT["gen_phase_sampling"].NAMES):
        points = [(g, u) for g in (-0.9375, 0.0, 0.9375) for u in (0.0, 1.0)]
        if kind == 0:
            points = [(g, mu) for g in (-0.9375, 0.0, 0.9375) for mu in (-1.0, 1.0)]
        if kind == 2:
            points = [(0.0, -1.0), (0.0, 1.0)]
        if kind == 3:
            points = [(0.0, 0.0), (0.0, 1.0)]
        for first, second in points:
            # Rayleigh phase uses mu and Rayleigh sampling uses u, not g.
            value = EXT["gen_phase_sampling"].o_value(kind, first, second)
            measured = EXT["gen_phase_sampling"].mirror_value(kind, first, second, single=single)
            args = [first, second] if kind < 2 else [second]
            rows.append(calibrated(name, args, value, measured, single=single, term_size=1))
    return rows
def edges(x: float, re: float, im: float, data: SimpleNamespace, *, single: bool) -> list[str]:
    """Calibrate endpoint sums with the C10 absolute term-size scale."""
    a, b, r, v, ma, mb = data.a, data.b, data.r, data.v, data.ma, data.mb
    typ = np.float32 if single else np.float64
    rows = []
    for name, mu in (("forward_amplitude", 1), ("back_amplitude", -1)):
        angles, angle_sizes = F.angle_values(x, a, b, r, mu, F.sums(x, a, b, r)[2], 0,
            F.angular_o)
        value = angles["amplitude_s1"]
        measured = (typ(0), typ(0))
        for order in range(len(ma) - 1, 0, -1):
            c = typ(2 * order + 1) * typ(0.5)
            term = M.cadd(ma[order], mb[order]) if mu == 1 else M.cscale(
                M.csub(ma[order], mb[order]), typ(-1 if order % 2 == 0 else 1))
            measured = M.cadd(measured, M.cscale(term, c))
        rows.append(calibrated(name, [x, re, im], value, complex(*measured), single=single,
            term_size=angle_sizes["amplitude_s1"]))
        if mu == 1:
            rows.append(calibrated("q_ext_optical_theorem", [x, re, im], v["q_ext"],
                typ(4) * measured[0] / (typ(x) * typ(x)), single=single))
    return rows
def helpers(x: float, re: float, im: float, seed: float, cast: type) -> list[str]:
    """Generate physical and sampling references."""
    rows = []
    for name, formula in {**vars(G)["_physical_tables"]()[1],
        **{n: f[1] for n, f in EXT["gen_physical_more"].FUNCTIONS.items()}}.items():
        args = [x, re, im][:2 if name in ("cross_section", "efficiency_from_cross_section") else 3]
        _, value, scale, _, cross = vars(G)["_physical_case"](name, tuple(args),
            formula) if name in G.PHYSICAL else (None, formula(list(map(mp.mpf, args))), 1, None,
            None)
        rows.append(emit(name, args, value, max(scale, abs(value)), 32, cross=cross))
    z = float(cast(seed / (seed + 1)))
    for kind, name in enumerate(EXT["gen_phase_sampling"].NAMES):
        value = EXT["gen_phase_sampling"].o_value(kind, z, z)
        args = [z, z] if kind < 2 else [z]
        scale = max(abs(value), 1)
        measured = EXT["gen_phase_sampling"].mirror_value(kind, z, z, single=cast is np.float32)
        eps = 2**(-23 if cast is np.float32 else -52)
        k = max(16, int(mp.ceil(abs(float(measured)-value)/(eps*scale)))+8)
        rows.append(emit(name, args, value, scale, k,
            cross=EXT["gen_phase_sampling"].x_value(kind, z, z)))
    return rows
def key(row: str) -> tuple:
    """Compare full input tuples after rounding to binary32, regardless of spelling."""
    fields = row.split("\t")
    return (fields[0], *(None if v == "-" else float(np.float32(v)) for v in fields[1:5]))
def main() -> None:
    """Write both precisions and reject any old fixture input tuple."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    parser.add_argument("--extensions-only", action="store_true")
    args = parser.parse_args()
    if args.upstream_src:
        parser.error("SKIPPED: upstream source requires an approved provenance update")
    if args.extensions_only:
        out = ROOT / "tests/sverif/generated/fresh_points.tsv"
        original = [line for line in out.read_text().splitlines()
                    if not line.startswith("# supplementary generator:")]
        extensions = {line.split("\t")[0] for line in extras(single=False)}
        lines = [line for line in original if line.startswith(("#", "type\t"))
                 or line.split("\t")[1] not in extensions]
        for single in (False, True):
            kind = "f32" if single else "f64"
            lines.extend(kind + "\t" + line for line in extras(single=single))
        lines.insert(1, f"# supplementary generator: tools/sverif/fresh_points.py v2; "
            f"Python {sys.version.split()[0]}; mpmath {mp.__version__}; numpy {np.__version__}; "
            f"scipy {importlib.import_module('scipy').__version__}; "
            f"date {dt.datetime.now(dt.UTC).date()}; precision 50 digits; "
            "bound k*eps*scale; independent numpy mirror calibration and C10 term sizes")
        out.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return
    points = [2 ** (-20), 2 ** (-20) * 1.125, 0.000137, 0.0137, 0.137, 0.99, 1.01, 1.99, 2.01, 3.17,
        7.3, 19.3, 33.3, 77.3, 99.9, 100.1, 999.9, 1000.1, 2000, 10000]
    jobs = [(float(np.float32(x)), (float(np.float32(1.473)),
             float(np.float32(0.073))), 1) for x in points]
    jobs += [(2.137, (1.113, 0), 1), (13.137, (2.173, 0), 1), (2000, (.23, 3.13), 1)]
    with multiprocessing.Pool(2) as pool:
        results = pool.map(G.case, jobs)
    tables, _ = G.mie_rows(results)
    lines = [(f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date()} "
              f"mpmath {mp.__version__} upstream none"), "type\t" + "\t".join(G.COLUMNS)]
    for single in (False, True):
        kind = "f32" if single else "f64"
        rows = [G.fmt_row(r, is32=single) for r in tables[single]]
        rows += extras(single=single)
        for seed in points:
            x = float(np.nextafter(np.float32(seed), np.float32(1 if seed < 1 else 0)))
            rows += [emit(name, [x], F.n_max(x)*factor, F.n_max(x)*factor)
                     for name, factor in (("terms", 1), ("work_len", 2))]
        old = G.FIX / ("values_f32.tsv" if single else "values.tsv")
        known = {key(line) for line in old.read_text().splitlines()
                 if not line.startswith(("#", "function"))}
        for row in rows:
            if row is None:
                continue
            assert key(row) not in known, row
            lines.append(kind + "\t" + row)
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
if __name__ == "__main__":
    with mp.workdps(50):
        main()
