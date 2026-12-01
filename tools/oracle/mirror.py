"""A float64 and float32 mirror (numpy scalars) of the methods of the crate.

It follows the seed code (src/bessel.rs, src/coefficients.rs, src/complex.rs) and the method
of each stub module doc, operation by operation, in the type of the file. The generator sets
the tolerance factor k of each fixture row from its error. It is not code under test and it
is not a validation route.
"""

import math

import numpy as np


class Typ:
    def __init__(self, t):
        self.t = t
        self.f32 = t is np.float32

    def __call__(self, v):
        return self.t(v)

    def r(self, v):
        """v rounded to the type, as a Python float."""
        return float(self.t(v))


# complex numbers as (re, im) pairs of typ scalars; the algorithms of src/complex.rs
def cadd(p, q):
    return (p[0] + q[0], p[1] + q[1])


def csub(p, q):
    return (p[0] - q[0], p[1] - q[1])


def cmul(p, q):
    return (p[0] * q[0] - p[1] * q[1], p[0] * q[1] + p[1] * q[0])


def cscale(p, s):
    return (p[0] * s, p[1] * s)


def cdiv(p, q):
    """Smith's algorithm (src/complex.rs)."""
    if abs(q[0]) >= abs(q[1]):
        r = q[1] / q[0]
        d = q[0] + q[1] * r
        return ((p[0] + p[1] * r) / d, (p[1] - p[0] * r) / d)
    r = q[0] / q[1]
    d = q[0] * r + q[1]
    return ((p[0] * r + p[1]) / d, (p[1] * r - p[0]) / d)


def cnorm(p):
    return p[0] * p[0] + p[1] * p[1]


def cabs(p, T):
    return T.t(np.hypot(p[0], p[1]))


def n_max(x):
    """floor(x + 8 cbrt(x) + 3) in f64 (src/coefficients.rs `terms`)."""
    return int(math.floor(x + 8.0 * float(np.cbrt(np.float64(x))) + 3.0))


def start_index(nm, az):
    """The start index of the downward recurrence (src/bessel.rs `start_index`), in f64."""
    az = float(az)
    return max(nm, int(math.ceil(az))) + int(math.ceil(8.0 * float(np.cbrt(np.float64(az))))) + 16


def coefficients(T, x, m):
    """The seed method: lists a, b of (re, im) pairs, n = 1..n_max (index 0 unused)."""
    x = T(x)
    m = (T(m.real), T(m.imag))
    nm = n_max(float(x))
    zero, one = T(0), T(1)
    z = (m[0] * x, m[1] * x)
    az = cabs(z, T)
    # pass 1: D_n(m x), downward from the start index (src/bessel.rs log_derivative)
    dz = [None] * (nm + 1)
    d = (zero, zero)
    for n in range(start_index(nm, az), 0, -1):
        if n <= nm:
            dz[n] = d
        nz = cdiv((T(n), zero), z)
        d = csub(nz, cdiv((one, zero), cadd(d, nz)))
    # pass 1b: D_n(x) of the real argument, downward, used above n_up = floor(x)
    n_up = int(math.floor(float(x)))
    dr = [None] * (nm + 1)
    if n_up < nm:
        d = zero
        for n in range(start_index(nm, float(x)), 0, -1):
            if n <= n_up:
                break
            if n <= nm:
                dr[n] = d
            nx = T(n) / x
            d = nx - one / (d + nx)
    # pass 2: psi_n, chi_n upward and the coefficients
    s, c = T(np.sin(x)), T(np.cos(x))
    p0, c0 = s, c
    p1 = s / x - c
    c1 = c / x + s
    a, b = [None], [None]
    for n in range(1, nm + 1):
        if n >= 2:
            k = T(2 * n - 1) / x
            c0, c1 = c1, k * c1 - c0
            if n <= n_up:
                p0, p1 = p1, k * p1 - p0
            else:
                p0, p1 = p1, p1 / (dr[n] + T(n) / x)
        elif n_up < 1:
            p1 = p0 / (dr[1] + one / x)
        xi = (p1, -c1)
        xim = (p0, -c0)
        nx = T(n) / x
        dn = dz[n]
        da = cadd(cdiv(dn, m), (nx, zero))
        db = cadd(cmul(m, dn), (nx, zero))
        a.append(cdiv(csub(cscale(da, p1), (p0, zero)), csub(cmul(da, xi), xim)))
        b.append(cdiv(csub(cscale(db, p1), (p0, zero)), csub(cmul(db, xi), xim)))
    return a, b


def sums(T, x, a, b):
    """The methods of the stub docs of efficiency, asymmetry and backscatter."""
    x = T(x)
    nm = len(a) - 1
    zero = T(0)
    s_ext = s_sca = g = zero
    back = (zero, zero)
    for n in range(1, nm + 1):
        an, bn = a[n], b[n]
        c = T(2 * n + 1)
        s_ext = s_ext + c * (an[0] + bn[0])
        s_sca = s_sca + c * (cnorm(an) + cnorm(bn))
        sign = T(-1) if n % 2 else T(1)
        back = cadd(back, cscale(csub(an, bn), c * sign))
        if n < nm:
            an1, bn1 = a[n + 1], b[n + 1]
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


def angle(T, x, a, b, mu, s_sca):
    """The methods of the stub docs of amplitude, mueller and phase."""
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
        s1 = cadd(s1, cscale(cadd(cscale(a[n], pi1), cscale(b[n], tau)), c))
        s2 = cadd(s2, cscale(cadd(cscale(a[n], tau), cscale(b[n], pi1)), c))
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


def rayleigh(T, x, m):
    """The method of the stub doc of rayleigh."""
    x = T(x)
    m = (T(m.real), T(m.imag))
    m2 = cmul(m, m)
    k = cdiv((m2[0] - T(1), m2[1]), (m2[0] + T(2), m2[1]))
    sca = T(8.0 / 3.0) * (x * x) * (x * x) * cnorm(k)
    ab = T(4) * x * k[1]
    return {"rayleigh_q_sca": sca, "rayleigh_q_abs": ab, "rayleigh_q_ext": sca + ab}


def physical(T, name, args):
    """The methods of the stub doc of physical."""
    a = [T(v) for v in args]
    if name == "size_parameter":
        return T(2) * T(np.pi) * a[0] * a[2] / a[1]
    if name == "relative_index":
        return (a[0] / a[2], a[1] / a[2])
    if name == "cross_section":
        return a[0] * T(np.pi) * a[1] * a[1]
    raise KeyError(name)
