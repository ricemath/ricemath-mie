# pyrmathmie

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.

`pyrmathmie` brings this library to Python. You need no knowledge of Rust.

## Install

```sh
pip install pyrmathmie
```

- The package needs Python 3.11 or later.
- Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- A wheel needs no compiler and no other package.

Import the package in your program:

```python
import pyrmathmie as mie
```

## Quick start

This program calculates how much light a water droplet removes from a beam.
The radius and the wavelength are in micrometres. `m` is the index of the droplet relative to the air.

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

This program shows an error. The size parameter 0 is outside the limits.

```python
import pyrmathmie as mie

try:
    mie.q_ext(0.0, 1.33 + 0j)
except mie.InvalidInputError as error:
    print(error.kind_name)
    print(error.field)
    print(error.reason)
```

The output is:

```text
invalid_input
x
must be finite and between 2^-20 and 1e4
```

## Functions

Each name links to its section. Each function also has a single-precision form with the suffix `_f32`.

- Convert physical values: [`size_parameter`](#size_parameter), [`relative_index`](#relative_index), [`cross_section`](#cross_section).
- Efficiencies: [`q_ext`](#q_ext), [`q_sca`](#q_sca), [`q_abs`](#q_abs), [`q_back`](#q_back), [`q_pr`](#q_pr), [`asymmetry`](#asymmetry).
- Angles and polarization: [`amplitude_s1`](#amplitude_s1), [`amplitude_s2`](#amplitude_s2), [`mueller_s11`](#mueller_s11), [`mueller_s12`](#mueller_s12), [`mueller_s33`](#mueller_s33), [`mueller_s34`](#mueller_s34), [`phase_function`](#phase_function), [`linear_polarization`](#linear_polarization).
- Small spheres: [`rayleigh_q_sca`](#rayleigh_q_sca), [`rayleigh_q_abs`](#rayleigh_q_abs), [`rayleigh_q_ext`](#rayleigh_q_ext).
- Series data: [`terms`](#terms), [`work_len`](#work_len), [`coefficients`](#coefficients).

These functions of the Rust library have no Python name, so they have no section. The line below lists them in the form that the page check reads.

Not in this language: internal_coefficients, lidar_ratio, single_scattering_albedo, mean_q_ext, mean_q_sca, mean_q_abs, forward_amplitude, back_amplitude, q_ext_optical_theorem, henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample, rayleigh_q_back, rayleigh_q_ext_second_order, anomalous_diffraction_q_ext, anomalous_diffraction_q_abs, radius_from_size_parameter, wavelength_from_size_parameter, efficiency_from_cross_section, mass_extinction_coefficient, Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite

`x` is the size parameter: two pi times the radius, divided by the wavelength in the medium. `m` is the complex relative refractive index. `mu` is the cosine of the scattering angle.

### `size_parameter`

- **In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

- **Call:** `mie.size_parameter(radius: float, wavelength: float, n_medium: float) -> float`. The single-precision form is `mie.size_parameter_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `radius` | `float` | your length unit | Radius of the sphere. | finite, greater than 0 |
  | `wavelength` | `float` | same length unit | Wavelength in vacuum. | finite, greater than 0 |
  | `n_medium` | `float` | none | Real refractive index of the medium. | finite, greater than 0 |

- **Result:** `float`, the size parameter, no unit. The Mie limit does not apply to this result.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.size_parameter(0.5, 0.55, 1.0))
  ```

  ```text
  5.711986642890532
  ```

- **Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### `relative_index`

- **In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

- **Call:** `mie.relative_index(m: complex, n_medium: float) -> complex`. The single-precision form is `mie.relative_index_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `complex` | none | Refractive index of the sphere. | finite, parts at least 0, 0 < abs(m) <= 1000 |
  | `n_medium` | `float` | none | Real refractive index of the medium. | finite, greater than 0 |

- **Result:** `complex`, the relative index, no unit. Its size is not capped: check it before you use it.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.relative_index(1.5 + 0.01j, 1.33))
  ```

  ```text
  (1.1278195488721805+0.007518796992481203j)
  ```

- **Method:** Divides each particle-index part by the real medium index.

### `cross_section`

- **In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

- **Call:** `mie.cross_section(q: float, radius: float) -> float`. The single-precision form is `mie.cross_section_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `float` | none | An efficiency, for example from `q_ext`. | finite, at least 0 |
  | `radius` | `float` | your length unit | Radius of the sphere. | finite, greater than 0 |

- **Result:** `float`, an area in your length unit squared.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.cross_section(3.926392, 0.5))
  ```

  ```text
  3.0837810655784335
  ```

- **Method:** Multiplies efficiency by the circular outline area.

### `q_ext`

- **In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

- **Call:** `mie.q_ext(x: float, m: _Index) -> float`. The single-precision form is `mie.q_ext_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** `float`, the extinction efficiency, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.q_ext(5.0, 1.33 + 0.001j))
  ```

  ```text
  3.579847888554948
  ```

- **Method:** Sums the real parts of the Mie coefficients.

### `q_sca`

- **In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

- **Call:** `mie.q_sca(x: float, m: _Index) -> float`. The single-precision form is `mie.q_sca_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** `float`, the scattering efficiency, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.q_sca(5.0, 1.33 + 0.001j))
  ```

  ```text
  3.5587675125120763
  ```

- **Method:** Sums squared moduli of the Mie coefficients.

### `q_abs`

- **In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

- **Call:** `mie.q_abs(x: float, m: _Index) -> float`. The single-precision form is `mie.q_abs_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** `float`, the absorption efficiency, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.q_abs(5.0, 1.33 + 0.001j))
  ```

  ```text
  0.021080376042871763
  ```

- **Method:** Subtracts the scattering sum from the extinction sum.

### `q_back`

- **In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

- **Call:** `mie.q_back(x: float, m: _Index) -> float`. The single-precision form is `mie.q_back_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** `float`, the backscattering efficiency, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.q_back(5.0, 1.33 + 0.001j))
  ```

  ```text
  0.33306366430954315
  ```

- **Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### `q_pr`

- **In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

- **Call:** `mie.q_pr(x: float, m: _Index) -> float`. The single-precision form is `mie.q_pr_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** `float`, the radiation pressure efficiency, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.q_pr(5.0, 1.33 + 0.001j))
  ```

  ```text
  0.5685916142476737
  ```

- **Method:** Combines extinction with the direction-weighted scattering sum.

### `asymmetry`

- **In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

- **Call:** `mie.asymmetry(x: float, m: _Index) -> float`. The single-precision form is `mie.asymmetry_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** `float`, the mean cosine of the scattering angle, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs. Also `NoValueError` when the scattering is zero.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.asymmetry(5.0, 1.33 + 0.001j))
  ```

  ```text
  0.8461514453304867
  ```

- **Method:** Divides the direction-weighted scattering sum by the scattering sum.

### `amplitude_s1`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

- **Call:** `mie.amplitude_s1(x: float, m: _Index, mu: float) -> complex`. The single-precision form is `mie.amplitude_s1_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |
  | `mu` | `float` | none | Cosine of the scattering angle. | finite, from -1 to 1 |

- **Result:** `complex`, the S1 amplitude, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.amplitude_s1(5.0, 1.33 + 0.001j, 0.5))
  ```

  ```text
  (-3.086075186750061+1.5214643177135785j)
  ```

- **Method:** Sums the angular Mie series with angular recurrences.

### `amplitude_s2`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

- **Call:** `mie.amplitude_s2(x: float, m: _Index, mu: float) -> complex`. The single-precision form is `mie.amplitude_s2_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |
  | `mu` | `float` | none | Cosine of the scattering angle. | finite, from -1 to 1 |

- **Result:** `complex`, the S2 amplitude, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.amplitude_s2(5.0, 1.33 + 0.001j, 0.5))
  ```

  ```text
  (-2.546120983949529+1.3867806961900235j)
  ```

- **Method:** Sums the angular Mie series with angular recurrences.

### `mueller_s11`

- **In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

- **Call:** `mie.mueller_s11(x: float, m: _Index, mu: float) -> float`. The single-precision form is `mie.mueller_s11_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |
  | `mu` | `float` | none | Cosine of the scattering angle. | finite, from -1 to 1 |

- **Result:** `float`, the S11 element, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.mueller_s11(5.0, 1.33 + 0.001j, 0.5))
  ```

  ```text
  10.122303246291736
  ```

- **Method:** Averages the two squared amplitude moduli.

### `mueller_s12`

- **In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

- **Call:** `mie.mueller_s12(x: float, m: _Index, mu: float) -> float`. The single-precision form is `mie.mueller_s12_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |
  | `mu` | `float` | none | Cosine of the scattering angle. | finite, from -1 to 1 |

- **Result:** `float`, the S12 element, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.mueller_s12(5.0, 1.33 + 0.001j, 0.5))
  ```

  ```text
  -1.7164104820583317
  ```

- **Method:** Takes half the difference of the squared amplitude moduli.

### `mueller_s33`

- **In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

- **Call:** `mie.mueller_s33(x: float, m: _Index, mu: float) -> float`. The single-precision form is `mie.mueller_s33_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |
  | `mu` | `float` | none | Cosine of the scattering angle. | finite, from -1 to 1 |

- **Result:** `float`, the S33 element, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.mueller_s33(5.0, 1.33 + 0.001j, 0.5))
  ```

  ```text
  9.967458136777408
  ```

- **Method:** Takes the real part of S2 times the conjugate of S1.

### `mueller_s34`

- **In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

- **Call:** `mie.mueller_s34(x: float, m: _Index, mu: float) -> float`. The single-precision form is `mie.mueller_s34_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |
  | `mu` | `float` | none | Cosine of the scattering angle. | finite, from -1 to 1 |

- **Result:** `float`, the S34 element, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.mueller_s34(5.0, 1.33 + 0.001j, 0.5))
  ```

  ```text
  -0.4058772703150111
  ```

- **Method:** Takes the imaginary part of S2 times the conjugate of S1.

### `phase_function`

- **In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

- **Call:** `mie.phase_function(x: float, m: _Index, mu: float) -> float`. The single-precision form is `mie.phase_function_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |
  | `mu` | `float` | none | Cosine of the scattering angle. | finite, from -1 to 1 |

- **Result:** `float`, the phase function in sr^-1. Its integral over all directions is 1.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs. Also `NoValueError` when the scattering is zero.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.phase_function(5.0, 1.33 + 0.001j, 0.5))
  ```

  ```text
  0.03621511304592707
  ```

- **Method:** Divides angular intensity by the total scattering normalization.

### `linear_polarization`

- **In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

- **Call:** `mie.linear_polarization(x: float, m: _Index, mu: float) -> float`. The single-precision form is `mie.linear_polarization_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |
  | `mu` | `float` | none | Cosine of the scattering angle. | finite, from -1 to 1 |

- **Result:** `float`, the degree of linear polarization, no unit.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs. Also `NoValueError` when the intensity is zero.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.linear_polarization(5.0, 1.33 + 0.001j, 0.5))
  ```

  ```text
  0.16956718646886335
  ```

- **Method:** Divides the difference of the S1 and S2 intensities by their sum.

### `rayleigh_q_sca`

- **In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

- **Call:** `mie.rayleigh_q_sca(x: float, m: complex) -> float`. The single-precision form is `mie.rayleigh_q_sca_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, greater than 0, no upper limit |
  | `m` | `complex` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** `float`, the scattering efficiency, no unit. Python does not check that the sphere is small.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs. Also `NoValueError` when the small-sphere response has a zero denominator.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.rayleigh_q_sca(0.01, 1.5 + 0.01j))
  ```

  ```text
  2.3077583311098966e-09
  ```

- **Method:** Uses the Rayleigh dipole expression.

### `rayleigh_q_abs`

- **In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

- **Call:** `mie.rayleigh_q_abs(x: float, m: complex) -> float`. The single-precision form is `mie.rayleigh_q_abs_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, greater than 0, no upper limit |
  | `m` | `complex` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** `float`, the absorption efficiency, no unit. Python does not check that the sphere is small.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs. Also `NoValueError` when the small-sphere response has a zero denominator.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.rayleigh_q_abs(0.01, 1.5 + 0.01j))
  ```

  ```text
  0.00019930740665116087
  ```

- **Method:** Uses the imaginary part of the Rayleigh dipole response.

### `rayleigh_q_ext`

- **In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

- **Call:** `mie.rayleigh_q_ext(x: float, m: complex) -> float`. The single-precision form is `mie.rayleigh_q_ext_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, greater than 0, no upper limit |
  | `m` | `complex` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** `float`, the extinction efficiency, no unit. Python does not check that the sphere is small.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs. Also `NoValueError` when the small-sphere response has a zero denominator.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.rayleigh_q_ext(0.01, 1.5 + 0.01j))
  ```

  ```text
  0.00019930971440949199
  ```

- **Method:** Adds the Rayleigh scattering and absorption expressions.

### `terms`

- **In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

- **Call:** `mie.terms(x: float) -> int`. The single-precision form is `mie.terms_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |

- **Result:** `int`, a count of wave terms, no unit. Use it to know how large the series is.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.terms(2.0))
  ```

  ```text
  15
  ```

- **Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### `work_len`

- **In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

- **Call:** `mie.work_len(x: float) -> int`. The single-precision form is `mie.work_len_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |

- **Result:** `int`, a count of temporary complex values, no unit. It is twice `terms(x)`.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit.

- **Example:**

  ```python
  import pyrmathmie as mie

  print(mie.work_len(2.0))
  ```

  ```text
  30
  ```

- **Method:** Doubles the term count.

### `coefficients`

- **In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

- **Call:** `mie.coefficients(x: float, m: _Index) -> tuple[list[complex], list[complex]]`. The single-precision form is `mie.coefficients_f32` with the same arguments.

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Size parameter of the sphere. | finite, from 2^-20 to 1e4 |
  | `m` | `complex or float` | none | Refractive index of the sphere relative to the medium. | finite, real and imaginary parts at least 0, 0 < abs(m) <= 1000 |

- **Result:** A `tuple` of two `list` objects of `complex` values `(a, b)`, no unit. Each list has `terms(x)` items. Item 0 is order 1.

- **Errors:** `InvalidInputError` (also a `ValueError`): An input breaks a limit in the table. Change the input to fit the limit. `NoValueError` (also an `ArithmeticError`): The result is not a finite number. Use other inputs.

- **Example:**

  ```python
  import pyrmathmie as mie

  a, b = mie.coefficients(2.0, 1.33 + 0j)
  print(len(a), len(b))
  print(f"a1 = {a[0]:.6f}")
  ```

  ```text
  15 15
  a1 = 0.227926-0.419495j
  ```

- **Method:** Uses downward and upward recurrences for the Mie coefficients.

## Errors

Every error from the calculation is a `MieError`. There are three classes:

- `InvalidInputError`: an argument breaks an input rule. It is also a `ValueError`.
- `NoValueError`: the inputs are valid, but the result is not a finite number. It is also an `ArithmeticError`.
- `LibraryNotFoundError`: the package cannot load its compiled library when you import it. It is an `OSError`.

An argument of the wrong type, for example a string, raises `TypeError`.
A `MieError` has these attributes:

- `code`: the number of the error.
- `status`: the kind of the error as a number.
- `kind_name`: the kind of the error as text.
- `position`: the index of the failing term, or `None`.
- `field`: the name of the argument that failed.
- `reason`: a sentence that tells the cause.

```python
import pyrmathmie as mie

try:
    mie.phase_function(5.0, 1.33 + 0j, 2.0)
except mie.InvalidInputError as error:
    print(type(error).__name__, error.kind_name)
    print(error.field, "-", error.reason)
    print(isinstance(error, ValueError))
```

The output is:

```text
InvalidInputError invalid_input
mu - must be finite and between -1 and 1
True
```

For the details of the library, read [the Python guide](https://github.com/ricemath/ricemath-mie/blob/main/docs/python.md).

## Number types

- A real argument can be a `float` or an `int`. The index `m` can also be a `complex`.
- A function returns a `float`, a `complex` or an `int`. `coefficients` returns two lists of `complex` values.
- A function with the suffix `_f32` rounds its inputs to single precision and calculates in single precision. It then returns Python numbers. Counts stay integers.
- The time convention is `exp(-i omega t)`. A sphere that absorbs light has a positive imaginary index.

## Accuracy

[The validation report](https://github.com/ricemath/ricemath-mie/blob/main/docs/validation-report.json) compares 23 functions of the library, in double and in single precision, with reference values from mpmath, scipy and numpy.
It holds 16,075 test rows. Of these, 522 rows check input errors.
The report gives the largest error in units of `eps * scale`. `eps` is the machine epsilon (the smallest relative step of the number type). `scale` is the size of the reference value. These are not relative errors.
The bounds hold for the tested rows only. They are no guarantee for all inputs.

## Release notes

Newest first. Read [the full change log](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.md).

### Python 0.1.1 (2026-12-11)

- Install `pyrmathmie` from PyPI to use the sphere-scattering calculations from Python.
- The functions give the same result bits as the Rust library.
- The package has type hints and no runtime dependency.

## Help

Ask a question or report a fault on [the issues page](https://github.com/ricemath/ricemath-mie/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
