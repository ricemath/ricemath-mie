"""Generate O, S, X, and float-mirror rows for closed-form phase sampling."""
import argparse
import datetime as dt
import importlib
import math
import pathlib
import platform
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
mp = importlib.import_module("mpmath")
np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")

ROOT = HERE.parent.parent
GS = [-0.99, -0.9, -0.5, -1e-6, 0.0, 1e-6, 0.5, 0.9, 0.999]
MUS = [-1.0, -0.9, -0.5, 0.0, 0.5, 0.9, 1.0, -0.123456789, 0.333333333]
US = [0.0, 2**-24, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1 - 2**-24, 1.0]
NAMES = [
    "henyey_greenstein_phase", "henyey_greenstein_sample", "rayleigh_phase",
    "rayleigh_phase_sample",
]


def o_value(kind: int, a: float, b: float) -> float:
    """Evaluate oracle form at high precision."""
    g, z = mp.mpf(a), mp.mpf(b)
    if kind == 0:
        d = (1 - g) ** 2 + 2 * g * (1 - z)
        return (1 - g * g) / (4 * mp.pi * d * mp.sqrt(d))
    if kind == 1:
        v = 2 * z - 1
        return (v + g * (3 + v * v - g * g * (1 - v * v) + 2 * g * v) / 2) / (1 + g * v) ** 2
    if kind == 2:
        return 3 * (1 + z * z) / (16 * mp.pi)
    q = 4 * (2 * z - 1)
    if q == 0:
        return mp.mpf(0)
    w = mp.cbrt(q / 2 + mp.sqrt(q * q / 4 + 1))
    return q / (w * w + 1 + 1 / (w * w))


def s_value(kind: int, a: float, b: float) -> float:
    """Evaluate independent integrated inverse CDF."""
    if kind in (0, 2):
        return o_value(kind, a, b)
    u = mp.mpf(b)
    if u == 0:
        return mp.mpf(-1)
    if u == 1:
        return mp.mpf(1)
    if kind == 1:
        g = mp.mpf(a)
        def cdf(mu: float) -> float:
            return mp.quad(lambda t: 2 * mp.pi * o_value(0, g, t), [-1, mu])
    else:
        def cdf(mu: float) -> float:
            return mp.quad(lambda t: 2 * mp.pi * o_value(2, 0, t), [-1, mu])
    guess = o_value(kind, a, b)
    delta = min(mp.mpf("0.001"), (1 - abs(guess)) / 2)
    return mp.findroot(lambda mu: cdf(mu) - u, (guess, guess + delta), verify=False, maxsteps=50)


def x_value(kind: int, a: float, b: float) -> float:
    """Evaluate textbook form in numpy float64."""
    g, z = np.float64(a), np.float64(b)
    if kind == 0:
        d = (1 - g) ** 2 + 2 * g * (1 - z)
        return (1 - g * g) / (4 * np.pi * d * np.sqrt(d))
    if kind == 1:
        v = 2 * z - 1
        return (v + g * (3 + v*v - g*g*(1-v*v) + 2*g*v) / 2) / (1 + g*v)**2
    if kind == 2:
        return 3 * (1 + z*z) / (16 * np.pi)
    q = 4 * (2*z - 1)
    w = np.cbrt(q/2 + np.sqrt(q*q/4 + 1))
    return q / (w*w + 1 + 1/(w*w)) if q else 0.0


def mirror_value(kind: int, a: float, b: float, *, single: bool) -> float:
    """Evaluate crate operation order in selected float type."""
    T = np.float32 if single else np.float64
    a, b = T(a), T(b)
    if kind == 0:
        d = (T(1)-a)**2 + T(2)*a*(T(1)-b)
        return T((T(1)-a*a)/(T(4)*T(math.pi)*d*np.sqrt(d)))
    if kind == 1:
        v = T(2)*b-T(1)
        if abs(a) < T(0.001):
            return T(v + T(1.5)*a*(T(1)-v*v))
        return T((T(1)+a*a-((T(1)-a*a)/(T(1)-a+T(2)*a*b))**2)/(T(2)*a))
    if kind == 2:
        return T(T(3)*(T(1)+b*b)/(T(16)*T(math.pi)))
    q = T(4)*(T(2)*b-T(1))
    if q == 0:
        return T(0)
    aq = abs(q)
    w = T(np.cbrt(T(aq*aq*T(0.25)+T(1))**T(0.5)+aq*T(0.5)))
    return T(np.copysign(aq/(w*w+T(1)+T(1)/(w*w)), q))


def main() -> None:
    """Generate both precision data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", default=dt.datetime.now(dt.UTC).date().isoformat())
    args = parser.parse_args()
    mp.mp.dps = 60
    for single in (False, True):
        suffix = "_f32" if single else ""
        eps = float(np.finfo(np.float32 if single else np.float64).eps)
        lines = [
                 (f"# generator=gen_phase_sampling.py; version=1; "
                  f"python={platform.python_version()}; "
                 f"mpmath={mp.__version__}; numpy={np.__version__}; scipy={scipy.__version__}; "
                  f"date={args.date}; precision=60; type={'f32' if single else 'f64'}"),
                 "# function\ta\tb\to\ts\tx\tk\terror"]
        inputs = []
        for g in GS:
            inputs.extend((0, g, mu) for mu in MUS)
            inputs.extend((1, g, u) for u in US)
        inputs += [(2, 0.0, mu) for mu in MUS]
        inputs += [(3, 0.0, u) for u in US]
        for kind, raw_a, raw_b in inputs:
            input_a, input_b = raw_a, raw_b
            if single:
                input_a, input_b = float(np.float32(input_a)), float(np.float32(input_b))
            a, b = input_a, input_b
            o = o_value(kind, a, b)
            s = s_value(kind, a, b)
            x = x_value(kind, a, b)
            m = mirror_value(kind, a, b, single=single)
            scale = max(abs(float(o)), 1.0)
            k = max(16, math.ceil(abs(float(m)-float(o))/(eps*scale))+8)
            lines.append(f"{NAMES[kind]}\t{a:.17g}\t{b:.17g}\t{float(o):.17g}\t{float(s):.17g}\t{float(x):.17g}\t{k}\t-")
        for name, a, b, err in [("henyey_greenstein_phase", 1.0, 0.0, "g"),
                                ("henyey_greenstein_sample", 0.0, 1.1, "u"),
                                ("rayleigh_phase", 0.0, 1.1, "mu"),
                                ("rayleigh_phase_sample", 0.0, -0.1, "u")]:
            lines.append(f"{name}\t{a}\t{b}\t-\t-\t-\t-\t{err}")
        (ROOT / "tests" / "data" / f"phase_sampling{suffix}.tsv").write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    main()
