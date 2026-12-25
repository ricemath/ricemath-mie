# Methods: amplitude

Symbols: `x`, `m`, `a_n`, `b_n`, `n_max` as in `coefficients.md`; `mu = cos(theta)` the cosine of the
scattering angle; `S1`, `S2` the complex scattering amplitudes (no unit); `pi_n(mu)`, `tau_n(mu)` the angular
functions. All functions take a `work` slice of at least `work_len(x)` elements and fill it with `a_n`, `b_n`
through `fill_work`.
Source state: the series are the code's; they are not traced to a source that was read. Gap for all five.

## `forward_amplitude`

What: the forward amplitude `S(0) = S1(mu = 1) = S2(mu = 1)`.

Equation: `S(0) = sum_n (2n+1)/2 (a_n + b_n)`.

Steps: fill `work`; add the terms from `n = n_max` down to 1 (small terms first); the result must be finite.

Range and errors: as `coefficients`; `InvalidInput` with name `work` when `work` is short.

Source: not traced to a source that was read. Gap.

## `back_amplitude`

What: the backward amplitude `S(pi)`.

Equation: `S(pi) = sum_n (-1)^(n+1) (2n+1)/2 (a_n - b_n)`; the code uses the sign `+1` for odd `n` and `-1` for even `n`...
that is, the factor is `-(-1)^n`... as written: `sign = -1` for even `n`, `+1` for odd `n`.

Steps: fill `work`; add terms from `n = n_max` down to 1; check that the result is finite.

Range and errors: as `forward_amplitude`.

Source: not traced to a source that was read. Gap.

## `q_ext_optical_theorem`

What: the extinction efficiency by the optical theorem, as a check of `q_ext`.

Equation: `Q_ext = 4 Re S(0) / x^2`.

Steps: call `forward_amplitude`; divide four times its real part by `x^2`; check that the result is finite.

Range and errors: as `forward_amplitude`.

Source: not traced to a source that was read. Gap.

## `amplitude_s1`

What: the amplitude `S1(mu)`, the part perpendicular to the scattering plane.

Equation: `S1 = sum_n (2n+1)/(n(n+1)) (a_n pi_n + b_n tau_n)`.

Steps: check `x`, `m`, `mu`; fill `work`; run the angular recurrences with `pi_0 = 0`, `pi_1 = 1`,
`pi_n = ((2n-1) mu pi_(n-1) - n pi_(n-2)) / (n-1)` and `tau_n = n mu pi_n - (n+1) pi_(n-1)`; add the terms
in the order `n = 1..n_max`; both sums are checked to be finite.

Range and errors: as `coefficients`, and `mu` finite in `[-1, 1]` (else `InvalidInput` with name `mu`).

Source: not traced to a source that was read. Gap.

## `amplitude_s2`

What: the amplitude `S2(mu)`, the part in the scattering plane.

Equation: `S2 = sum_n (2n+1)/(n(n+1)) (a_n tau_n + b_n pi_n)`.

Steps: the same run as `amplitude_s1`; the function returns the second sum of that run.

Range and errors: as `amplitude_s1`.

Source: not traced to a source that was read. Gap.
