# pyrmathmie

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.

`pyrmathmie` brings these calculations to Python. It is for engineers and scientists who write Python. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathmie
```

The package needs Python 3.11 or later. It has no runtime dependency.
A wheel (a ready-made package) needs no compiler and no Rust. Wheels exist for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux).
- macOS x86_64 and arm64.
- Windows AMD64.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with CPython 3.11 or later | Wheel (abi3) | On PyPI |
| Other platforms that have Rust (for example FreeBSD, riscv64, ppc64le) | Source package | Not on PyPI yet |
| Free-threaded CPython 3.14t (Linux, macOS, Windows) | Wheel (not abi3) | Built on release runs, not on PyPI yet |

The import line is:

```python
import pyrmathmie as mie
```

Read the [install guide](https://github.com/ricemath/ricemath-mie/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-mie/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-mie/blob/main/docs/python-notes.md) for more help. [The Python guide](https://github.com/ricemath/ricemath-mie/blob/main/docs/python.md) explains how the package is built and how it finds its library.

## Quick start

This program calculates the extinction efficiency and the cross section of a water droplet.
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

This program gives an error. The size parameter 0 is outside the allowed range.

```python
import pyrmathmie as mie

try:
    mie.q_ext(0.0, 1.33 + 0j)
except mie.InvalidInputError as error:
    print(type(error).__name__, error.field)
    print(error.reason)
```

The output is:

```text
InvalidInputError x
must be finite and between 2^-20 and 1e4
```

## Functions

`x` is the size parameter. `m` is the complex relative refractive index. `mu` is the cosine of the scattering angle.
Each function also has a single-precision form with the suffix `_f32`. It has the same inputs and result.
The table below is the index. Click a name to go to its section.

| Group | Functions |
| --- | --- |
| Size and memory | [`terms`](#terms), [`work_len`](#work_len) |
| Convert measured values | [`size_parameter`](#size_parameter), [`relative_index`](#relative_index), [`cross_section`](#cross_section) |
| Light removed, redirected or absorbed | [`q_ext`](#q_ext), [`q_sca`](#q_sca), [`q_abs`](#q_abs), [`q_back`](#q_back), [`q_pr`](#q_pr), [`asymmetry`](#asymmetry) |
| Direction, intensity and polarization | [`amplitude_s1`](#amplitude_s1), [`amplitude_s2`](#amplitude_s2), [`mueller_s11`](#mueller_s11), [`mueller_s12`](#mueller_s12), [`mueller_s33`](#mueller_s33), [`mueller_s34`](#mueller_s34), [`phase_function`](#phase_function), [`linear_polarization`](#linear_polarization) |
| Small spheres | [`rayleigh_q_sca`](#rayleigh_q_sca), [`rayleigh_q_abs`](#rayleigh_q_abs), [`rayleigh_q_ext`](#rayleigh_q_ext) |
| Wave contributions | [`coefficients`](#coefficients) |

Some functions of the Rust library are not in Python. Their names are in the next line.

Not in this language: internal_coefficients, lidar_ratio, single_scattering_albedo, mean_q_ext, mean_q_sca, mean_q_abs, forward_amplitude, back_amplitude, q_ext_optical_theorem, henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample, rayleigh_q_back, rayleigh_q_ext_second_order, anomalous_diffraction_q_ext, anomalous_diffraction_q_abs, radius_from_size_parameter, wavelength_from_size_parameter, efficiency_from_cross_section, mass_extinction_coefficient, Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

### `terms`

- **In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

- **Call:** `terms(x: float) -> int`. The single-precision form is `terms_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |

- **Result:** `int`. Unit: count. How many wave contributions (terms) the series needs for this `x`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

print(mie.terms(5.711987))
```

The output is:

```text
23
```

- **Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### `work_len`

- **In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

- **Call:** `work_len(x: float) -> int`. The single-precision form is `work_len_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |

