"""A float64 and float32 mirror (numpy scalars) of the methods of the crate.

It follows the seed code (src/bessel.rs, src/coefficients.rs, src/complex.rs) and the method
of each stub module doc, operation by operation, in the type of the file. The generator sets
the tolerance factor k of each fixture row from its error. It is not code under test and it
is not a validation route.
"""

from __future__ import annotations

import math
from typing import TypeAlias, cast

import numpy as np

Scalar: TypeAlias = np.float32 | np.float64
Real: TypeAlias = float | Scalar
Pair: TypeAlias = tuple[Scalar, Scalar]
# Index zero is unused. Recurrences fill every entry consumed by the series.
Coefficients: TypeAlias = list[Pair | None]


class Typ:
    """Round each operation to the selected numpy scalar type."""

    def __init__(self, t: type[np.float32 | np.float64]) -> None:
        """Select float32 or float64 arithmetic."""
        self.t = t
        self.f32 = t is np.float32

    def __call__(self, v: Real) -> Scalar:
        """Round a value to the selected scalar type."""
        return self.t(v)

    def r(self, v: Real) -> float:
        """Return the value rounded to the type, as a Python float."""
        return float(self.t(v))


# complex numbers as (re, im) pairs of typ scalars; the algorithms of src/complex.rs
def cadd(p: Pair, q: Pair) -> Pair:
    """Add two complex pairs."""
    return (p[0] + q[0], p[1] + q[1])


def csub(p: Pair, q: Pair) -> Pair:
    """Subtract two complex pairs."""
    return (p[0] - q[0], p[1] - q[1])


def cmul(p: Pair, q: Pair) -> Pair:
    """Multiply two complex pairs."""
    return (p[0] * q[0] - p[1] * q[1], p[0] * q[1] + p[1] * q[0])


def cscale(p: Pair, s: Scalar) -> Pair:
    """Scale both components of a complex pair."""
    return (p[0] * s, p[1] * s)


def cdiv(p: Pair, q: Pair) -> Pair:
    """Divide complex pairs with Smith's algorithm (src/complex.rs)."""
    if abs(q[0]) >= abs(q[1]):
        r = q[1] / q[0]
        d = q[0] + q[1] * r
        return ((p[0] + p[1] * r) / d, (p[1] - p[0] * r) / d)
    r = q[0] / q[1]
    d = q[0] * r + q[1]
    return ((p[0] * r + p[1]) / d, (p[1] * r - p[0]) / d)


def cnorm(p: Pair) -> Scalar:
    """Return the squared modulus of a complex pair."""
    return p[0] * p[0] + p[1] * p[1]


def cabs(p: Pair, T: Typ) -> Scalar:
    """Return the modulus rounded to the selected type."""
    return T.t(np.hypot(p[0], p[1]))


def n_max(x: float) -> int:
    """Return floor(x + 8 cbrt(x) + 3) in f64 (src/coefficients.rs `terms`)."""
    return math.floor(x + 8.0 * float(np.cbrt(np.float64(x))) + 3.0)


def start_index(nm: int, az: Real) -> int:
    """Return the downward recurrence start index (src/bessel.rs `start_index`), in f64."""
    az = float(az)
    return max(nm, math.ceil(az)) + math.ceil(8.0 * float(np.cbrt(np.float64(az)))) + 16


def _real_derivatives(T: Typ, x: Scalar, nm: int, n_up: int) -> list[Scalar | None]:
    """Compute D_n(x) downward for the real argument above n_up = floor(x)."""
    zero, one = T(0), T(1)
    dr: list[Scalar | None] = [None] * (nm + 1)
    if n_up < nm:
        d = zero
        for n in range(start_index(nm, float(x)), 0, -1):
            if n <= n_up:
                break
            if n <= nm:
                dr[n] = d
            nx = T(n) / x
            d = nx - one / (d + nx)
    return dr


def coefficients(T: Typ, x: Real, m: complex) -> tuple[Coefficients, Coefficients]:
    """Return coefficient pairs for n = 1..n_max (index 0 unused), using the seed method."""
    x = T(x)
    mp = (T(m.real), T(m.imag))
    nm = n_max(float(x))
    zero, one = T(0), T(1)
    z = (mp[0] * x, mp[1] * x)
    az = cabs(z, T)
    # pass 1: D_n(m x), downward from the start index (src/bessel.rs log_derivative)
    dz: Coefficients = [None] * (nm + 1)
    d = (zero, zero)
    for n in range(start_index(nm, az), 0, -1):
        if n <= nm:
            dz[n] = d
        nz = cdiv((T(n), zero), z)
        d = csub(nz, cdiv((one, zero), cadd(d, nz)))
    # pass 1b: D_n(x) of the real argument, downward, used above n_up = floor(x)
    n_up = math.floor(float(x))
    dr = _real_derivatives(T, x, nm, n_up)
    # pass 2: psi_n, chi_n upward and the coefficients
    s, c = T(np.sin(x)), T(np.cos(x))
    p0, c0 = s, c
    p1 = s / x - c
    c1 = c / x + s
    a: Coefficients = [None]
    b: Coefficients = [None]
    for n in range(1, nm + 1):
        if n >= 2:
            k = T(2 * n - 1) / x
            c0, c1 = c1, k * c1 - c0
            if n <= n_up:
                p0, p1 = p1, k * p1 - p0
            else:
                p0, p1 = p1, p1 / (cast("Scalar", dr[n]) + T(n) / x)
        elif n_up < 1:
            p1 = p0 / (cast("Scalar", dr[1]) + one / x)
        xi = (p1, -c1)
        xim = (p0, -c0)
        nx = T(n) / x
        dn = cast("Pair", dz[n])
        da = cadd(cdiv(dn, mp), (nx, zero))
        db = cadd(cmul(mp, dn), (nx, zero))
        a.append(cdiv(csub(cscale(da, p1), (p0, zero)), csub(cmul(da, xi), xim)))
        b.append(cdiv(csub(cscale(db, p1), (p0, zero)), csub(cmul(db, xi), xim)))
    return a, b


