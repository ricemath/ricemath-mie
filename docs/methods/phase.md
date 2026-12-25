# Methods: phase

Symbols: `mu = cos(theta)`; `S1`, `S2` the amplitudes (`amplitude.md`); `s_sca = sum (2n+1)(|a_n|^2 + |b_n|^2)`;
`g` the mean cosine of a model phase function; `u` a uniform number in `[0, 1]`. A phase function `p(mu)` is
normalized so that its integral over the sphere is 1 (unit: per steradian).

## `phase_function`

What: the Mie phase function for one `mu`.

Equation: `p(mu) = (|S1|^2 + |S2|^2) / (4 pi s_sca)`.

Steps: get `S1`, `S2` (`amplitude_s1`, `amplitude_s2` method); fill `work`; add `s_sca` over the same
coefficients; divide; check that the result is finite.

Range and errors: as `coefficients.md` and `mu` in `[-1, 1]`.

Source: not traced to a source that was read. Gap.

## `linear_polarization`

What: the degree of linear polarization of the scattered light for unpolarized incident light.

Equation: `P(mu) = (|S1|^2 - |S2|^2) / (|S1|^2 + |S2|^2)`.

Steps: get `S1`, `S2`; evaluate; check that the result is finite (`NoValue` when both are 0).

Source: not traced to a source that was read; the sign convention is the code's. Gap.

## `henyey_greenstein_phase`

What: the model phase function with mean cosine `g`.

Definition: `p(mu) = (1 - g^2) / (4 pi (1 + g^2 - 2 g mu)^(3/2))`.

Normalization: the integral over `phi` gives a factor `2 pi`, so the integral over the sphere is
`int_(-1)^(1) (1 - g^2) / (2 (1 + g^2 - 2 g mu)^(3/2)) dmu`. Because `d/dmu (1 + g^2 - 2 g mu)^(-1/2) = g (1 + g^2 - 2 g mu)^(-3/2)`,
the integral is `(1 - g^2)/(2 g) [ (1 + g^2 - 2 g mu)^(-1/2) ]` from -1 to 1, that is
`(1 - g^2)/(2 g) (1/(1 - g) - 1/(1 + g)) = (1 - g^2)/(2 g) * 2 g / (1 - g^2) = 1` for `-1 < g < 1`, `g != 0`; for `g = 0`
`p = 1/(4 pi)` and the integral is 1.

Steps: check `g` finite and strictly between -1 and 1 (`InvalidInput` with name `g`) and `mu` in `[-1, 1]`;
`d = (1 - g)^2 + 2 g (1 - mu)` (equal to `1 + g^2 - 2 g mu`); return `(1 - g^2) / (4 pi d sqrt(d))`.

Source: definition of the model function; it was not traced to the paper that names it.

## `henyey_greenstein_sample`

What: a value of `mu` from `u` by inversion of the cumulative distribution.

Derivation: the density of `mu` is `f(mu) = (1 - g^2) / (2 (1 + g^2 - 2 g mu)^(3/2))` on `[-1, 1]`
(`2 pi p`). Its cumulative distribution is
`F(mu) = (1 - g^2)/(2g) [ (1 + g^2 - 2 g mu)^(-1/2) - (1 + g)^(-1) ]`.
Set `F(mu) = u`: `(1 + g^2 - 2 g mu)^(-1/2) = (1 - g + 2 g u) / (1 - g^2)`. With `r = (1 - g^2) / (1 - g + 2 g u)`
this gives `mu = (1 + g^2 - r^2) / (2 g)`, which is the code's last line.
For `|g| < 0.001` the code uses the first order in `g`: `f = (1 + 3 g mu)/2`, `F = (mu + 1)/2 + 3 g (mu^2 - 1)/4`;
solving `F = u` to first order with `v = 2u - 1` gives `mu = v + 1.5 g (1 - v^2)`.

Steps: check `g` and `u` in `[0, 1]`; `u = 0` gives -1, `u = 1` gives 1; else the two forms above.

Source: derived here from the stated density.

## `rayleigh_phase`

What: the model phase function of dipole scattering.

Definition: `p(mu) = 3 (1 + mu^2) / (16 pi)`. Normalization: `2 pi int_(-1)^(1) (1 + mu^2) dmu = 2 pi (2 + 2/3) = 16 pi / 3`,
so the factor `3/(16 pi)` gives integral 1. The shape `1 + mu^2` is taken as the definition of the model.

Steps: check `mu` in `[-1, 1]`; evaluate; check that the result is finite.

Source: definition of the model function.

## `rayleigh_phase_sample`

What: a value of `mu` from `u` by inversion of the cumulative distribution.

Derivation: the density of `mu` is `3 (1 + mu^2) / 8` on `[-1, 1]`. Its cumulative distribution is
`F(mu) = (mu^3 + 3 mu + 4) / 8`. `F = u` gives `mu^3 + 3 mu = q` with `q = 8u - 4`. Cardano for `t^3 + 3t = q`:
`t = w - 1/w` with `w^3 = q/2 + sqrt(q^2/4 + 1)`. Since `w^3 - w^(-3) = q` and
`w^3 - w^(-3) = (w - 1/w)(w^2 + 1 + w^(-2))`, also `t = q / (w^2 + 1 + w^(-2))`, which has no cancellation. The
code uses `|q|` for `w` and gives the sign of `q` to the result.

Steps: check `u` in `[0, 1]` (`InvalidInput` with name `u`); `q = 4 (2 u - 1) = 8 u - 4`;
`q = 0` gives 0; else `w = cbrt(sqrt(q^2/4 + 1) + |q|/2)`, `mu = |q| / (w^2 + 1 + 1/w^2)` with the sign of `q`.

Source: derived here from the stated density.