- **Result:** `int`. Unit: count of complex values. How many temporary values a full calculation needs. It is twice `terms(x)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

print(mie.work_len(5.711987))
```

The output is:

```text
46
```

- **Method:** Doubles the term count.

### `size_parameter`

- **In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

- **Call:** `size_parameter(radius: float, wavelength: float, n_medium: float) -> float`. The single-precision form is `size_parameter_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `radius` | `float` | your length unit | Radius of the sphere. | finite and greater than 0 |
  | `wavelength` | `float` | same length unit as radius | Wavelength in vacuum. | finite and greater than 0 |
  | `n_medium` | `float` | none | Real refractive index of the surrounding medium. | finite and greater than 0 |

- **Result:** `float`. Unit: none. The size parameter. It has no Mie range limit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.size_parameter(0.5, 0.55, 1.0)
print(f"{result:.6f}")
```

The output is:

```text
5.711987
```

- **Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### `relative_index`

- **In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

- **Call:** `relative_index(m: complex, n_medium: float) -> complex`. The single-precision form is `relative_index_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `complex` | none | Refractive index of the sphere. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |
  | `n_medium` | `float` | none | Real refractive index of the surrounding medium. | finite and greater than 0 |

- **Result:** `complex`. Unit: none. The relative index. Its size is not capped, so check it before a Mie call.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.relative_index(1.5 + 0.01j, 1.33)
print(f"{result:.6f}")
```

The output is:

```text
1.127820+0.007519j
```

- **Method:** Divides each particle-index part by the real medium index.

### `cross_section`

- **In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

- **Call:** `cross_section(q: float, radius: float) -> float`. The single-precision form is `cross_section_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `float` | none | An efficiency, for example from `q_ext`. | finite and at least 0 |
  | `radius` | `float` | your length unit | Radius of the sphere. | finite and greater than 0 |

- **Result:** `float`. Unit: your length unit squared. The effective area.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.cross_section(3.926392, 0.5)
print(f"{result:.6f}")
```

The output is:

```text
3.083781
```

- **Method:** Multiplies efficiency by the circular outline area.

### `q_ext`

- **In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

- **Call:** `q_ext(x: float, m: complex | float) -> float`. The single-precision form is `q_ext_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `float`. Unit: none. Extinction efficiency.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.q_ext(5.711987, 1.33 + 0j)
print(f"{result:.6f}")
```

The output is:

```text
3.926392
```

- **Method:** Sums the real parts of the Mie coefficients.

### `q_sca`

- **In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

- **Call:** `q_sca(x: float, m: complex | float) -> float`. The single-precision form is `q_sca_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `float`. Unit: none. Scattering efficiency.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.q_sca(5.711987, 1.33 + 0j)
print(f"{result:.6f}")
```

The output is:

```text
3.926392
```

- **Method:** Sums squared moduli of the Mie coefficients.

### `q_abs`

- **In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

- **Call:** `q_abs(x: float, m: complex | float) -> float`. The single-precision form is `q_abs_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `float`. Unit: none. Absorption efficiency. Rounding can give a very small negative value for a sphere that does not absorb.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.q_abs(5.711987, 1.33 + 0j)
print(f"{result:.6f}")
```

The output is:

```text
0.000000
```

- **Method:** Subtracts the scattering sum from the extinction sum.

### `q_back`

- **In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

- **Call:** `q_back(x: float, m: complex | float) -> float`. The single-precision form is `q_back_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `float`. Unit: none. Backscattering efficiency: four pi times the backward cross section per steradian, divided by the area of the circular outline.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.q_back(5.711987, 1.33 + 0j)
print(f"{result:.6f}")
```

The output is:

```text
0.505199
```

- **Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### `q_pr`

- **In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

- **Call:** `q_pr(x: float, m: complex | float) -> float`. The single-precision form is `q_pr_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `float`. Unit: none. Radiation pressure efficiency.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.q_pr(5.711987, 1.33 + 0j)
print(f"{result:.6f}")
```

The output is:

```text
0.567092
```