def sums(
    T: Typ, x: Real, a: Coefficients, b: Coefficients,
) -> tuple[dict[str, Scalar], Scalar]:
    """Compute efficiency, asymmetry and backscatter using the stub methods."""
    x = T(x)
    nm = len(a) - 1
    zero = T(0)
    s_ext = s_sca = g = zero
    back = (zero, zero)
    for n in range(1, nm + 1):
        an, bn = cast("Pair", a[n]), cast("Pair", b[n])
        c = T(2 * n + 1)
        s_ext = s_ext + c * (an[0] + bn[0])
        s_sca = s_sca + c * (cnorm(an) + cnorm(bn))
        sign = T(-1) if n % 2 else T(1)
        back = cadd(back, cscale(csub(an, bn), c * sign))
        if n < nm:
            an1, bn1 = cast("Pair", a[n + 1]), cast("Pair", b[n + 1])
            w = T(float(n * (n + 2)) / float(n + 1))
            g = g + w * (an[0] * an1[0] + an[1] * an1[1] + bn[0] * bn1[0] + bn[1] * bn1[1])
        w = T(float(2 * n + 1) / float(n * (n + 1)))
        g = g + w * (an[0] * bn[0] + an[1] * bn[1])
    xx = x * x
    two = T(2)
    return {
        "q_ext": two * s_ext / xx,
        "q_sca": two * s_sca / xx,
        "q_abs": two * (s_ext - s_sca) / xx,
        "q_back": cnorm(back) / xx,
        "asymmetry": two * g / s_sca,
        "q_pr": two * (s_ext - two * g) / xx,
    }, s_sca


def angle(
    T: Typ, a: Coefficients, b: Coefficients, mu: Real, s_sca: Scalar,
) -> dict[str, Scalar | Pair]:
    """Compute amplitude, Mueller and phase values using the stub methods."""
    mu = T(mu)
    nm = len(a) - 1
    zero = T(0)
    pi0, pi1 = zero, T(1)
    s1 = s2 = (zero, zero)
    for n in range(1, nm + 1):
        if n >= 2:
            pi0, pi1 = pi1, (T(2 * n - 1) * mu * pi1 - T(n) * pi0) / T(n - 1)
        tau = T(n) * mu * pi1 - T(n + 1) * pi0
        c = T(float(2 * n + 1) / float(n * (n + 1)))
        an, bn = cast("Pair", a[n]), cast("Pair", b[n])
        s1 = cadd(s1, cscale(cadd(cscale(an, pi1), cscale(bn, tau)), c))
        s2 = cadd(s2, cscale(cadd(cscale(an, tau), cscale(bn, pi1)), c))
    i1, i2 = cnorm(s1), cnorm(s2)
    half = T(0.5)
    return {
        "amplitude_s1": s1,
        "amplitude_s2": s2,
        "mueller_s11": (i1 + i2) * half,
        "mueller_s12": (i2 - i1) * half,
        "mueller_s33": s2[0] * s1[0] + s2[1] * s1[1],
        "mueller_s34": s2[1] * s1[0] - s2[0] * s1[1],
        "phase_function": (i1 + i2) / (T(4) * T(np.pi) * s_sca),
        "linear_polarization": (i1 - i2) / (i1 + i2),
    }


def rayleigh(T: Typ, x: Real, m: complex) -> dict[str, Scalar]:
    """Compute the Rayleigh efficiencies using the stub method."""
    x = T(x)
    mp = (T(m.real), T(m.imag))
    m2 = cmul(mp, mp)
    k = cdiv((m2[0] - T(1), m2[1]), (m2[0] + T(2), m2[1]))
    sca = T(8.0 / 3.0) * (x * x) * (x * x) * cnorm(k)
    ab = T(4) * x * k[1]
    return {"rayleigh_q_sca": sca, "rayleigh_q_abs": ab, "rayleigh_q_ext": sca + ab}


def physical(T: Typ, name: str, args: list[Real] | tuple[Real, ...]) -> Scalar | Pair:
    """Compute physical helpers using the stub methods."""
    a = [T(v) for v in args]
    if name == "size_parameter":
        return T(2) * T(np.pi) * a[0] * a[2] / a[1]
    if name == "relative_index":
        return (a[0] / a[2], a[1] / a[2])
    if name == "cross_section":
        return a[0] * T(np.pi) * a[1] * a[1]
    raise KeyError(name)
