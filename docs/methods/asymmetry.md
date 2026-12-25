# Methods: asymmetry

Symbols: `x`, `m`, `a_n`, `b_n`, `n_max` as in `coefficients.md`; `g` the asymmetry parameter `<cos theta>` (no
unit); `Q_pr` the radiation-pressure efficiency (no unit). Both functions call one private routine `sums`
that fills `work` and adds three sums over `n = 1..n_max`:

```
s_ext = sum (2n+1) Re(a_n + b_n)
s_sca = sum (2n+1) (|a_n|^2 + |b_n|^2)
G     = sum [ n(n+2)/(n+1) Re(a_n conj(a_(n+1)) + b_n conj(b_(n+1))) + (2n+1)/(n(n+1)) Re(a_n conj(b_n)) ]
```

The term with `a_(n+1)` and `b_(n+1)` is left out for `n = n_max`.
Source state: the series are the code's and are not traced to a source that was read. Gap for both.

## `asymmetry`

What: the mean cosine of the scattering angle, weighted by the scattered power.

Equation: `g = 2 G / s_sca`.

Steps: run `sums`; divide; check that the result is finite.

Range and errors: as `coefficients` (`x` in `[2^-20, 1e4]`, `m` limits, `work` length); `NoValue` when the result is not finite.

Source: not traced to a source that was read. Gap.

## `q_pr`

What: the radiation-pressure efficiency.

Equation: `Q_pr = 2 (s_ext - 2 G) / x^2`, which is `Q_ext - g Q_sca`.

Steps: run `sums`; evaluate the equation; check that the result is finite.

Range and errors: as `asymmetry`.

Source: not traced to a source that was read. Gap.
