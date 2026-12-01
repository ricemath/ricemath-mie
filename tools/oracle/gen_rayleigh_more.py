"""Generate independent Rayleigh second-order values when oracle dependencies are installed."""
import argparse
import datetime
import importlib
import pathlib

mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")

XS = [1e-6, 1e-4, 1e-3, 0.01, 0.05, 0.1]
MS = [1.33 + 0j, 1.5 + 0.01j, 2 + 1j, 10 + 10j, 0.5 + 3j]
ROOT = pathlib.Path(__file__).resolve().parents[2]


def values(x, m):
    k = (m * m - 1) / (m * m + 2)
    back = 4 * x**4 * abs(k)**2
    ext = 4*x*mp.im(k * (1 + x*x*k*(m**4 + 27*m**2 + 38)/(15*(2*m*m + 3)))) + mp.mpf(8)/3*x**4*mp.re(k*k)
    return back, ext


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=datetime.date.today().isoformat())
    args = parser.parse_args()
    mp.mp.dps = 60
    for suffix, cast, eps in [("", float, 2**-52), ("_f32", lambda v: float(np.float32(v)), 2**-23)]:
        path = ROOT / "tests" / "data" / f"rayleigh_more{suffix}.tsv"
        rows = [f"# generator: gen_rayleigh_more.py 1.0; python {__import__('platform').python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; date {args.date}; precision 60; bound: abs(y-o)<=k eps scale",
                "function\tx\tm_re\tm_im\terror\to\tscale\tk"]
        for x0 in XS:
            for m0 in MS:
                x = mp.mpf(cast(x0)); m = mp.mpc(cast(m0.real), cast(m0.imag))
                back, ext = values(x, m)
                for name, v in [("rayleigh_q_back", back), ("rayleigh_q_ext_second_order", ext)]:
                    rows.append(f"{name}\t{x}\t{mp.re(m)}\t{mp.im(m)}\t-\t{mp.nstr(v, 40)}\t{mp.nstr(max(abs(v), mp.mpf('1e-300')), 17)}\t64")
        path.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
