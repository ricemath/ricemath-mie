# pyrmathmie

`pyrmathmie` calculates Mie scattering by a homogeneous sphere.
It gives efficiencies, scattering amplitudes, Mueller matrix elements and Rayleigh limits.
It is for engineers and scientists who use Python.
The method is the Mie series with Riccati–Bessel recurrences and a modified Wiscombe-form term rule.

## Install

```sh
pip install pyrmathmie
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux).
- macOS x86_64 and arm64.
- Windows AMD64.

A wheel needs no compiler and no Rust. A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-mie/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-mie/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-mie/blob/main/docs/python-notes.md).

## Example

This example calculates the extinction efficiency and cross section of a water droplet.
The radius and the vacuum wavelength are in micrometres.

```python
import pyrmathmie as mie

x = mie.size_parameter(0.5, 0.55, 1.0)  # radius, vacuum wavelength, medium index
m = 1.33 + 0j  # sphere index relative to the medium
q = mie.q_ext(x, m)
print(f"x = {x:.6f}")
print(f"q_ext = {q:.6f}")
print(f"cross_section = {mie.cross_section(q, 0.5):.6f} um^2")
```

The output is:

```text
x = 5.711987
q_ext = 3.926392
cross_section = 3.083781 um^2
```

## What you can calculate

`x` is the size parameter. `m` is the complex relative refractive index.
`mu` is the cosine of the scattering angle.
Each function also has a single-precision twin with the suffix `_f32`.

- Efficiencies: `q_ext` (extinction), `q_sca` (scattering), `q_abs` (absorption), `q_back` (backscattering).
- Momentum: `asymmetry` (mean cosine of the angle), `q_pr` (radiation pressure).
- Angles: `amplitude_s1` and `amplitude_s2` (complex amplitudes), `phase_function` (in `sr^-1`).
- Polarization: `mueller_s11`, `mueller_s12`, `mueller_s33`, `mueller_s34` (Mueller elements), `linear_polarization`.
- Small spheres: `rayleigh_q_sca`, `rayleigh_q_abs`, `rayleigh_q_ext` (Rayleigh dipole limit).
- Inputs and units: `size_parameter`, `relative_index`, `cross_section` (input length unit squared).
- Series data: `coefficients` (lists `a_n` and `b_n`), `terms` (term count), `work_len` (work element count).

[The Python guide](https://github.com/ricemath/ricemath-mie/blob/main/docs/python.md) gives the arguments and result types.

## Errors and number types

The package has these exception classes:

- `MieError`: the base class of the calculation errors.
- `InvalidInputError`: an argument breaks an input rule. It is also a `ValueError`.
- `NoValueError`: valid inputs have no finite result. It is also an `ArithmeticError`.
- `LibraryNotFoundError`: the C library did not load at import. It is an `OSError`.

`MieError` and its subclasses have `code`, `status`, `kind_name`, `position`, `field` and `reason`.
An argument of a wrong type, for example a string, raises `TypeError`.

Real arguments accept `float` and `int`. The index `m` also accepts `complex`.
Functions return `float`, `complex` or `int` values.
`coefficients` returns two lists of `complex` values.
Each `_f32` function rounds its inputs to f32 and calculates in f32.
It then returns the results as Python numbers. Counts stay integers.

The input rules are:

- Mie series functions, `terms` and `work_len` need finite `x` in `[2^-20, 1e4]`.
- Rayleigh functions need finite `x > 0`. Use them only where the dipole approximation applies.
- A refractive index has finite, nonnegative real and imaginary parts, and `0 < |m| <= 1000`.
- The time convention is `exp(-i omega t)`. Absorption has a positive imaginary index.
- Angle functions need finite `mu` in `[-1, 1]`.

## Accuracy

[The validation report](https://github.com/ricemath/ricemath-mie/blob/main/docs/validation-report.json)
covers 23 functions of the Rust core in f64 and f32.
It records 16,075 replay rows, which include 522 input-error rows.
Its worst errors are in units of `eps * scale` (machine epsilon times the reference scale).
These are not relative errors.
The reference values come from mpmath, scipy and numpy.
The bounds apply to the tested rows. They give no accuracy guarantee for all inputs.

## Rust core

The package calls the Rust crate [`ricemath-mie`](https://crates.io/crates/ricemath-mie).
The package holds no numerical formulas of its own.

## Licence

`MIT OR Apache-2.0`
