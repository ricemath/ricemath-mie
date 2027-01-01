# @ricemath/mie, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.


## Install

```sh
npm install @ricemath/mie
```

Version 0.1.1 is available from npm (2026-12-11).
Use Node 22 or later, or a browser with ES modules and WebAssembly.
The package is an ES module. It includes its TypeScript declarations.
Use `import { load } from "@ricemath/mie";` in JavaScript or TypeScript.
No native library is needed. The same WebAssembly file runs on each host platform.

## Quick start

Save this complete Node program as `example.mjs`. Run `node example.mjs`.
The particle index is 1.33, as for water in air.

```js
import { load } from "@ricemath/mie";
const mie = await load();
const m = { re: 1.33, im: 0 };
console.log(mie.f64.qExt(5, m).toFixed(6));
console.log(mie.f64.asymmetry(5, m).toFixed(6));
console.log(mie.f64.sizeParameter(0.5, 0.55, 1).toFixed(6));
```

```text
3.591033
0.845340
5.711987
```

This complete Node program shows an input error.

```js
import { load, MieError } from "@ricemath/mie";
const mie = await load();
try {
  mie.f64.qExt(20000, 1.33);
} catch (error) {
  if (!(error instanceof MieError)) throw error;
  console.log(error.code, error.status, error.kindName, error.field);
}
```

```text
257 1 invalid_input x
```

In a browser, serve `mie.js` and `mie.wasm` from the same folder.
Use a module script. This example gives the module bytes to `load`.
Set your bundler or import map so that `@ricemath/mie` resolves to `mie.js`.
Serve `/assets/mie.wasm` with the page.

```js
import { load } from "@ricemath/mie";
const bytes = await (await fetch("/assets/mie.wasm")).arrayBuffer();
const mie = await load(bytes);
console.log(mie.f64.qExt(5, 1.33).toFixed(6));
```

```text
3.591033
```

## Functions

Words used below:

- **Scattering:** light changes direction when it meets a particle.
- **Absorption:** a particle takes energy from light, for example as heat.
- **Extinction:** light leaves the original beam through scattering and absorption.
- **Sphere:** a round object with the same radius in every direction.
- **Radius:** the distance from the centre of a sphere to its surface.
- **Wavelength:** the distance between wave peaks, measured in vacuum unless stated otherwise.
- **Medium:** the material around the particle.
- **Refractive index:** a number that describes how a material changes the speed of light.
- **Relative index:** the particle index divided by the medium index.
- **Complex number:** a number with real and imaginary parts that can describe wave strength and timing.
- **Imaginary part:** the second part of a complex number, which describes absorption in a refractive index.
- **Conjugate:** a complex number with the same real part and the opposite imaginary part.
- **Modulus:** the nonnegative size of a real or complex number.
- **Size parameter:** a number that compares the particle radius with the wavelength in the medium.
- **Dimensionless:** a value with no physical unit.
- **Finite:** a value that is neither infinite nor NaN, the computer value for an undefined number.
- **Cross section:** an effective area that measures how strongly a particle affects light.
- **Efficiency:** a cross section divided by the area of the particle's circular outline.
- **Backscattering:** light returns toward its source.
- **Intensity:** the amount of light power per area.
- **Amplitude:** a complex number that describes the strength and timing of a wave.
- **Polarization:** the direction and pattern of the light wave's electric vibration.
- **Scattering plane:** the plane through the incoming and outgoing directions.
- **Mueller matrix:** a table that describes how scattering changes intensity and polarization.
- **Phase function:** a measure of how likely scattered light is to travel in each direction.
- **Steradian (sr):** a unit of solid angle, which measures how much of the view a direction covers.
- **Radian:** an angle unit, with two pi radians in a full turn.
- **Azimuth:** the angle around the incoming direction.
- **Cosine:** a number that describes an angle, with 1 forward, 0 sideways, and -1 backward here.
- **Asymmetry parameter:** the mean cosine of the scattering angle, which measures the forward bias.
- **Coefficient:** a number that gives the contribution of one part of a calculation.
- **Mie series:** a sum of wave contributions that solves scattering by a uniform sphere.
- **Recurrence:** a calculation that uses earlier values to obtain the next value.
- **Rayleigh approximation:** a simpler model for a sphere much smaller than the wavelength.
- **Dipole:** the simplest pattern of electric or magnetic wave response.
- **Anomalous diffraction approximation:** a simpler model for a large sphere with an index close to the medium index.
- **Henyey-Greenstein model:** a simple phase function set by one forward-bias value.
- **Uniform sample:** a random number drawn with equal likelihood over a stated interval.
- **Quadrature:** an estimate of an integral from values at chosen points and their weights.
- **Slice:** a view of a sequence of values in memory.
- **Work slice:** memory that the caller supplies for temporary values.
- **Floating point:** a computer number format with limited precision and range, here `f32` or `f64`.


Use `mie.f64` for double precision or `mie.f32` for single precision.
Both objects have all the calculation functions below.
A complex input is a number or `{ re, im }`. A number has imaginary part zero.

