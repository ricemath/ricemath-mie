# Methods: efficiency

Symbols: `x` size parameter; `m` relative index; `a_n`, `b_n`, `n_max` as in `coefficients.md`; `Q_ext`,
`Q_sca`, `Q_abs` efficiencies (cross section over `pi r^2`, no unit). The three series functions fill `work`
with `a_n`, `b_n` and add two sums with the private routine `sums`:
`s_ext = sum (2n+1) Re(a_n + b_n)`, `s_sca = sum (2n+1) (|a_n|^2 + |b_n|^2)`, `n = 1..n_max`.
Range and errors of the series functions: `x` in `[2^-20, 1e4]`; `m` limits and `work` length as in
`coefficients.md`; `NoValue` when a result is not finite.

## `q_ext`

What: the extinction efficiency.

Equation: `Q_ext = 2 s_ext / x^2`.

Steps: fill `work`; run `sums`; evaluate; check that the result is finite.

Source: the series is not traced to a source that was read. Gap.

## `q_sca`

What: the scattering efficiency.

Equation: `Q_sca = 2 s_sca / x^2`.

Steps: as `q_ext`, with the second sum.

Source: not traced to a source that was read. Gap.

## `q_abs`

What: the absorption efficiency.

Definition: absorbed power is extinguished power minus scattered power, so `Q_abs = Q_ext - Q_sca`. With the two
series above this is `Q_abs = 2 (s_ext - s_sca) / x^2`, the form the code evaluates in one step.

Steps: fill `work`; run `sums`; evaluate; check that the result is finite. A rounding error can give a
tiny negative value for a real `m`; the code does not clip it.

Source: definition. It uses the two series of this page, which stay in the gap list.

## `single_scattering_albedo`

What: the fraction of the removed light that is scattered.

Definition: `albedo = Q_sca / Q_ext`.

Steps: fill `work`; for `m = 1` exactly (no particle) return `NaN`, which `value` turns into `NoValue`; run
`sums`; divide `s_sca` by `s_ext`; clip the result to `[0, 1]` against rounding.

Range and errors: as the series functions.

Source: definition.

## `mean_q_ext`, `mean_q_sca`, `mean_q_abs`

The three share one routine; the section below is their method (the three headings follow).

## `mean_q_ext`

What: the area-weighted mean extinction efficiency of a list of sizes.

Definition: `mean Q = sum(w_i x_i^2 Q(x_i)) / sum(w_i x_i^2)`, with `Q = Q_ext`; the area of a sphere of size
parameter `x` is proportional to `x^2` for a common wavelength.

Steps: check that `xs` is not empty and `weights` has the same length; check each `x`, each weight at least 0,
`m`, and `work` for the largest `x`; fail with `NoValue` when all weights are zero; skip zero weights; with one
entry return its `Q`; else scale weights by the largest weight, add `w x^2 Q` and `w x^2`, and divide.

Source: definition.

## `mean_q_sca`

What: the area-weighted mean of `Q_sca`. Same definition and steps as `mean_q_ext` with `Q = Q_sca`.

Source: definition.

## `mean_q_abs`

What: the area-weighted mean of `Q_abs`. Same definition and steps as `mean_q_ext` with `Q = Q_abs`.

Source: definition.

## `anomalous_diffraction_q_ext`

What: the extinction efficiency in the anomalous diffraction limit.

Equation: `Q_ext = 4 Re K(w)` with `w = 2x (m_im - i (m_re - 1))` and
`K(w) = 1/2 + e^(-w)/w + (e^(-w) - 1)/w^2`.

Steps: check `x > 0` and `m`; form `w`; evaluate `K` with the private routine: for `|w|^2 < 0.25` the series
`K(w) = w/3 - w^2 (3/(2*4)) ...` built by the term ratio `-(j+2)/((j+1)(j+3)) w` from the first term `w/3`, at
most 59 more terms, stop when the term is below `epsilon * |sum|`; else the closed form with
`e^(-w) = e^(-Re w) (cos Im w - i sin Im w)`.

Range and errors: `x` finite and greater than 0; `m` limits as in `coefficients.md`.

Source: van de Hulst (1957) is named by the spec and was not read. Gap.

## `anomalous_diffraction_q_abs`

What: the absorption efficiency in the anomalous diffraction limit.

Equation: `Q_abs = 2 Re K(4 x m_im)`, with the same `K`; the result is 0 for a real `m`.

Steps: check `x` and `m`; `w = 4 x m_im` (real); evaluate `K`; double its real part.

Source: van de Hulst (1957) is named by the spec and was not read. Gap.
