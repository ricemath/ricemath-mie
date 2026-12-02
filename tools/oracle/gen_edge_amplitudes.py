"""Generate independent edge-amplitude value rows for routes O and X."""

import argparse
import datetime as dt
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np
import scipy

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import formulas as F
import mirror as M

GRID_X = [1e-6, 1e-3, 0.1, 0.5, 1.0, 2.0, math.pi, 5.0, 10.0, 10 * math.pi,
          50.0, 100.0]
GRID_M = [(1.33, 0.0), (1.5, 0.0), (1.5, 0.01), (1.5, 1.0), (1.01, 0.0),
          (0.2, 3.0), (10.0, 10.0), (4.0, 0.0), (0.75, 0.0)]
BIG = {2000.0: GRID_M[:4] + [GRID_M[5]], 1e4: [GRID_M[0]]}


def generate(kind):
    T = np.float32 if kind == "f32" else np.float64
    eps = 2**-23 if kind == "f32" else 2**-52
    rows = []
    cases = [(x, m) for x in GRID_X for m in GRID_M]
    cases += [(x, m) for x, ms in BIG.items() for m in ms]
    for x, pair in cases:
        x, pair = float(np.float32(x)), tuple(float(np.float32(v)) for v in pair)
        a, b, _ = F.coefficients_o(x, complex(*pair))
        nmax = F.n_max(x)
        forward = mp.fsum((2*n+1)*(a[n]+b[n])/2 for n in range(1, nmax+1))
        back = mp.fsum((2*n+1)*(-1)**(n+1)*(a[n]-b[n])/2 for n in range(1, nmax+1))
        outputs = {"forward_amplitude": forward, "back_amplitude": back,
                   "q_ext_optical_theorem": 4*mp.re(forward)/(mp.mpf(x)**2)}
        am, bm = M.coefficients(M.Typ(T), x, complex(*pair))
        forward_m = (T(0), T(0)); back_m = (T(0), T(0))
        for n in range(nmax, 0, -1):
            c = T(2*n+1)*T(0.5)
            forward_m = M.cadd(forward_m, M.cscale(M.cadd(am[n], bm[n]), c))
            sign = T(-1) if n % 2 == 0 else T(1)
            back_m = M.cadd(back_m, M.cscale(M.csub(am[n], bm[n]), c*sign))
        mirrors = {"forward_amplitude": forward_m, "back_amplitude": back_m,
                   "q_ext_optical_theorem": T(4)*forward_m[0]/(T(x)*T(x))}
        for name, oracle in outputs.items():
            sc = max(float(abs(oracle)), 1e-300)
            val = mirrors[name]
            if isinstance(val, tuple):
                err = abs(complex(float(val[0]), float(val[1])) - complex(float(mp.re(oracle)), float(mp.im(oracle))))
                re, im = float(mp.re(oracle)), float(mp.im(oracle))
            else:
                err = abs(float(val)-float(oracle)); re, im = float(oracle), None
            k = max(16, 2**math.ceil(math.log2(max(4*err/(eps*sc), 1))))
            rows.append("\t".join([name, repr(x), repr(pair[0]), repr(pair[1]), "-",
                                     repr(re), "-" if im is None else repr(im), repr(sc), str(k)]))
    for name in outputs:
        for x, error in [(0.0, "x"), (float("nan"), "x"), (float("inf"), "x"),
                         (1.0, "m")]:
            if error == "m": args = [x, 0.0, 0.0]
            else: args = [x, 1.5, 0.0]
            rows.append("\t".join([name, *map(str, args), error, "-", "-", "-", "-", "-", "-", "-"]))
        for m in [(-0.1, 0.0), (1.5, -0.1), (0.0, 0.0)]:
            rows.append("\t".join([name, "1.0", repr(m[0]), repr(m[1]), "m", "-", "-", "-", "-", "-", "-", "-"]))
        rows.append("\t".join([name, "1.0", "1.5", "0.0", "work", "-", "-", "-", "-", "-", "-", "-"]))
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    date = parser.parse_args().date
    mp.mp.dps = 60
    out = pathlib.Path("tests/data")
    for kind in ("f64", "f32"):
        lines = [f"# generator: tools/oracle/gen_edge_amplitudes.py 1.0; python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {date}; precision 60; bound k eps scale",
                 "# columns: function x m_re m_im error o_re o_im scale k"]
        lines.extend(generate(kind))
        (out / ("edge_amplitudes.tsv" if kind == "f64" else "edge_amplitudes_f32.tsv")).write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    main()
