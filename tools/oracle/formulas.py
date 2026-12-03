"""The oracle of ricemath-mie: routes O and S in mpmath, route X in float64 (scipy, numpy).

Conventions (PLAN.md design point C2): the time factor is exp(-i omega t), so an absorbing
sphere has a refractive index m = m_re + i m_im with m_im >= 0. psi_n(x) = x j_n(x),
chi_n(x) = -x y_n(x), xi_n(x) = psi_n(x) - i chi_n(x) (the Riccati-Bessel functions), and
D_n(z) = psi_n'(z) / psi_n(z).

Route O: psi_n and chi_n of the real argument x, and psi_n of the complex argument m x, from
mpmath.besselj and mpmath.bessely of half-integer order (all orders when the series is short;
else the two top orders of besselj and the downward recurrence, and bessely of the orders 0
and 1 and the upward recurrence); then the Mie series as written in PLAN.md, summed to
convergence (n_o = x + 16 x^(1/3) + 30 terms; the generator checks that the tail is below
1e-40 of the size of the terms).

Route S: D_n(m x) by the downward recurrence of the logarithmic derivative from far above,
psi_n(x) and chi_n(x) by the upward recurrence from sin and cos with extra precision, and the
angular functions from mpmath.legendre (orders up to S_ANGULAR_MAX). It shares no Bessel
function code with route O.

Route X: scipy.special.spherical_jn and spherical_yn in float64 (complex argument for D_n),
the series in numpy float64 with the n_max terms of the crate.
"""

import math
from typing import Any

import mpmath as mp
import numpy as np
import scipy.special as sps

Val = Any  # mpmath, numpy and plain numbers and their containers: the oracle is duck-typed

DPS = 50
S_ANGULAR_MAX = 300
BESSEL_DIRECT_MAX = 300


def n_max(x: Val) -> int:
    """Return the number of terms of the crate: floor(x + 8 x^(1/3) + 3), in mpmath."""
    x = mp.mpf(x)
    return int(mp.floor(x + 8 * mp.cbrt(x) + 3))


def n_oracle(x: Val) -> int:
    """Return the number of terms of the oracle: int(x + 16 x^(1/3) + 30)."""
    x = float(x)
    return int(x + 16 * x ** (1.0 / 3.0) + 30)


# ---- route O ---------------------------------------------------------------------------
def _psi_o(n_top: Val, z: Val) -> Val:
    """psi_n(z) for n = 0..n_top from mpmath.besselj (route O)."""
    f = mp.sqrt(mp.pi * z / 2)
    if n_top <= BESSEL_DIRECT_MAX:
        return [f * mp.besselj(n + mp.mpf(1) / 2, z) for n in range(n_top + 1)]
    kw = {"maxterms": 10 ** 6, "maxprec": 400000}
    p = [None] * (n_top + 2)
    p[n_top + 1] = f * mp.besselj(n_top + 1 + mp.mpf(1) / 2, z, **kw)
    p[n_top] = f * mp.besselj(n_top + mp.mpf(1) / 2, z, **kw)
    for n in range(n_top, 0, -1):
        p[n - 1] = (2 * n + 1) / z * p[n] - p[n + 1]
    return p[: n_top + 1]


def _chi_o(n_top: Val, x: Val) -> Val:
    """chi_n(x) = -x y_n(x) for n = 0..n_top from mpmath.bessely (route O)."""
    f = -mp.sqrt(mp.pi * x / 2)
    if n_top <= BESSEL_DIRECT_MAX:
        return [f * mp.bessely(n + mp.mpf(1) / 2, x) for n in range(n_top + 1)]
    c = [f * mp.bessely(mp.mpf(1) / 2, x), f * mp.bessely(mp.mpf(3) / 2, x)]
    for n in range(1, n_top):
        c.append((2 * n + 1) / x * c[n] - c[n - 1])
    return c


def coefficients_o(x: Val, m: Val) -> Val:
    """Route O: lists a[n], b[n] (index 0 unused), and |psi_n / xi_n|, n = 1..n_oracle."""
    with mp.workdps(DPS + 10):
        x, m = mp.mpf(x), mp.mpc(m)
        z = m * x
        no = n_oracle(x)
        px = _psi_o(no, x)
        cx = _chi_o(no, x)
        pz = _psi_o(no, z)
        a, b, r = [None], [None], [None]
        for n in range(1, no + 1):
            d = pz[n - 1] / pz[n] - n / z
            a_, b_, r_ = _ab(n, x, m, d, (px[n], px[n - 1], cx[n], cx[n - 1]))
            a.append(a_), b.append(b_), r.append(r_)
        return a, b, r


