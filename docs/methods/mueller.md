# Methods: mueller

Symbols: `x`, `m`, `mu` as in `amplitude.md`; `S1`, `S2` the complex amplitudes of `amplitude_s1` and
`amplitude_s2`; the result is a Mueller matrix element in the units of `|S|^2` (no unit). Each function calls
the shared routine that gives `S1` and `S2` for one `mu` and then forms one element. Range and errors for all four:
`x` in `[2^-20, 1e4]`, `m` limits as in `coefficients.md`, `mu` finite in `[-1, 1]`, `work` at least
`work_len(x)` elements; `NoValue` when the result is not finite.
Source state: the element formulas are the code's and are not traced to a source that was read. Gap for all four.

## `mueller_s11`

What: the first element, the unpolarized scattered intensity.

Equation: `S11 = (|S1|^2 + |S2|^2) / 2`.

Steps: get `S1`, `S2`; add the squared moduli; halve.

Source: not traced to a source that was read. Gap.

## `mueller_s12`

What: the element that couples polarization to intensity.

Equation: `S12 = (|S2|^2 - |S1|^2) / 2`.

Steps: get `S1`, `S2`; subtract the squared moduli; halve.

Source: not traced to a source that was read. Gap.

## `mueller_s33`

What: the element `S33`.

Equation: `S33 = Re(S2 conj(S1))`.

Steps: get `S1`, `S2`; form `S2 * conj(S1)`; take the real part.

Source: not traced to a source that was read. Gap.

## `mueller_s34`

What: the element `S34`.

Equation: `S34 = Im(S2 conj(S1))`.

Steps: get `S1`, `S2`; form `S2 * conj(S1)`; take the imaginary part.

Source: not traced to a source that was read. Gap.
