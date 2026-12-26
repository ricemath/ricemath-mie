# Methods: complex

Symbols: `z = re + i im`, two real numbers of the type `T` (`f32` or `f64`); no unit. Every method is a
direct form of the definition of complex numbers. The code does no range check; a non-finite part passes
through.

## `Complex::new`

What: build `re + i im`. Steps: store the two parts. Source: definition.

## `Complex::real`

What: build `re + 0 i`. Steps: store `re` and the zero of `T`. Source: definition.

## `Complex::conj`

What: the conjugate. Equation: `conj(z) = re - i im`. Steps: keep `re`, negate `im`. Source: definition.

## `Complex::norm_sqr`

What: the squared modulus. Equation: `|z|^2 = re^2 + im^2`. Steps: `re*re + im*im`; no square root, no
overflow guard. Source: definition.

## `Complex::abs`

What: the modulus. Equation: `|z| = sqrt(re^2 + im^2)`. Steps: `re.hypot(im)`, which avoids an early overflow
or underflow of the squares. Source: definition.

## `Complex::scale`

What: multiply by a real number `s`. Equation: `s z = s re + i s im`. Steps: multiply both parts by `s`.
Source: definition.

## `Complex::is_finite`

What: tell whether both parts are finite. Steps: `re.is_finite() && im.is_finite()`. Source: definition.