- **Method:** Combines extinction with the direction-weighted scattering sum.

### `asymmetry`

- **In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

- **Call:** `asymmetry(x: float, m: complex | float) -> float`. The single-precision form is `asymmetry_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `float`. Unit: none. Mean cosine of the scattering angle.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. The scattering can be zero. Then the mean has no value. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.asymmetry(5.711987, 1.33 + 0j)
print(f"{result:.6f}")
```

The output is:

```text
0.855569
```

- **Method:** Divides the direction-weighted scattering sum by the scattering sum.

### `amplitude_s1`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

- **Call:** `amplitude_s1(x: float, m: complex | float, mu: float) -> complex`. The single-precision form is `amplitude_s1_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |
  | `mu` | `float` | none | Cosine of the scattering angle: 1 is forward, 0 is sideways, -1 is backward. | finite, from -1 to 1 |

- **Result:** `complex`. Unit: none. Complex amplitude S1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.amplitude_s1(5.711987, 1.33 + 0j, 0.5)
print(f"{result:.6f}")
```

The output is:

```text
-2.914897+0.018024j
```

- **Method:** Sums the angular Mie series with angular recurrences.

### `amplitude_s2`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

- **Call:** `amplitude_s2(x: float, m: complex | float, mu: float) -> complex`. The single-precision form is `amplitude_s2_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |
  | `mu` | `float` | none | Cosine of the scattering angle: 1 is forward, 0 is sideways, -1 is backward. | finite, from -1 to 1 |

- **Result:** `complex`. Unit: none. Complex amplitude S2.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.amplitude_s2(5.711987, 1.33 + 0j, 0.5)
print(f"{result:.6f}")
```

The output is:

```text
-3.249064-0.820412j
```

- **Method:** Sums the angular Mie series with angular recurrences.

### `mueller_s11`

- **In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

- **Call:** `mueller_s11(x: float, m: complex | float, mu: float) -> float`. The single-precision form is `mueller_s11_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |
  | `mu` | `float` | none | Cosine of the scattering angle: 1 is forward, 0 is sideways, -1 is backward. | finite, from -1 to 1 |

- **Result:** `float`. Unit: none. Mueller element S11 (intensity).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.mueller_s11(5.711987, 1.33 + 0j, 0.5)
print(f"{result:.6f}")
```

The output is:

```text
9.863220
```

- **Method:** Averages the two squared amplitude moduli.

### `mueller_s12`

- **In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

- **Call:** `mueller_s12(x: float, m: complex | float, mu: float) -> float`. The single-precision form is `mueller_s12_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |
  | `mu` | `float` | none | Cosine of the scattering angle: 1 is forward, 0 is sideways, -1 is backward. | finite, from -1 to 1 |

- **Result:** `float`. Unit: none. Mueller element S12. It is half of the S2 intensity minus the S1 intensity.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.mueller_s12(5.711987, 1.33 + 0j, 0.5)
print(f"{result:.6f}")
```

The output is:

```text
1.366272
```

- **Method:** Takes half the difference of the squared amplitude moduli.

### `mueller_s33`

- **In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

- **Call:** `mueller_s33(x: float, m: complex | float, mu: float) -> float`. The single-precision form is `mueller_s33_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |
  | `mu` | `float` | none | Cosine of the scattering angle: 1 is forward, 0 is sideways, -1 is backward. | finite, from -1 to 1 |

- **Result:** `float`. Unit: none. Mueller element S33.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.mueller_s33(5.711987, 1.33 + 0j, 0.5)
print(f"{result:.6f}")
```

The output is:

```text
9.455899
```

- **Method:** Takes the real part of S2 times the conjugate of S1.

### `mueller_s34`

- **In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

