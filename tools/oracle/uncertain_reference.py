"""Reference partial derivatives for the `_propagate` forms, in mpmath at 50 digits.

Each function is written from its formula in spec/ (a closed form or the equation solved);
no Rust derivative was read. mpmath.diff takes the derivatives.
Writes tests/data/uncertain_reference.tsv: function, input values (semicolon list),
derivative index, derivative value (30 digits).
Run: python3 tools/oracle/uncertain_reference.py
"""

from pathlib import Path

import mpmath as mp

mp.mp.dps = 50
PI = mp.pi
ADA_POINTS = [(10.0, 1.05, 0.01), (0.3, 1.02, 0.05), (200.0, 1.3, 0.2), (5.0, 1.1, 0.4)]


def k_func(w: mp.mpc) -> mp.mpc:
    """Return the van de Hulst function K(w) = 1/2 + e^-w/w + (e^-w - 1)/w^2."""
    return mp.mpf(1) / 2 + mp.exp(-w) / w + (mp.exp(-w) - 1) / w**2


def rayleigh_sample(u: mp.mpf) -> mp.mpf:
    """Root of mu^3 + 3 mu = 4 (2u - 1), the inverse of the cumulative distribution."""
    q = 4 * (2 * u - 1)
    return mp.findroot(lambda mu: mu**3 + 3 * mu - q, q / 4)


def hg_sample(g: mp.mpf, u: mp.mpf) -> mp.mpf:
    """Inverse of the cumulative distribution of the Henyey-Greenstein phase function."""
    s = (1 - g * g) / (1 - g + 2 * g * u)
    return (1 + g * g - s * s) / (2 * g)


CASES = [
    (
        "size_parameter",
        lambda r, wl, n: 2 * PI * r * n / wl,
        [(0.5, 0.55, 1.33), (2.0, 0.6, 1.0)],
    ),
    (
        "relative_index_re",
        lambda re, im, n: re / n + 0 * im,
        [(1.5, 0.1, 1.33), (1.2, 0.0, 1.0)],
    ),
    ("relative_index_im", lambda re, im, n: im / n + 0 * re, [(1.5, 0.1, 1.33)]),
    ("rayleigh_phase", lambda mu: 3 * (1 + mu * mu) / (16 * PI), [(0.3,), (-0.8,)]),
    (
        "henyey_greenstein_phase",
        lambda g, mu: (
            (1 - g * g) / (4 * PI * (1 + g * g - 2 * g * mu) ** mp.mpf("1.5"))
        ),
        [(0.7, 0.2), (-0.4, 0.9)],
    ),
    ("henyey_greenstein_sample", hg_sample, [(0.7, 0.2), (-0.4, 0.9)]),
    ("rayleigh_phase_sample", rayleigh_sample, [(0.2,), (0.85,)]),
    (
        "anomalous_diffraction_q_ext",
        lambda x, re, im: 4 * mp.re(k_func(2 * x * mp.mpc(im, -(re - 1)))),
        ADA_POINTS,
    ),
    (
        "anomalous_diffraction_q_abs",
        lambda x, re, im: 2 * mp.re(k_func(mp.mpc(4 * x * im, 0))) + 0 * re,
        ADA_POINTS,
    ),
]


def main() -> None:
    """Write the reference table."""
    rows = [
        f"# generator: tools/oracle/uncertain_reference.py; mpmath {mp.__version__}; 50 digits",
        "# function\tinputs\tindex\tderivative",
    ]
    for name, f, points in CASES:
        for p in points:
            args = [mp.mpf(str(v)) for v in p]
            for i in range(len(args)):
                orders = tuple(1 if j == i else 0 for j in range(len(args)))
                d = mp.diff(f, args, orders)
                values = ";".join(repr(v) for v in p)
                rows.append(f"{name}\t{values}\t{i}\t{mp.nstr(d, 30)}")
    out = (
        Path(__file__).resolve().parents[2]
        / "tests"
        / "data"
        / "uncertain_reference.tsv"
    )
    out.write_text("\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