def _ab(n: Val, x: Val, m: Val, d: Val, pc: Val) -> Val:
    p, pm, c, cm = pc
    xi, xim = p - 1j * c, pm - 1j * cm
    da = d / m + n / x
    db = m * d + n / x
    a = (da * p - pm) / (da * xi - xim)
    b = (db * p - pm) / (db * xi - xim)
    return a, b, abs(p / xi)


# ---- route S ---------------------------------------------------------------------------
def coefficients_s(x: Val, m: Val, dps: Val = DPS, terms: Val = None) -> Val:
    """Route S: D_n by the downward recurrence, psi and chi by the upward recurrence."""
    with mp.workdps(dps + 10):
        x, m = mp.mpf(x), mp.mpc(m)
        z = m * x
        no = terms or n_oracle(x)
        az = abs(z)
        start = int(no + az + 20 * mp.cbrt(az) + 60)
        dz = [None] * (no + 1)
        d = mp.mpc(0)
        for n in range(start, 0, -1):
            if n <= no:
                dz[n] = d
            d = n / z - 1 / (d + n / z)
        # digits lost by the upward recurrence of psi: about log10(chi_no * |psi_no| ... )
        lost = 2 * max(0, int(_log10_growth(x, no))) + 10
    with mp.workdps(dps + 10 + lost):
        x = mp.mpf(x)
        p = [mp.sin(x), mp.sin(x) / x - mp.cos(x)]
        c = [mp.cos(x), mp.cos(x) / x + mp.sin(x)]
        for n in range(1, no):
            p.append((2 * n + 1) / x * p[n] - p[n - 1])
            c.append((2 * n + 1) / x * c[n] - c[n - 1])
    with mp.workdps(dps + 10):
        a, b, r = [None], [None], [None]
        for n in range(1, no + 1):
            a_, b_, r_ = _ab(n, x, m, dz[n], (+p[n], +p[n - 1], +c[n], +c[n - 1]))
            a.append(a_), b.append(b_), r.append(r_)
        return a, b, r


def _log10_growth(x: Val, n: Val) -> Val:
    """Return an upper estimate of log10(chi_n(x)^2 / x) for the upward recurrence loss."""
    x = float(x)
    lg = 0.0
    c0, c1 = math.cos(x), math.cos(x) / x + math.sin(x)
    big = max(abs(c0), abs(c1), 1.0)
    for k in range(1, n):
        c0, c1 = c1, (2 * k + 1) / x * c1 - c0
        if abs(c1) > 1e100:
            lg += 100
            c0, c1 = c0 / 1e100, c1 / 1e100
        big = max(big, abs(c1))
    return lg + math.log10(big) + 1


# ---- the series (shared by routes O and S) ---------------------------------------------
def angular_o(nt: Val, mu: Val) -> Val:
    """pi_n(mu), tau_n(mu), n = 0..nt, by the upward recurrence (route O)."""
    mu = mp.mpf(mu)
    pi = [mp.mpf(0), mp.mpf(1)]
    for n in range(2, nt + 1):
        pi.append(((2 * n - 1) * mu * pi[n - 1] - n * pi[n - 2]) / (n - 1))
    tau = [mp.mpf(0)] + [n * mu * pi[n] - (n + 1) * pi[n - 1] for n in range(1, nt + 1)]
    return pi, tau


def angular_s(nt: Val, mu: Val) -> Val:
    """pi_n = P_n'(mu), tau_n = n (n + 1) P_n - mu pi_n from mpmath.legendre (route S)."""
    mu = mp.mpf(mu)
    pl = [mp.legendre(n, mu) for n in range(nt + 1)]
    pi, tau = [mp.mpf(0)], [mp.mpf(0)]
    for n in range(1, nt + 1):
        if mu == 1:
            p = mp.mpf(n * (n + 1)) / 2
        elif mu == -1:
            p = (-1) ** (n + 1) * mp.mpf(n * (n + 1)) / 2
        else:
            p = n * (mu * pl[n] - pl[n - 1]) / (mu * mu - 1)
        pi.append(p)
        tau.append(n * (n + 1) * pl[n] - mu * p)
    return pi, tau