- **Call:** `mueller_s34(x: float, m: complex | float, mu: float) -> float`. The single-precision form is `mueller_s34_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |
  | `mu` | `float` | none | Cosine of the scattering angle: 1 is forward, 0 is sideways, -1 is backward. | finite, from -1 to 1 |

- **Result:** `float`. Unit: none. Mueller element S34, for time factor `exp(-i omega t)` and a positive imaginary index for absorption.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.mueller_s34(5.711987, 1.33 + 0j, 0.5)
print(f"{result:.6f}")
```

The output is:

```text
2.449976
```

- **Method:** Takes the imaginary part of S2 times the conjugate of S1.

### `phase_function`

- **In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

- **Call:** `phase_function(x: float, m: complex | float, mu: float) -> float`. The single-precision form is `phase_function_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |
  | `mu` | `float` | none | Cosine of the scattering angle: 1 is forward, 0 is sideways, -1 is backward. | finite, from -1 to 1 |

- **Result:** `float`. Unit: sr^-1. Phase function. Its integral over all directions is 1 for unpolarized light.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. The scattering can be zero. Then the function has no value. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.phase_function(5.711987, 1.33 + 0j, 0.5)
print(f"{result:.6f}")
```

The output is:

```text
0.024508
```

- **Method:** Divides angular intensity by the total scattering normalization.

### `linear_polarization`

- **In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

- **Call:** `linear_polarization(x: float, m: complex | float, mu: float) -> float`. The single-precision form is `linear_polarization_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |
  | `mu` | `float` | none | Cosine of the scattering angle: 1 is forward, 0 is sideways, -1 is backward. | finite, from -1 to 1 |

- **Result:** `float`. Unit: none. Degree of linear polarization. A positive value means a preference for the direction perpendicular to the scattering plane.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. The intensity can be zero. Then the degree of polarization has no value. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.linear_polarization(5.711987, 1.33 + 0j, 0.5)
print(f"{result:.6f}")
```

The output is:

```text
-0.138522
```

- **Method:** Divides the difference of the S1 and S2 intensities by their sum.

### `rayleigh_q_sca`

- **In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

- **Call:** `rayleigh_q_sca(x: float, m: complex) -> float`. The single-precision form is `rayleigh_q_sca_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite and greater than 0, no upper limit |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `float`. Unit: none. Scattering efficiency. The function does not check that the sphere is small.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. A zero denominator in the small-sphere response also gives no value. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.rayleigh_q_sca(0.1, 1.5 + 0.01j)
print(f"{result:.6f}")
```

The output is:

```text
0.000023
```

- **Method:** Uses the Rayleigh dipole expression.

### `rayleigh_q_abs`

- **In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

- **Call:** `rayleigh_q_abs(x: float, m: complex) -> float`. The single-precision form is `rayleigh_q_abs_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite and greater than 0, no upper limit |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `float`. Unit: none. Absorption efficiency. The function does not check that the sphere is small.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. A zero denominator in the small-sphere response also gives no value. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.rayleigh_q_abs(0.1, 1.5 + 0.01j)
print(f"{result:.6f}")
```

The output is:

```text
0.001993
```

- **Method:** Uses the imaginary part of the Rayleigh dipole response.

### `rayleigh_q_ext`

- **In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

- **Call:** `rayleigh_q_ext(x: float, m: complex) -> float`. The single-precision form is `rayleigh_q_ext_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite and greater than 0, no upper limit |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `float`. Unit: none. Extinction efficiency. The function does not check that the sphere is small.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. A zero denominator in the small-sphere response also gives no value. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

result = mie.rayleigh_q_ext(0.1, 1.5 + 0.01j)
print(f"{result:.6f}")
```

The output is:

```text
0.002016
```

- **Method:** Adds the Rayleigh scattering and absorption expressions.

### `coefficients`

- **In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

- **Call:** `coefficients(x: float, m: complex | float) -> tuple[list[complex], list[complex]]`. The single-precision form is `coefficients_f32`. It has the same signature.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter: a number that compares the sphere radius with the wavelength in the medium. | finite, from `2^-20` to `1e4` |
  | `m` | `complex or float` | none | Relative refractive index: the sphere index divided by the medium index. The imaginary part describes absorption. | real and imaginary parts finite and not negative, `0 < abs(m) <= 1000` |

