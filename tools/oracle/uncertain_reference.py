"""Reference partial derivatives for the `_propagate` forms, in mpmath at 50 digits.

Each function is written from its formula in spec/ (a closed form or the equation that is solved);
no Rust derivative was read. mpmath.diff takes the derivatives. Writes tests/data/uncertain_reference.tsv:
function, input values (semicolon list), derivative index, derivative value (30 digits).
Run: python3 tools/oracle/uncertain_reference.py
"""

import os

import mpmath as mp

mp.mp.dps = 50
PI = mp.pi


def size_parameter(r, l, n):
    return 2 * PI * r * n / l


def relative_index_re(re, im, n):
    return re / n


def relative_index_im(re, im, n):
    return im / n


def rayleigh_phase(mu):
    return 3 * (1 + mu * mu) / (16 * PI)


def hg_phase(g, mu):
    return (1 - g * g) / (4 * PI * (1 + g * g - 2 * g * mu) ** mp.mpf("1.5"))


def hg_sample(g, u):
    # Inverse of the cumulative distribution of the Henyey-Greenstein phase function.
    s = (1 - g * g) / (1 - g + 2 * g * u)
    return (1 + g * g - s * s) / (2 * g)


def rayleigh_sample(u):
    # Root of mu^3 + 3 mu = 4 (2u - 1), the inverse of the cumulative distribution.
    q = 4 * (2 * u - 1)
    return mp.findroot(lambda mu: mu**3 + 3 * mu - q, q / 4)


def K(w):
    return mp.mpf(1) / 2 + mp.exp(-w) / w + (mp.exp(-w) - 1) / w**2


def ada_ext(x, re, im):
    return 4 * mp.re(K(2 * x * mp.mpc(im, -(re - 1))))


def ada_abs(x, re, im):
    return 2 * mp.re(K(mp.mpc(4 * x * im, 0)))


CASES = [
    ("size_parameter", size_parameter, [(0.5, 0.55, 1.33), (2.0, 0.6, 1.0)]),
    ("relative_index_re", relative_index_re, [(1.5, 0.1, 1.33), (1.2, 0.0, 1.0)]),
    ("relative_index_im", relative_index_im, [(1.5, 0.1, 1.33)]),
    ("rayleigh_phase", rayleigh_phase, [(0.3,), (-0.8,)]),
    ("henyey_greenstein_phase", hg_phase, [(0.7, 0.2), (-0.4, 0.9)]),
    ("henyey_greenstein_sample", hg_sample, [(0.7, 0.2), (-0.4, 0.9)]),
    ("rayleigh_phase_sample", rayleigh_sample, [(0.2,), (0.85,)]),
    (
        "anomalous_diffraction_q_ext",
        ada_ext,
        [(10.0, 1.05, 0.01), (0.3, 1.02, 0.05), (200.0, 1.3, 0.2), (5.0, 1.1, 0.4)],
    ),
    (
        "anomalous_diffraction_q_abs",
        ada_abs,
        [(10.0, 1.05, 0.01), (0.3, 1.02, 0.05), (200.0, 1.3, 0.2), (5.0, 1.1, 0.4)],
    ),
]


def main():
    rows = [
        f"# generator: tools/oracle/uncertain_reference.py; mpmath {mp.__version__}; 50 digits",
        "# function\tinputs\tindex\tderivative",
    ]
    for name, f, points in CASES:
        for p in points:
            args = [mp.mpf(str(v)) for v in p]
            for i in range(len(args)):
                orders = [1 if j == i else 0 for j in range(len(args))]
                d = mp.diff(f, args, tuple(orders))
                rows.append(
                    f"{name}\t{';'.join(repr(v) for v in p)}\t{i}\t{mp.nstr(d, 30)}"
                )
    out = os.path.join(
        os.path.dirname(__file__),
        "..",
        "..",
        "tests",
        "data",
        "uncertain_reference.tsv",
    )
    with open(out, "w") as fh:
        fh.write("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