def sums(x: Val, a: Val, b: Val, r: Val) -> Val:
    """Return the efficiencies and their term sizes from the coefficients (index 1..len - 1)."""
    x = mp.mpf(x)
    no = len(a) - 1
    s_ext = s_sca = g = mp.mpf(0)
    back = mp.mpc(0)
    t_ext = t_sca = t_back = t_g = mp.mpf(0)
    for n in range(1, no + 1):
        an, bn = a[n], b[n]
        w = abs(an) + abs(bn)
        c = 2 * n + 1
        s_ext += c * mp.re(an + bn)
        s_sca += c * (abs(an) ** 2 + abs(bn) ** 2)
        back += c * (-1) ** n * (an - bn)
        t_ext += c * (w + 2 * r[n])
        t_sca += c * 2 * w * (w + r[n])
        t_back += c * (w + 2 * r[n])
        if n < no:
            an1, bn1 = a[n + 1], b[n + 1]
            g += mp.mpf(n * (n + 2)) / (n + 1) * mp.re(an * mp.conj(an1) + bn * mp.conj(bn1))
            t_g += mp.mpf(n * (n + 2)) / (n + 1) * (w * (abs(an1) + abs(bn1) + r[n + 1])
                                                     + r[n] * (abs(an1) + abs(bn1)))
        g += mp.mpf(c) / (n * (n + 1)) * mp.re(an * mp.conj(bn))
        t_g += mp.mpf(c) / (n * (n + 1)) * w * (w + r[n])
    f = 2 / (x * x)
    v = {
        "q_ext": f * s_ext,
        "q_sca": f * s_sca,
        "q_abs": f * (s_ext - s_sca),
        "q_back": abs(back) ** 2 / (x * x),
        "asymmetry": 2 * g / s_sca,
        "q_pr": f * (s_ext - 2 * g),
    }
    gsz = abs(v["asymmetry"])
    t = {
        "q_ext": f * t_ext,
        "q_sca": f * t_sca,
        "q_abs": f * (t_ext + t_sca),
        "q_back": 2 * abs(back) * t_back / (x * x),
        "asymmetry": 2 * t_g / s_sca + gsz * t_sca / s_sca,
        "q_pr": f * (t_ext + 2 * t_g),
    }
    return v, t, s_sca, t_sca


def angle_values(*args: Val) -> Val:
    """Return S1, S2 and the scattering matrix functions at mu, with their term sizes.

    The positional arguments are x, a, b, r, mu, s_sca, t_sca and angular.
    """
    _x, a, b, r, mu, s_sca, t_sca, angular = args
    no = len(a) - 1
    pi, tau = angular(no, mu)
    s1 = s2 = mp.mpc(0)
    t1 = mp.mpf(0)
    for n in range(1, no + 1):
        c = mp.mpf(2 * n + 1) / (n * (n + 1))
        s1 += c * (a[n] * pi[n] + b[n] * tau[n])
        s2 += c * (a[n] * tau[n] + b[n] * pi[n])
        t1 += c * (abs(a[n]) + abs(b[n]) + r[n]) * (abs(pi[n]) + abs(tau[n]))
    i1, i2 = abs(s1) ** 2, abs(s2) ** 2
    s11 = (i1 + i2) / 2
    tm = (abs(s1) + abs(s2)) * t1
    v = {
        "amplitude_s1": s1,
        "amplitude_s2": s2,
        "mueller_s11": s11,
        "mueller_s12": (i2 - i1) / 2,
        "mueller_s33": mp.re(s2 * mp.conj(s1)),
        "mueller_s34": mp.im(s2 * mp.conj(s1)),
        "phase_function": (i1 + i2) / (4 * mp.pi * s_sca),
        "linear_polarization": (i1 - i2) / (i1 + i2),
    }
    pol = abs(v["linear_polarization"])
    t = {
        "amplitude_s1": t1,
        "amplitude_s2": t1,
        "mueller_s11": tm,
        "mueller_s12": tm,
        "mueller_s33": tm,
        "mueller_s34": tm,
        "phase_function": v["phase_function"] * (2 * tm / (i1 + i2) + t_sca / s_sca),
        "linear_polarization": 2 * tm * (1 + pol) / (i1 + i2),
    }
    return v, t


# ---- the small sphere and the physical helpers ------------------------------------------
def rayleigh(x: Val, m: Val) -> Val:
    """Return the Rayleigh efficiencies of a small sphere in mpmath (route O)."""
    x, m = mp.mpf(x), mp.mpc(m)
    k = (m * m - 1) / (m * m + 2)
    sca = mp.mpf(8) / 3 * x ** 4 * abs(k) ** 2
    ab = 4 * x * mp.im(k)
    return {"rayleigh_q_sca": sca, "rayleigh_q_abs": ab, "rayleigh_q_ext": sca + ab}