- **Result:** `tuple[list[complex], list[complex]]`. Unit: none. The Mie coefficients `a_n` and `b_n`. Each list has `terms(x)` values. Order 1 is at index 0. Each value is a Python `complex`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is outside its limits above. Correct the value.
  - `NoValueError` (also an `ArithmeticError`): the inputs are valid but the result is not finite. Change the inputs.
  - `TypeError`: an argument has a wrong type, for example a string. Pass numbers.
- **Example:**

```python
import pyrmathmie as mie

a, b = mie.coefficients(5.711987, 1.33 + 0j)
print(len(a), len(b))
print(f"a_1 = {a[0]:.6f}")
print(f"b_1 = {b[0]:.6f}")
```

The output is:

```text
23 23
a_1 = 0.946780+0.224473j
b_1 = 0.910390+0.285622j
```

- **Method:** Uses downward and upward recurrences for the Mie coefficients.

## Measured inputs

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Six functions also accept measured numbers: `size_parameter`, `relative_index`,
`cross_section`, `rayleigh_q_sca`, `rayleigh_q_abs`, `rayleigh_q_ext` and their `_f32`
twins. A measured number is any object with numeric `nominal` and `std_dev` attributes.
It can stand at any scalar position and can be mixed with plain numbers. For `m`, the
`std_dev` belongs to the real part and the imaginary part is exact. The measured path
needs the C library (`RICEMATH_MIE_LIB`).

**Plain calls do not change.** A call with plain numbers has the same signature, the same
errors, the same result bits and the same speed as before. The measured path starts only
after an argument that is not a plain number is found.

Plain call:

```python
import pyrmathmie as mie

print(mie.size_parameter(0.5, 0.55, 1.0))
```

Side by side, with a measured radius (`radius` is any object with `nominal` and `std_dev`):

| Call | Result |
|---|---|
| `mie.size_parameter(0.5, 0.55, 1.0)` | a `float` |
| `mie.size_parameter(radius, 0.55, 1.0)` | the caller's type: `nominal` equals the plain result |

- Each result is `value + sum(g[i] * (x[i] - x[i].nominal))`, built with the caller's operators.
- If the caller's type has a `covariance(a, b)` function, the C call receives the correlations.
- `relative_index` returns an `UncertainComplex` with `real`, `imag` and `unavailable`.
- An input within 2 standard deviations of a limit gives a `NearLimitWarning` (a `UserWarning`).
- A field without a valid uncertainty is `None`, with its reason in `unavailable`. If no field is left, the call raises an error.
- A bad `std_dev` raises an error that is a `MieError` and a `ValueError` and names `std_dev`.
- A list or array of measured numbers raises `TypeError`.

## Errors

The package has these exception classes:

- `MieError`: the base class of the calculation errors. Its base class is `Exception`.
- `InvalidInputError`: an argument breaks an input rule. It is also a `ValueError`.
- `NoValueError`: valid inputs have no finite result. It is also an `ArithmeticError`.
- `LibraryNotFoundError`: the package could not load its library at import. It is an `OSError`.

`MieError` and its subclasses have these attributes:

- `code`: the number of the error.
- `status`: the kind of error as a number.
- `kind_name`: the kind of error as text.
- `position`: the position of the bad argument (the first is 0), or `None`.
- `field`: the name of the bad input.
- `reason`: a short text that says what is wrong.

```python
import pyrmathmie as mie

try:
    mie.phase_function(5.711987, 1.33 + 0j, 2.0)
except mie.InvalidInputError as error:
    print("bad input:", error.field, "| position:", error.position)
    print("kind:", error.kind_name, "| reason:", error.reason)
except mie.NoValueError as error:
    print("no value:", error.reason)
except mie.MieError as error:
    print("other error:", error)
```

The output is:

```text
bad input: mu | position: 2
kind: invalid_input | reason: must be finite and between -1 and 1
```

