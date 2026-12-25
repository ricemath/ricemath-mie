# Methods: coefficients

Symbols: `x` size parameter (no unit); `m` relative complex index `m_re + i m_im`; `n` order; `a_n`, `b_n`
the external Mie coefficients; `c_n`, `d_n` the internal ones; `D_n(z)` the logarithmic derivative
`psi_n'(z)/psi_n(z)`; `psi_n(x) = x j_n(x)`; `chi_n`, `xi_n = psi_n - i chi_n` the Riccati-Bessel functions.
Source state for the whole module: the formulas below are the code's. They are not traced to a source that was
read (`read: none` in the register), so the functions that depend on them are in the gap list.

## `terms`

What: the number of series terms `n_max` for a size parameter `x`.

Equation: `n_max = floor(x + 8 x^(1/3) + 3)`, truncated to an integer by `recurrence_index`.

Steps: check `x` (`check_x`); evaluate the formula in `f64` with `libm::floor` and `libm::cbrt`; return it.
The constants 8 and 3 are larger than the form named in the specs (Wiscombe 1980, not read); they were
measured in the seed session (PLAN.md, design point C6). A fitted rule cannot be derived.

Range and errors: `x` finite, `2^-20 <= x <= 1e4`; else `InvalidInput` with name `x`.

Source: none read. Gap.

## `work_len`

What: the length of the `work` slice of the series functions.

Equation: `work_len = 2 * terms(x)`.

Steps: call `terms`, double it. The first half holds `a_1..a_n_max`, the second half `b_1..b_n_max`.

Range and errors: as `terms`.

Source: a definition of the buffer layout in this repository.

## `coefficients`

What: the external Mie coefficients `a_n`, `b_n` for `n = 1..n_max`.

Equation, as the code computes it, with `D_n = D_n(m x)`:

```
a_n = ((D_n/m + n/x) psi_n(x) - psi_(n-1)(x)) / ((D_n/m + n/x) xi_n(x) - xi_(n-1)(x))
b_n = ((m D_n + n/x) psi_n(x) - psi_(n-1)(x)) / ((m D_n + n/x) xi_n(x) - xi_(n-1)(x))
```

Steps:

1. Check `x` and `m`, compute `n_max` and check that `a` and `b` have at least `n_max` elements.
2. `D_n(m x)` for all `n`: downward recurrence `D_(n-1) = n/z - 1/(D_n + n/z)` from a start index
   `max(n_max, |z|) + 8 |z|^(1/3) + 16` with `D = 0` there (`log_derivative` in `src/bessel.rs`).
3. `psi_n(x)`: start `psi_0 = sin x`, `psi_1 = sin x / x - cos x`. For `n` up to `floor(x)` use the upward
   recurrence `psi_n = (2n-1)/x psi_(n-1) - psi_(n-2)`. Above `floor(x)` use the ratio form
   `psi_n = psi_(n-1) / (D_n(x) + n/x)` with a real downward recurrence of `D_n(x)`.
4. `chi_n(x)`: start `chi_0 = cos x`, `chi_1 = cos x / x + sin x`, upward recurrence of the same form.
5. `xi_n = psi_n - i chi_n`; form `a_n` and `b_n` with the equation above; every result must be finite.

Range and errors: `x` in `[2^-20, 1e4]`; `m` parts finite and at least 0, `0 < |m| <= 1000`; `InvalidInput`
with name `x`, `m`, `a` or `b`; `NoValue` when a value is not finite. Returns `n_max`.

Source: not traced to a source that was read. Gap.

## `internal_coefficients`

What: the internal coefficients `c_n`, `d_n` of the field inside the sphere.

Equation, as the code computes it, with `z = m x`, `xi_n'(x) = xi_(n-1)(x) - (n/x) xi_n(x)` and `D_n = D_n(z)`:

```
c_n = i m / (psi_n(z) (xi_n'(x) - m D_n xi_n(x)))
d_n = i m / (psi_n(z) (m xi_n'(x) - D_n xi_n(x)))
```

Steps: as `coefficients` for `D_n(z)`, `psi_n(x)`, `chi_n(x)`; `psi_0(z) = sin z` for complex `z`
(`sin(a + i b) = sin a cosh b + i cos a sinh b`), then `psi_n(z) = psi_(n-1)(z) / (D_n(z) + n/z)`; every
product is checked for a finite result.

Range and errors: as `coefficients`, with the slices `c` and `d`.

Source: not traced to a source that was read. Gap.