| Function | Purpose |
|---|---|
| [terms](#terms) | Tells you how many wave contributions the calculation needs. |
| [workLen](#worklen) | Tells you how much temporary memory a full scattering calculation needs. |
| [coefficients](#coefficients) | Gives the separate wave contributions outside the particle. |
| [internalCoefficients](#internalcoefficients) | Gives the separate wave contributions inside the particle. |
| [qExt](#qext) | Tells you how much light the particle removes from the original beam. |
| [qSca](#qsca) | Tells you how much light the particle sends into other directions. |
| [qAbs](#qabs) | Tells you how much light energy the particle takes in. |
| [qBack](#qback) | Tells you how strongly the particle returns light toward its source. |
| [qPr](#qpr) | Tells you how strongly light pushes the particle along the incoming beam. |
| [asymmetry](#asymmetry) | Tells you whether scattered light mostly goes forward or backward. |
| [lidarRatio](#lidarratio) | Tells you how beam loss compares with the light returned to its source. |
| [singleScatteringAlbedo](#singlescatteringalbedo) | Tells you what share of the removed light is redirected rather than taken in. |
| [meanQExt](#meanqext) | Tells you the mean efficiency for light removed from the beam by particles of different sizes. |
| [meanQSca](#meanqsca) | Tells you the mean efficiency for light redirected by particles of different sizes. |
| [meanQAbs](#meanqabs) | Tells you the mean efficiency for light taken in by particles of different sizes. |
| [amplitudeS1](#amplitudes1) | Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. |
| [amplitudeS2](#amplitudes2) | Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. |
| [forwardAmplitude](#forwardamplitude) | Tells you the wave strength and timing straight ahead. |
| [backAmplitude](#backamplitude) | Tells you the wave strength and timing straight back toward the source. |
| [qExtOpticalTheorem](#qextopticaltheorem) | Tells you the beam loss from the wave that travels straight ahead. |
| [muellerS11](#muellers11) | Tells you the scattered intensity factor for light with no preferred polarization. |
| [muellerS12](#muellers12) | Tells you how two perpendicular linear polarizations differ in intensity. |
| [muellerS33](#muellers33) | Tells you how scattering keeps part of the relation between two polarization directions. |
| [muellerS34](#muellers34) | Tells you how scattering transfers between tilted linear and circular polarization. |
| [phaseFunction](#phasefunction) | Tells you which directions scattered light is likely to take. |
| [linearPolarization](#linearpolarization) | Tells you how strongly scattered light prefers one linear polarization direction. |
| [henyeyGreensteinPhase](#henyeygreensteinphase) | Gives a simple estimate of the chance of scattering in a direction. |
| [henyeyGreensteinSample](#henyeygreensteinsample) | Chooses a scattering direction from a random number and a forward bias. |
| [rayleighPhase](#rayleighphase) | Gives the relative chance of each direction for scattering by a very small sphere. |
| [rayleighPhaseSample](#rayleighphasesample) | Chooses a scattering direction for a very small sphere from a random number. |
| [rayleighQSca](#rayleighqsca) | Estimates how much light a very small sphere redirects. |
| [rayleighQAbs](#rayleighqabs) | Estimates how much light energy a very small sphere takes in. |
| [rayleighQExt](#rayleighqext) | Estimates how much light a very small sphere removes from a beam. |
| [rayleighQBack](#rayleighqback) | Estimates how much light a very small sphere returns toward its source. |
| [rayleighQExtSecondOrder](#rayleighqextsecondorder) | Estimates beam loss with a correction to the simplest small-sphere model. |
| [anomalousDiffractionQExt](#anomalousdiffractionqext) | Estimates how much light a large sphere removes from the beam. |
| [anomalousDiffractionQAbs](#anomalousdiffractionqabs) | Estimates how much light a large sphere takes in. |
| [sizeParameter](#sizeparameter) | Compares the particle size with the light wavelength in its surroundings. |
| [relativeIndex](#relativeindex) | Compares the optical material of the particle with its surroundings. |
| [crossSection](#crosssection) | Turns an efficiency into an effective area. |
| [radiusFromSizeParameter](#radiusfromsizeparameter) | Tells you the particle radius for a chosen optical size. |
| [wavelengthFromSizeParameter](#wavelengthfromsizeparameter) | Tells you which vacuum wavelength gives a chosen optical size. |
| [efficiencyFromCrossSection](#efficiencyfromcrosssection) | Turns an effective area into an efficiency. |
| [massExtinctionCoefficient](#massextinctioncoefficient) | Tells you the beam loss per unit mass of particles. |
| [load](#load) | Load a WebAssembly instance. |
| [call](#call) | Call by the module function name. |
| [MieError](#mieerror) | Read or construct an error. |

The omitted numeric helper methods belong to Rust types. Use JavaScript arithmetic and `{ re, im }` objects instead.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

### terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Call:** `mie.f64.terms(x: number): number`. Use `mie.f32.terms` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |

**Result:** `number`. A `number` element count.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. The size parameter breaks its limit above. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.terms(5);
console.log(result.toPrecision(10));
```

```text
21.00000000
```

**Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### workLen

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Call:** `mie.f64.workLen(x: number): number`. Use `mie.f32.workLen` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |

**Result:** `number`. A `number` count of complex elements, twice `terms(x)`.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. The size parameter breaks its limit above. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.workLen(5);
console.log(result.toPrecision(10));
```

```text
42.00000000
```

**Method:** Doubles the term count.

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Call:** `mie.f64.coefficients(x: number, m: ComplexInput): Coefficients`. Use `mie.f32.coefficients` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `Coefficients`. `terms`: number of orders; `a`, `b`: arrays of dimensionless complex values, each with `re` and `im` number fields. Index 0 is order 1.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.coefficients(5, { re: 1.33, im: 0.01 });
console.log(result.terms, JSON.stringify(result.a[0]));
```

```text
21 {"re":0.956473204615332,"im":-0.07409479100429818}
```

**Method:** Uses downward and upward recurrences for the Mie coefficients.

### internalCoefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Call:** `mie.f64.internalCoefficients(x: number, m: ComplexInput): InternalCoefficients`. Use `mie.f32.internalCoefficients` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `InternalCoefficients`. `terms`: number of orders; `c`, `d`: arrays of dimensionless complex values inside the particle, each with `re` and `im` number fields. Index 0 is order 1.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A large imaginary part of the internal size can cause overflow. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.internalCoefficients(5, { re: 1.33, im: 0.01 });
console.log(result.terms, JSON.stringify(result.c[0]));
```

```text
21 {"re":-0.18237881134759953,"im":1.1414933892403747}
```

**Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

### qExt

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Call:** `mie.f64.qExt(x: number, m: ComplexInput): number`. Use `mie.f32.qExt` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless extinction efficiency.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.qExt(5, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
3.484147367
```

**Method:** Sums the real parts of the Mie coefficients.

### qSca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Call:** `mie.f64.qSca(x: number, m: ComplexInput): number`. Use `mie.f32.qSca` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless scattering efficiency.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.qSca(5, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
3.288906472
```

**Method:** Sums squared moduli of the Mie coefficients.

### qAbs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Call:** `mie.f64.qAbs(x: number, m: ComplexInput): number`. Use `mie.f32.qAbs` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.qAbs(5, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.1952408949
```

**Method:** Subtracts the scattering sum from the extinction sum.

### qBack

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Call:** `mie.f64.qBack(x: number, m: ComplexInput): number`. Use `mie.f32.qBack` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.qBack(5, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.2433626734
```

**Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### qPr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Call:** `mie.f64.qPr(x: number, m: ComplexInput): number`. Use `mie.f32.qPr` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless radiation pressure efficiency.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.qPr(5, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.6789674093
```

**Method:** Combines extinction with the direction-weighted scattering sum.

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Call:** `mie.f64.asymmetry(x: number, m: ComplexInput): number`. Use `mie.f32.asymmetry` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless mean cosine of the scattering angle.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero scattering makes the mean undefined. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.asymmetry(5, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.8529217786
```

**Method:** Divides the direction-weighted scattering sum by the scattering sum.

### lidarRatio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Call:** `mie.f64.lidarRatio(x: number, m: ComplexInput): number`. Use `mie.f32.lidarRatio` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Extinction cross section divided by the backward cross section per steradian, in sr.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero backward return makes the ratio undefined. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.lidarRatio(5, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
179.9088023
```

**Method:** Divides extinction by backscattering and multiplies by four pi.

### singleScatteringAlbedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Call:** `mie.f64.singleScatteringAlbedo(x: number, m: ComplexInput): number`. Use `mie.f32.singleScatteringAlbedo` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero extinction or an index equal to the medium makes the ratio undefined. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.singleScatteringAlbedo(5, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.9439630778
```

**Method:** Divides the scattering sum by the extinction sum.

### meanQExt

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:** `mie.f64.meanQExt(xs: number[], weights: number[], m: ComplexInput): number`. Use `mie.f32.meanQExt` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | `number[]` | 1 (no unit) | nonempty array of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `weights` | `number[]` | one common unit | array with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. All weights are zero. The function does not choose points or estimate integration error. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.meanQExt([1, 3, 5], [1, 2, 1], { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
2.710689742
```

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### meanQSca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:** `mie.f64.meanQSca(xs: number[], weights: number[], m: ComplexInput): number`. Use `mie.f32.meanQSca` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | `number[]` | 1 (no unit) | nonempty array of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `weights` | `number[]` | one common unit | array with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. All weights are zero. The function does not choose points or estimate integration error. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.meanQSca([1, 3, 5], [1, 2, 1], { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
2.551394803
```

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### meanQAbs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:** `mie.f64.meanQAbs(xs: number[], weights: number[], m: ComplexInput): number`. Use `mie.f32.meanQAbs` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | `number[]` | 1 (no unit) | nonempty array of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `weights` | `number[]` | one common unit | array with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. All weights are zero. The function does not choose points or estimate integration error. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.meanQAbs([1, 3, 5], [1, 2, 1], { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.1592949388
```

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### amplitudeS1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Call:** `mie.f64.amplitudeS1(x: number, m: ComplexInput, mu: number): Complex`. Use `mie.f32.amplitudeS1` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `Complex`. A dimensionless complex amplitude. Fields `re` and `im` are numbers in the result unit.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.amplitudeS1(5, { re: 1.33, im: 0.01 }, 0.5);
console.log(JSON.stringify(result));
```

```text
{"re":-2.9860738202406183,"im":1.3798578407900381}
```

**Method:** Sums the angular Mie series with angular recurrences.

### amplitudeS2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Call:** `mie.f64.amplitudeS2(x: number, m: ComplexInput, mu: number): Complex`. Use `mie.f32.amplitudeS2` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `Complex`. A dimensionless complex amplitude. Fields `re` and `im` are numbers in the result unit.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.amplitudeS2(5, { re: 1.33, im: 0.01 }, 0.5);
console.log(JSON.stringify(result));
```

```text
{"re":-2.456752095777294,"im":1.234530044090493}
```

**Method:** Sums the angular Mie series with angular recurrences.

### forwardAmplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Call:** `mie.f64.forwardAmplitude(x: number, m: ComplexInput): Complex`. Use `mie.f32.forwardAmplitude` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `Complex`. Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction. Fields `re` and `im` are numbers in the result unit.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.forwardAmplitude(5, { re: 1.33, im: 0.01 });
console.log(JSON.stringify(result));
```

```text
{"re":21.77592104528838,"im":-8.489024934354116}
```

**Method:** Sums coefficient pairs from highest order to lowest order.

### backAmplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Call:** `mie.f64.backAmplitude(x: number, m: ComplexInput): Complex`. Use `mie.f32.backAmplitude` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `Complex`. Dimensionless complex S1 amplitude; backward S2 has the opposite sign. Fields `re` and `im` are numbers in the result unit.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.backAmplitude(5, { re: 1.33, im: 0.01 });
console.log(JSON.stringify(result));
```

```text
{"re":0.8577723958113542,"im":-0.8861395068737247}
```

**Method:** Sums alternating coefficient differences from highest order to lowest order.

### qExtOpticalTheorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Call:** `mie.f64.qExtOpticalTheorem(x: number, m: ComplexInput): number`. Use `mie.f32.qExtOpticalTheorem` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless extinction efficiency.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.qExtOpticalTheorem(5, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
3.484147367
```

**Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

### muellerS11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Call:** `mie.f64.muellerS11(x: number, m: ComplexInput, mu: number): number`. Use `mie.f32.muellerS11` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `number`. Dimensionless S11 intensity element.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.muellerS11(5, { re: 1.33, im: 0.01 }, 0.5);
console.log(result.toPrecision(10));
```

```text
9.190169905
```

**Method:** Averages the two squared amplitude moduli.

### muellerS12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Call:** `mie.f64.muellerS12(x: number, m: ComplexInput, mu: number): number`. Use `mie.f32.muellerS12` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `number`. Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.muellerS12(5, { re: 1.33, im: 0.01 }, 0.5);
console.log(result.toPrecision(10));
```

```text
-1.630474615
```

**Method:** Takes half the difference of the squared amplitude moduli.

### muellerS33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Call:** `mie.f64.muellerS33(x: number, m: ComplexInput, mu: number): number`. Use `mie.f32.muellerS33` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `number`. Dimensionless S33 element.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.muellerS33(5, { re: 1.33, im: 0.01 }, 0.5);
console.log(result.toPrecision(10));
```

```text
9.039519077
```

**Method:** Takes the real part of S2 times the conjugate of S1.

### muellerS34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Call:** `mie.f64.muellerS34(x: number, m: ComplexInput, mu: number): number`. Use `mie.f32.muellerS34` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `number`. Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.muellerS34(5, { re: 1.33, im: 0.01 }, 0.5);
console.log(result.toPrecision(10));
```

```text
-0.2964292027
```

**Method:** Takes the imaginary part of S2 times the conjugate of S1.

### phaseFunction

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Call:** `mie.f64.phaseFunction(x: number, m: ComplexInput, mu: number): number`. Use `mie.f32.phaseFunction` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `number`. Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero scattering makes the function undefined. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.phaseFunction(5, { re: 1.33, im: 0.01 }, 0.5);
console.log(result.toPrecision(10));
```

```text
0.03557804956
```

**Method:** Divides angular intensity by the total scattering normalization.

### linearPolarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Call:** `mie.f64.linearPolarization(x: number, m: ComplexInput, mu: number): number`. Use `mie.f32.linearPolarization` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `number`. Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. Zero intensity makes polarization undefined. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.linearPolarization(5, { re: 1.33, im: 0.01 }, 0.5);
console.log(result.toPrecision(10));
```

```text
0.1774150676
```

**Method:** Divides the difference of the S1 and S2 intensities by their sum.

### henyeyGreensteinPhase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Call:** `mie.f64.henyeyGreensteinPhase(g: number, mu: number): number`. Use `mie.f32.henyeyGreensteinPhase` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `number` | 1 (no unit) | dimensionless forward bias | finite and strictly between -1 and 1. |
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `number`. Phase function in sr^-1, with integral 1 over all directions.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.henyeyGreensteinPhase(0.7, 0.5);
console.log(result.toPrecision(10));
```

```text
0.05779891356
```

**Method:** Evaluates the Henyey-Greenstein expression.

### henyeyGreensteinSample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Call:** `mie.f64.henyeyGreensteinSample(g: number, u: number): number`. Use `mie.f32.henyeyGreensteinSample` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | `number` | 1 (no unit) | dimensionless forward bias | finite and strictly between -1 and 1. |
| `u` | `number` | 1 (no unit) | dimensionless uniform sample | finite, from 0 to 1, inclusive. |

**Result:** `number`. Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.henyeyGreensteinSample(0.7, 0.25);
console.log(result.toPrecision(10));
```

```text
0.6245562130
```

**Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### rayleighPhase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Call:** `mie.f64.rayleighPhase(mu: number): number`. Use `mie.f32.rayleighPhase` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | `number` | 1 (no unit) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

**Result:** `number`. Phase function in sr^-1, with integral 1 over all directions.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.rayleighPhase(0.5);
console.log(result.toPrecision(10));
```

```text
0.07460387957
```

**Method:** Evaluates the Rayleigh angular expression.

### rayleighPhaseSample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Call:** `mie.f64.rayleighPhaseSample(u: number): number`. Use `mie.f32.rayleighPhaseSample` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | `number` | 1 (no unit) | dimensionless uniform sample | finite, from 0 to 1, inclusive. |

**Result:** `number`. Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.rayleighPhaseSample(0.25);
console.log(result.toPrecision(10));
```

```text
-0.5960716380
```

**Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

### rayleighQSca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Call:** `mie.f64.rayleighQSca(x: number, m: ComplexInput): number`. Use `mie.f32.rayleighQSca` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless scattering efficiency. Small-size validity is not checked. No temporary array is needed.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.rayleighQSca(0.05, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
6.943321468e-7
```

**Method:** Uses the Rayleigh dipole expression.

### rayleighQAbs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Call:** `mie.f64.rayleighQAbs(x: number, m: ComplexInput): number`. Use `mie.f32.rayleighQAbs` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless absorption efficiency. Small-size validity is not checked. No temporary array is needed.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.rayleighQAbs(0.05, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.001123582770
```

**Method:** Uses the imaginary part of the Rayleigh dipole response.

### rayleighQExt

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Call:** `mie.f64.rayleighQExt(x: number, m: ComplexInput): number`. Use `mie.f32.rayleighQExt` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless extinction efficiency. Small-size validity is not checked. No temporary array is needed.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.rayleighQExt(0.05, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.001124277102
```

**Method:** Adds the Rayleigh scattering and absorption expressions.

### rayleighQBack

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Call:** `mie.f64.rayleighQBack(x: number, m: ComplexInput): number`. Use `mie.f32.rayleighQBack` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless backscattering efficiency with the same convention as qBack. Small-size validity is not checked. No temporary array is needed.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.rayleighQBack(0.05, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.000001041498220
```

**Method:** Uses the backward Rayleigh dipole expression.

### rayleighQExtSecondOrder

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Call:** `mie.f64.rayleighQExtSecondOrder(x: number, m: ComplexInput): number`. Use `mie.f32.rayleighQExtSecondOrder` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless corrected extinction efficiency. Small-size validity is not checked. No temporary array is needed.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A zero denominator in the small-sphere response also gives no value. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.rayleighQExtSecondOrder(0.05, { re: 1.33, im: 0.01 });
console.log(result.toPrecision(10));
```

```text
0.001125333874
```

**Method:** Applies the second-order Rayleigh extinction expression.

### anomalousDiffractionQExt

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Call:** `mie.f64.anomalousDiffractionQExt(x: number, m: ComplexInput): number`. Use `mie.f32.anomalousDiffractionQExt` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.anomalousDiffractionQExt(100, { re: 1.01, im: 0.001 });
console.log(result.toPrecision(10));
```

```text
1.613526459
```

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

### anomalousDiffractionQAbs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Call:** `mie.f64.anomalousDiffractionQAbs(x: number, m: ComplexInput): number`. Use `mie.f32.anomalousDiffractionQAbs` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | `ComplexInput` | 1 (no unit) | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

**Result:** `number`. Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.anomalousDiffractionQAbs(100, { re: 1.01, im: 0.001 });
console.log(result.toPrecision(10));
```

```text
0.2306008056
```

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

### sizeParameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Call:** `mie.f64.sizeParameter(radius: number, wavelength: number, nMedium: number): number`. Use `mie.f32.sizeParameter` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `number` | length | particle radius in your chosen length unit | finite and greater than 0. |
| `wavelength` | `number` | length | vacuum wavelength in the same length unit as radius | finite and greater than 0. |
| `nMedium` | `number` | 1 (no unit) | dimensionless real index of the surrounding medium | finite and greater than 0. |

**Result:** `number`. Dimensionless size parameter; the result is not restricted to the Mie input range.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.sizeParameter(0.5, 0.55, 1);
console.log(result.toPrecision(10));
```

```text
5.711986643
```

**Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### relativeIndex

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Call:** `mie.f64.relativeIndex(m: ComplexInput, nMedium: number): Complex`. Use `mie.f32.relativeIndex` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `ComplexInput` | 1 (no unit) | dimensionless particle complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `nMedium` | `number` | 1 (no unit) | dimensionless real index of the surrounding medium | finite and greater than 0. |

**Result:** `Complex`. Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call. Fields `re` and `im` are numbers in the result unit.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.relativeIndex({ re: 1.33, im: 0.01 }, 1);
console.log(JSON.stringify(result));
```

```text
{"re":1.33,"im":0.01}
```

**Method:** Divides each particle-index part by the real medium index.

### crossSection

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Call:** `mie.f64.crossSection(q: number, radius: number): number`. Use `mie.f32.crossSection` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `number` | 1 (no unit) | dimensionless efficiency | finite and at least 0. |
| `radius` | `number` | length | particle radius in your chosen length unit | finite and greater than 0. |

**Result:** `number`. Effective area in your length unit squared.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.crossSection(2, 0.5);
console.log(result.toPrecision(10));
```

```text
1.570796327
```

**Method:** Multiplies efficiency by the circular outline area.

### radiusFromSizeParameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Call:** `mie.f64.radiusFromSizeParameter(x: number, wavelength: number, nMedium: number): number`. Use `mie.f32.radiusFromSizeParameter` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `wavelength` | `number` | length | vacuum wavelength in the same length unit as radius | finite and greater than 0. |
| `nMedium` | `number` | 1 (no unit) | dimensionless real index of the surrounding medium | finite and greater than 0. |

**Result:** `number`. Radius in the wavelength length unit; no Mie size-range check is applied.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.radiusFromSizeParameter(5, 0.55, 1);
console.log(result.toPrecision(10));
```

```text
0.4376760935
```

**Method:** Inverts the size-parameter definition for radius.

### wavelengthFromSizeParameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Call:** `mie.f64.wavelengthFromSizeParameter(x: number, radius: number, nMedium: number): number`. Use `mie.f32.wavelengthFromSizeParameter` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | 1 (no unit) | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `radius` | `number` | length | particle radius in your chosen length unit | finite and greater than 0. |
| `nMedium` | `number` | 1 (no unit) | dimensionless real index of the surrounding medium | finite and greater than 0. |

**Result:** `number`. Vacuum wavelength in the radius length unit; no Mie size-range check is applied.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.wavelengthFromSizeParameter(5, 0.5, 1);
console.log(result.toPrecision(10));
```

```text
0.6283185307
```

**Method:** Inverts the size-parameter definition for wavelength.

### efficiencyFromCrossSection

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Call:** `mie.f64.efficiencyFromCrossSection(c: number, radius: number): number`. Use `mie.f32.efficiencyFromCrossSection` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `number` | length² | cross section in the radius length unit squared | finite and at least 0. |
| `radius` | `number` | length | particle radius in your chosen length unit | finite and greater than 0. |

**Result:** `number`. Dimensionless efficiency.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.efficiencyFromCrossSection(1.5, 0.5);
console.log(result.toPrecision(10));
```

```text
1.909859317
```

**Method:** Divides cross section by the circular outline area.

### massExtinctionCoefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Call:** `mie.f64.massExtinctionCoefficient(qExt: number, radius: number, density: number): number`. Use `mie.f32.massExtinctionCoefficient` with the same types for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `qExt` | `number` | 1 (no unit) | dimensionless extinction efficiency | finite and at least 0. |
| `radius` | `number` | length | particle radius in your chosen length unit | finite and greater than 0. |
| `density` | `number` | mass/length³ | particle material mass per volume in units consistent with radius | finite and greater than 0. |

**Result:** `number`. Area per mass; metres and kg/m^3 give m^2/kg.

**Errors:** `MieError` with status `INVALID_INPUT`: correct each input that breaks the limits in the table. `MieError` with status `NO_VALUE`: the calculation has no finite result; check the physical inputs and the model limits. A module trap throws `WebAssembly.RuntimeError`; report it. See [Errors](#errors).

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
const result = mie.f64.massExtinctionCoefficient(2, 0.5, 1000);
console.log(result.toPrecision(10));
```

```text
0.003000000000
```

**Method:** Divides three times extinction efficiency by four times density and radius.

### load

**In plain words:** Loads the calculation module. Use it once before you call a calculation.

**Call:** `await load(source?: BufferSource | WebAssembly.Module): Promise<Mie>`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source` | `BufferSource` or `WebAssembly.Module`, optional | bytes | Valid module bytes or a compiled module. Omit it to load the packaged `mie.wasm`. | No additional limit. |

**Result:** A promise for `Mie`. Fields: `version` is a version string; `exports` contains raw WebAssembly exports; `functionNames` is a readonly array of module-name strings; `f64` and `f32` contain the calculation functions.

**Errors:** File or network errors reject the promise. Invalid bytes give a WebAssembly compile or link error. Correct the module path or supply valid bytes.

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
console.log(mie.version);
```

```text
0.1.2
```

**Method:** Instantiates the WebAssembly module without host imports.

### call

**In plain words:** Calls a calculation by its module name. Use it when the name is stored as text.

**Call:** `mie.f64.call(name: string, args: number[]): Float64Array`. `mie.f32.call` uses single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | none | A name from `mie.functionNames`, such as `q_ext`. | No additional limit. |
| `args` | `number[]` | as in the named function | Inputs in order. Split a complex input into real and imaginary parts. For a mean: real index, imaginary index, count, sizes, weights. | No additional limit. |

**Result:** A copied `Float64Array`. Scalar results have one slot. Complex results have real then imaginary parts. Coefficients have count, all first-array real/imaginary pairs, then all second-array pairs. Results use the units of the named function.

**Errors:** `MieError` code 100 means an unknown name or wrong argument count. Correct the name or count. Calculation errors are those of the named function. A module panic throws `WebAssembly.RuntimeError`.

**Example:**

```js
import { load } from "@ricemath/mie";
const mie = await load();
console.log(mie.f64.call("q_ext", [5, 1.33, 0])[0].toFixed(6));
```

```text
3.591033
```

**Method:** Dispatches by name to the selected precision.

### MieError

**In plain words:** Holds an error code and its explanation. Use it to identify an input that needs correction.

**Call:** `new MieError(code: number, kindName: string, field?: string, reason?: string)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `number` | none | Module status code. | No additional limit. |
| `kindName` | `string` | none | Error kind text. | No additional limit. |
| `field`, `reason` | `string`, optional | none | Input name and explanation | default empty. |

**Result:** An `Error` object. Its fields are described in [Errors](#errors).

**Errors:** Construction does not validate a module result or throw a calculation error.

**Example:**

```js
import { MieError } from "@ricemath/mie";
const error = new MieError(257, "invalid_input", "x", "outside range");
console.log(error.code, error.position, error.field);
```

```text
257 0 x
```

**Method:** Decodes the code into a kind and argument position.

## Errors

A failed call throws `MieError`. The error has these fields:

- `code`: the full code that the module returned.
- `status`: `code & 255`. The values are in `STATUS`: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5, `BAD_CALL` 100.
- `kindName`: the text of the kind.
- `position`: the zero-based argument position, or `null`.
- `field` and `reason`: detail texts. `field` is empty when absent.

An unknown name in `call` gives code 100. A Rust panic is a `WebAssembly.RuntimeError`.

The code is `kind + 256 * (position + 1)` when an input is named.
The position is the zero-based position in the corresponding C call.
A complex index occupies one C position. A code without an input position is the kind alone.
Catch `MieError`, then read `field` and `reason` to find the correction.
Use the `STATUS` constants instead of numeric kind values.

## Number types

The plain functions take and return JavaScript `number` values.
`f64` uses 64-bit arithmetic. `f32` rounds each input to 32 bits and widens each result to a JavaScript number.
The term count is calculated in double precision in both cases.

Each calculation also has a `nameF32` method. It rounds every real input, including
complex parts and array entries, with `Math.fround` and uses the single precision
calculation. Its numeric results are single precision values in JavaScript numbers.
Inputs outside the finite single precision range are errors.

`nameRatio` takes a `bigint` integer or `{ num, den }` with `bigint` parts for each
real input. You can mix them, including within complex parts and arrays. Input
integers and both ratio parts must fit a signed 64-bit integer. Zero denominators
are errors. Rounded forms return the plain function's result type. An integer
that a JavaScript number cannot hold exactly, such as `9007199254740993n`, is an
error in a rounded form. Ratios are rounded once to double precision.
The exact form, `massExtinctionCoefficientRatio`, returns a reduced `{ num, den }`
with a positive denominator and keeps all result bits with `bigint` arithmetic.
These suffix methods are available on both `mie.f64` and `mie.f32`; their suffix
selects the number form.

```js
import { load } from "@ricemath/mie";
const mie = await load();
console.log(mie.f64.massExtinctionCoefficient(2, 1, 1));
console.log(mie.f64.massExtinctionCoefficientF32(2, 1, 1));
const integer = mie.f64.massExtinctionCoefficientRatio(2n, 1n, 1n);
console.log(`${integer.num}/${integer.den}`);
const ratio = mie.f64.massExtinctionCoefficientRatio({ num: 2n, den: 3n }, 1n, 1n);
console.log(`${ratio.num}/${ratio.den}`);
```

```text
1.5
1.5
3/2
1/2
```

Unavailable forms:

| Methods | Reason |
| --- | --- |
| `rayleighQScaBatchF32`, `rayleighQScaBatchRatio` | The current wasm ABI has no batch input or per-lane result binding. Use scalar calls. |
| `rayleighQAbsBatchF32`, `rayleighQAbsBatchRatio` | The current wasm ABI has no batch input or per-lane result binding. Use scalar calls. |
| `rayleighQExtBatchF32`, `rayleighQExtBatchRatio` | The current wasm ABI has no batch input or per-lane result binding. Use scalar calls. |

The existing coefficient results and mean-efficiency array inputs retain both forms.
The wrapper converts those inputs before the existing ABI call.

The package has no fixed length unit. Use the same unit for radius and wavelength.
A cross section has that unit squared.
For a mass coefficient, use consistent units for radius and density.
The time convention is `exp(-i omega t)`. A positive imaginary index means absorption.
Temporary memory is managed by the wrapper. Each instance runs one call at a time.

## Accuracy

The core calculations were compared with reference values made at 50 decimal digits with mpmath.
They were also compared with SciPy and NumPy calculations and mathematical identities.
The [accuracy report](https://github.com/ricemath/ricemath-mie/blob/main/docs/validation-report.json) gives each function and precision.
The largest reported error is 3.597 units of the rounding scale, for single-precision extinction.
This scale is machine precision times a value scale that includes sensitivity to the inputs.
It is not a percentage error. Near a zero result, relative error can be large.
The bindings are checked against native results with equal bits in both precisions.
These checks measure numerical error. They do not measure the error of a small-sphere or large-sphere approximation.

The batch functions are available in the Rust library only.

## Numbers with an uncertainty

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Each plain call stays as it is. Plain calls do not change: they take numbers and return numbers.
The calls that follow add a second way to call 18 functions: a measured input.
These functions are `anomalousDiffractionQAbs`, `anomalousDiffractionQExt`, `crossSection`,
`efficiencyFromCrossSection`, `henyeyGreensteinPhase`, `henyeyGreensteinSample`,
`massExtinctionCoefficient`, `radiusFromSizeParameter`, `rayleighPhase`, `rayleighPhaseSample`,
`rayleighQAbs`, `rayleighQBack`, `rayleighQExt`, `rayleighQExtSecondOrder`, `rayleighQSca`,
`relativeIndex`, `sizeParameter` and `wavelengthFromSizeParameter`.

A measured input is a record `{ value, stdDev }`. `stdDev` is one standard deviation, in the units of `value`.
Use records and plain numbers in the same call, in the same argument order as the plain call.
A plain number is exact. For a complex index, write `{ re, im }` and give each part as a number or a record.
The call returns `value`, `stdDev` and `gradient`, with `warnings` and `unavailable`.
`gradient` has one slope for each input, also for an exact input. A complex index gives two slopes: real part, then imaginary part.
`relativeIndex` returns this for each of `re` and `im`.
Use the `f64` functions. The `f32` functions reject records.

The plain call is first in the example. The measured call is below it.

```js
import { load } from "@ricemath/mie";
const mie = await load();
// Plain call: a number in, a number out.
const plain = mie.f64.sizeParameter(0.5, 0.55, 1.33);
console.log(plain.toFixed(6));
// Measured call: same function, same argument order.
const r = mie.f64.sizeParameter({ value: 0.5, stdDev: 0.001 }, 0.55, { value: 1.33, stdDev: 0.01 });
console.log(r.value.toFixed(6), r.stdDev.toFixed(6));
// Linked inputs: combine the gradient with your own correlation.
const u = [0.001, 0, 0.01];
const rho = [[1, 0, 0.5], [0, 1, 0], [0.5, 0, 1]];
let variance = 0;
for (let i = 0; i < 3; i++) {
  for (let j = 0; j < 3; j++) variance += r.gradient[i] * r.gradient[j] * u[i] * u[j] * rho[i][j];
}
console.log(Math.sqrt(variance).toFixed(6));
```

```text
7.596942
7.596942 0.059106
0.066041
```

The `stdDev` in the second line assumes that the inputs are independent.
Do not use it when the inputs are linked, for example when two values come from one instrument.
For linked inputs, use the sum of `g[i] * g[j] * u[i] * u[j] * r[i][j]` over all pairs of inputs,
where `g` is the gradient, `u` the standard deviations and `r` the correlation matrix, as in the last lines of the example.
The value of the result has the same bits as the plain call.

How to check a result:

1. A record with a negative, infinite or NaN `stdDev` throws a `MieError` with `field` set to `std_dev`.
2. An object from the RiceMath `Uncertain` type throws a `MieError`. Its correlation with other values would be lost.
   Pass records, and use the gradient for linked inputs.
3. When a value plus or minus 2 standard deviations leaves its range, the result is complete.
   `warnings` holds `near_limit: ` and the input name, and the same text goes to `console.warn`.
4. When a jump makes the result unavailable, the call throws a `MieError` with the kind `unavailable`.
   The `unavailable` property of a result lists an output that is `null`, with its reason. It is empty when all outputs are valid.

## Release notes

0.1.1 (2026-12-11): Available from npm. Calculates sphere scattering through WebAssembly in single and double precision.

See the [full release notes](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-mie/issues).

## Technical notes

Every number comes from the packaged `mie.wasm` file.
The JavaScript code moves values into and out of the module.
The module gives the same result bits on each platform.
See the [module ABI and build guide](https://github.com/ricemath/ricemath-mie/blob/main/docs/wasm.md).
The document test runs each JavaScript example. It replays browser fetch with local module bytes.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
