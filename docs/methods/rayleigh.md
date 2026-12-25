# Methods: rayleigh

Symbols: `x` size parameter; `m` relative complex index; `K = (m^2 - 1)/(m^2 + 2)` (complex, no unit); `Q`
efficiencies (no unit). Every function checks `x` finite and greater than 0 (`InvalidInput` name `x`) and the
limits of `m` of `coefficients.md` (name `m`); `NoValue` when a result is not finite. The code does not check
that `x` is small: for a large `x` the formulas do not apply. `m^2` and `K` are formed with the complex
operations of `complex.md`.
Source state: the small-sphere formulas are the code's; the specs name no work for them ("as the textbooks give
it"). Gap for all five.

## `rayleigh_q_sca`

What: the scattering efficiency of a small sphere.

Equation: `Q_sca = (8/3) x^4 |K|^2`.

Steps: check inputs; form `K`; evaluate.

Source: none named. Gap.

## `rayleigh_q_abs`

What: the absorption efficiency of a small sphere.

Equation: `Q_abs = 4 x Im(K)`.

Steps: check inputs; form `K`; evaluate.

Source: none named. Gap.

## `rayleigh_q_ext`

What: the extinction efficiency of a small sphere.

Equation: `Q_ext = (8/3) x^4 |K|^2 + 4 x Im(K)`, the sum of the two sections above.

Steps: check inputs; form `K`; add the two terms.

Source: none named. Gap.

## `rayleigh_q_back`

What: the backscattering efficiency of a small sphere.

Equation: `Q_back = 4 x^4 |K|^2`.

Steps: check inputs; form `K`; evaluate.

Source: none named. Gap.

## `rayleigh_q_ext_second_order`

What: the extinction efficiency with the first correction in `x^2`.

Equation: `Q_ext = 4 x Im( K (1 + x^2 K (m^4 + 27 m^2 + 38) / (15 (2 m^2 + 3)) ) ) + (8/3) x^4 Re(K^2)`.

Steps: check inputs; form `K`, `m^2`, `m^4`; form the correction `1 + (K (m^4 + 27 m^2 + 38) / (2 m^2 + 3)) x^2 / 15`
(the code multiplies by `K` inside the product `K * correction`); take `4 x` times the imaginary part of
`K * correction`; add `(8/3) x^4 Re(K^2)`.

Source: none named; the correction is not derived here. Gap.