An argument of a wrong type, for example a string, raises `TypeError`.

## Number types

Use the same function name for these number types:

| Inputs in real argument positions | Calculation | Example | Output |
| --- | --- | --- | --- |
| All `float` | The usual double precision calculation | `mie.terms(1.0)` | `12` |
| `int` | The ratio calculation, with checked integers | `mie.terms(1)` | `12` |
| `fractions.Fraction` | The ratio calculation | `mie.terms(Fraction(1, 1))` | `12` |
| All `numpy.float32` | The single precision calculation | `mie.terms(np.float32(1.0))` | `12` |

For the examples above, use `from fractions import Fraction` and `import numpy as np`
for the rows that need them. The package does not import NumPy. It recognizes
`numpy.float32` after you import NumPy yourself. The complex index `m` is separate
from the real argument positions and still accepts `complex` or `float`.

A `float` beside an integer or fraction selects the usual double precision calculation.
Integers in that call are checked before conversion. An integer that double precision
cannot hold exactly, such as `2**53 + 1`, raises `ValueError` in a rounded calculation.
Ratios have signed 64-bit numerators and positive signed 64-bit denominators. Larger
ratios raise `ValueError`. `Fraction(1, 0)` raises `ZeroDivisionError` before a call.
A fraction is rounded once for a calculation whose result is floating point.
An exact ratio result is returned as a `Fraction`; none of the currently exposed
operations has an exact ratio result. `bool` is refused with `TypeError`.

The existing `_f32` names remain available. They round inputs to single precision
and return Python numbers. An input above the range of single precision is refused
by the input checks. Counts remain integers. `coefficients` returns two lists of
complex values, with call-local work storage for every form.

These catalogue operations have no Python forms because the current package has
no public binding for them:

`forward_amplitude`, `back_amplitude`, `q_ext_optical_theorem`, `lidar_ratio`, `internal_coefficients`, `single_scattering_albedo`, `anomalous_diffraction_q_ext`, `anomalous_diffraction_q_abs`, `henyey_greenstein_phase`, `henyey_greenstein_sample`, `rayleigh_phase`, `rayleigh_phase_sample`, `radius_from_size_parameter`, `wavelength_from_size_parameter`, `efficiency_from_cross_section`, `mass_extinction_coefficient`, `rayleigh_q_back`, `rayleigh_q_ext_second_order`.

The array operations `rayleigh_q_sca_batch`, `rayleigh_q_abs_batch`, `rayleigh_q_ext_batch`, `mean_q_ext`, `mean_q_sca`, `mean_q_abs` have no Python forms: this package exposes scalar inputs only and has no array buffer binding for these operations.

The time convention is `exp(-i omega t)`. Absorption has a positive imaginary index.
Rayleigh functions need finite `x > 0`; use them where the small-sphere approximation applies.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-mie/blob/main/docs/validation-report.json) compares the library with reference values from mpmath, scipy and numpy.
The report covers 23 functions in double and single precision. It has 16,075 test rows, and 522 of them check input errors.
Each error is in units of `eps * scale`. Here `eps` is the machine epsilon (the smallest step of the number format) and `scale` is the size of the reference value. These are not relative errors.
The largest error in double precision is 2.59 (`coefficients`). The largest error in single precision is 3.597 (`q_ext`).
The bounds apply to the tested rows. They give no accuracy guarantee for all inputs.

The batch functions are available in the Rust library only.

## Release notes

**Python 0.1.2 (2026-12-14)**

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

**Python 0.1.1 (2026-12-11)**

- First release of `pyrmathmie` on PyPI. Install it with `pip install pyrmathmie`.
- It gives the sphere-scattering calculations of this page, in double and single precision.
- It returns the same result bits as the Rust core.

The full list of changes is in the [CHANGELOG](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.d/_frame.md).

## Help

If you find an error or need help, open an issue on the [issues page](https://github.com/ricemath/ricemath-mie/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