def rayleigh_s(x: Val, m: Val) -> Val:
    """Route S: K = 1 - 3 / (m^2 + 2), the same quantities by another algebraic form."""
    x, m = mp.mpf(x), mp.mpc(m)
    k = 1 - 3 / (m * m + 2)
    sca = 8 * (x * x) ** 2 * (mp.re(k) ** 2 + mp.im(k) ** 2) / 3
    ab = 4 * x * mp.im(k)
    return {"rayleigh_q_sca": sca, "rayleigh_q_abs": ab, "rayleigh_q_ext": ab + sca}


# ---- route X ---------------------------------------------------------------------------
def coefficients_x(x: Val, m: Val) -> Val:
    """Route X: the coefficients a_n, b_n (n = 1..n_max) in float64 with scipy."""
    x, m = float(x), complex(m)
    nm = n_max(x)
    n = np.arange(0, nm + 1)
    with np.errstate(all="ignore"):
        jx = sps.spherical_jn(n, x)
        yx = sps.spherical_yn(n, x)
        z = m * x
        jz = sps.spherical_jn(n, z)
        jzp = sps.spherical_jn(n, z, derivative=True)
        p = x * jx
        c = -x * yx
        d = (jz + z * jzp) / (z * jz)  # psi' / psi of the complex argument
        xi = p - 1j * c
        nn = n[1:]
        da = d[1:] / m + nn / x
        db = m * d[1:] + nn / x
        a = (da * p[1:] - p[:-1]) / (da * xi[1:] - xi[:-1])
        b = (db * p[1:] - p[:-1]) / (db * xi[1:] - xi[:-1])
    return np.concatenate([[0], a]), np.concatenate([[0], b])


def x_values(x: Val, m: Val, mus: Val) -> Val:
    """Route X values of every Mie function at (x, m) and the angles mus (float64)."""
    a, b = coefficients_x(x, m)
    x = float(x)
    nm = len(a) - 1
    out = {}
    with np.errstate(all="ignore"):
        n = np.arange(1, nm + 1)
        an, bn = a[1:], b[1:]
        c = 2 * n + 1
        s_ext = np.sum(c * (an + bn).real)
        s_sca = np.sum(c * (abs(an) ** 2 + abs(bn) ** 2))
        back = np.sum(c * (-1.0) ** n * (an - bn))
        g = np.sum(n[:-1] * (n[:-1] + 2) / (n[:-1] + 1)
                   * (an[:-1] * np.conj(an[1:]) + bn[:-1] * np.conj(bn[1:])).real)
        g += np.sum(c / (n * (n + 1)) * (an * np.conj(bn)).real)
        f = 2 / (x * x)
        out.update({"q_ext": f * s_ext, "q_sca": f * s_sca, "q_abs": f * (s_ext - s_sca),
                    "q_back": abs(back) ** 2 / (x * x), "asymmetry": 2 * g / s_sca,
                    "q_pr": f * (s_ext - 2 * g)})
        for mu in mus:
            pi = np.zeros(nm + 1)
            pi[1] = 1.0
            for k in range(2, nm + 1):
                pi[k] = ((2 * k - 1) * mu * pi[k - 1] - k * pi[k - 2]) / (k - 1)
            tau = n * mu * pi[1:] - (n + 1) * pi[:-1]
            cc = c / (n * (n + 1))
            s1 = np.sum(cc * (an * pi[1:] + bn * tau))
            s2 = np.sum(cc * (an * tau + bn * pi[1:]))
            i1, i2 = abs(s1) ** 2, abs(s2) ** 2
            out[("amplitude_s1", mu)] = s1
            out[("amplitude_s2", mu)] = s2
            out[("mueller_s11", mu)] = (i1 + i2) / 2
            out[("mueller_s12", mu)] = (i2 - i1) / 2
            out[("mueller_s33", mu)] = (s2 * np.conj(s1)).real
            out[("mueller_s34", mu)] = (s2 * np.conj(s1)).imag
            out[("phase_function", mu)] = (i1 + i2) / (4 * np.pi * s_sca)
            out[("linear_polarization", mu)] = (i1 - i2) / (i1 + i2)
    return a, b, out


def rayleigh_x(x: Val, m: Val) -> Val:
    """Return the Rayleigh efficiencies in float64 (route X)."""
    m = complex(m)
    k = (m * m - 1) / (m * m + 2)
    sca = 8 / 3 * x ** 4 * abs(k) ** 2
    ab = 4 * x * k.imag
    return {"rayleigh_q_sca": sca, "rayleigh_q_abs": ab, "rayleigh_q_ext": sca + ab}
