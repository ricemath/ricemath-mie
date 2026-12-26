# Methods: backscatter

Symbols: `x`, `m`, `a_n`, `b_n`, `n_max` as in `coefficients.md`; `Q_back` the backscattering efficiency and
`S_lidar` the lidar ratio (extinction over backscatter, in the convention below); no unit.
Both functions take a `work` slice of at least `work_len(x)` elements.

## `q_back`

What: the backscattering efficiency.

Equation: `Q_back = |B|^2 / x^2` with `B = sum_n (-1)^n (2n+1) (a_n - b_n)`.

Steps: fill `work` with `a_n`, `b_n`; add the terms for `n = 1..n_max` with the factor `+1` for even `n` and
`-1` for odd `n`; divide the squared modulus by `x^2`; check that the result is finite.

Range and errors: as `coefficients`; `NoValue` when a value is not finite.

Source: not traced to a source that was read. Gap.

## `lidar_ratio`

What: the lidar ratio in the convention `S_lidar = 4 pi Q_ext / Q_back`.

Derivation: take `Q_ext = 2 s_ext / x^2` with `s_ext = sum (2n+1) Re(a_n + b_n)` (section `q_ext` in
`efficiency.md`) and `Q_back = |B|^2 / x^2` (section `q_back`). Then
`4 pi Q_ext / Q_back = 4 pi (2 s_ext / x^2) / (|B|^2 / x^2) = 8 pi s_ext / |B|^2`. The factor `x^2` cancels.
The code evaluates the last form.

Steps: fill `work`; add `s_ext` and `B` in one loop; return `8 pi s_ext / |B|^2`; check that the result is finite.

Range and errors: as `q_back`; `NoValue` when `B = 0` or the result is not finite.

Source: derived here from the two stated series. The series themselves stay in the gap list.
