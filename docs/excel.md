# ricemath-mie, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.

**Words to know:**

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

## Install

Excel has two ways to use the library. Both register the same names, `MIE.<NAME>`. Load only one at a time. Nothing is in a package registry or in AppSource. Build from a checkout.

- **Office add-in (this page):** works in Excel for the web, Mac and Windows, where the host supports custom functions and shared runtimes. It uses a WebAssembly module and needs a web server on `localhost`. Choose it for Excel on the web or on a Mac, or when you cannot load native code.
- **XLL (native add-in):** works in 64-bit Excel for Windows only, with no web server. It is not signed. Choose it for Windows desktop work on large sheets. Install steps: [the XLL page](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel-xll.md).
- **Supported versions:** an Excel host with custom functions and shared runtimes (Office add-in); 64-bit Excel for Windows (XLL).
- **Import line:** none. After you load the add-in, type `=MIE.Q_EXT(2,{1.5,0.1})` in a cell.

**Install the Office add-in:**

1. Install Rust with the `wasm32-unknown-unknown` target, Node and the JavaScript tools. Build the wasm module (it writes `target/wasm/ricemath_mie_wasm.wasm`; the build steps are in the Technical notes below).
2. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
3. Serve `target/excel/dist` over HTTPS on `localhost:3000` with a certificate that Excel trusts.
4. In Excel use **Insert > Add-ins > Upload My Add-in** and select `target/excel/dist/excel/manifest.xml`.
5. Type a formula from the Quick start in a cell.

More detail is in the Technical notes below.

## Quick start

Type this formula in a cell. The `{1.5,0.1}` part is a row of two cells: real part and imaginary part of the index. In a locale with other array separators, use a two-cell worksheet range.

```excel
=MIE.Q_EXT(2,{1.5,0.1})
```

Cell shows:

```text
1.94147843371
```

This formula has an input that is not allowed (size parameter -1). The cell shows an error; hover over it to read the message:

```excel
=MIE.TERMS(-1)
```

Cell shows:

```text
#NUM!: x: must be finite and between 2^-20 and 1e4
```

## Functions

Quantities have no unit unless a unit is given. All calculations use double precision. There is no single-precision mode in Excel. Every numeric input must be finite. Click a name to go to its section.

Rules that hold for many inputs:

- `x`: size parameter in `[2^-20, 1e4]` for Mie series and counts.
  `x > 0` explicitly denotes a positive size parameter without that interval limit.
- `m`: one row with two cells `[re, im]`, both nonnegative, with modulus in `(0, 1000]`.
  It is the particle index relative to the medium. Positive imaginary part means absorption.
  `m_particle` has the same domain but is the particle's absolute index.
- `mu`: scattering cosine in `[-1, 1]`, not an angle in degrees or radians.
- `u`: uniform variate in `[0, 1]`; `g`: dimensionless mean scattering cosine strictly between -1 and 1.
- `radius` and vacuum `wavelength`: positive lengths in the same chosen unit.
  `n_medium`: positive real refractive index. Helpers do not impose the Mie interval on results.
- `q`, `q_ext`: nonnegative efficiencies; `c`: nonnegative area in squared length units.
  `density`: positive mass per cubic length unit.
- `xs`: nonempty range of size nodes in the Mie interval; `weights`: same number
  of nonnegative number weights, with at least one positive weight for a defined mean.
  Ranges are flattened in row order.

Complex outputs spill into one row `[re, im]`. Coefficients spill into rows in
increasing order starting at `n = 1`, with four columns `[a.re, a.im, b.re, b.im]`.
Internal coefficients use `[c.re, c.im, d.re, d.im]`. Leave space for spilled results.

| Excel name | Section | Arguments | Result |
|---|---|---|---|
| `MIE.TERMS` | [TERMS](#terms) | `x` | Integer term count |
| `MIE.WORK_LEN` | [WORK_LEN](#work_len) | `x` | Integer complex workspace count |
| `MIE.COEFFICIENTS` | [COEFFICIENTS](#coefficients) | `x, m` | Coefficient rows |
| `MIE.INTERNAL_COEFFICIENTS` | [INTERNAL_COEFFICIENTS](#internal_coefficients) | `x, m` | Internal coefficient rows |
| `MIE.Q_EXT` | [Q_EXT](#q_ext) | `x, m` | Extinction efficiency |
| `MIE.Q_SCA` | [Q_SCA](#q_sca) | `x, m` | Scattering efficiency |
| `MIE.Q_ABS` | [Q_ABS](#q_abs) | `x, m` | Absorption efficiency |
| `MIE.Q_BACK` | [Q_BACK](#q_back) | `x, m` | Backscattering efficiency |
| `MIE.Q_PR` | [Q_PR](#q_pr) | `x, m` | Radiation pressure efficiency |
| `MIE.ASYMMETRY` | [ASYMMETRY](#asymmetry) | `x, m` | Mean cosine |
| `MIE.LIDAR_RATIO` | [LIDAR_RATIO](#lidar_ratio) | `x, m` | Steradians |
| `MIE.SINGLE_SCATTERING_ALBEDO` | [SINGLE_SCATTERING_ALBEDO](#single_scattering_albedo) | `x, m` | Albedo in `[0, 1]` |
| `MIE.MEAN_Q_EXT` | [MEAN_Q_EXT](#mean_q_ext) | `xs, weights, m` | Area weighted efficiency |
| `MIE.MEAN_Q_SCA` | [MEAN_Q_SCA](#mean_q_sca) | `xs, weights, m` | Area weighted efficiency |
| `MIE.MEAN_Q_ABS` | [MEAN_Q_ABS](#mean_q_abs) | `xs, weights, m` | Area weighted efficiency |
| `MIE.AMPLITUDE_S1` | [AMPLITUDE_S1](#amplitude_s1) | `x, m, mu` | Complex perpendicular amplitude |
| `MIE.AMPLITUDE_S2` | [AMPLITUDE_S2](#amplitude_s2) | `x, m, mu` | Complex parallel amplitude |
| `MIE.FORWARD_AMPLITUDE` | [FORWARD_AMPLITUDE](#forward_amplitude) | `x, m` | Complex amplitude |
| `MIE.BACK_AMPLITUDE` | [BACK_AMPLITUDE](#back_amplitude) | `x, m` | Complex amplitude |
| `MIE.Q_EXT_OPTICAL_THEOREM` | [Q_EXT_OPTICAL_THEOREM](#q_ext_optical_theorem) | `x, m` | Efficiency |
| `MIE.MUELLER_S11` | [MUELLER_S11](#mueller_s11) | `x, m, mu` | Mueller intensity element |
| `MIE.MUELLER_S12` | [MUELLER_S12](#mueller_s12) | `x, m, mu` | Mueller intensity element |
| `MIE.MUELLER_S33` | [MUELLER_S33](#mueller_s33) | `x, m, mu` | Mueller intensity element |
| `MIE.MUELLER_S34` | [MUELLER_S34](#mueller_s34) | `x, m, mu` | Mueller intensity element |
| `MIE.PHASE_FUNCTION` | [PHASE_FUNCTION](#phase_function) | `x, m, mu` | Phase density per steradian |
| `MIE.LINEAR_POLARIZATION` | [LINEAR_POLARIZATION](#linear_polarization) | `x, m, mu` | Degree of linear polarization |
| `MIE.HENYEY_GREENSTEIN_PHASE` | [HENYEY_GREENSTEIN_PHASE](#henyey_greenstein_phase) | `g, mu` | Density per steradian |
| `MIE.HENYEY_GREENSTEIN_SAMPLE` | [HENYEY_GREENSTEIN_SAMPLE](#henyey_greenstein_sample) | `g, u` | Cosine |
| `MIE.RAYLEIGH_PHASE` | [RAYLEIGH_PHASE](#rayleigh_phase) | `mu` | Density per steradian |
| `MIE.RAYLEIGH_PHASE_SAMPLE` | [RAYLEIGH_PHASE_SAMPLE](#rayleigh_phase_sample) | `u` | Cosine |
| `MIE.RAYLEIGH_Q_SCA` | [RAYLEIGH_Q_SCA](#rayleigh_q_sca) | `x, m` | Scattering efficiency |
| `MIE.RAYLEIGH_Q_ABS` | [RAYLEIGH_Q_ABS](#rayleigh_q_abs) | `x, m` | Absorption efficiency |
| `MIE.RAYLEIGH_Q_EXT` | [RAYLEIGH_Q_EXT](#rayleigh_q_ext) | `x, m` | Extinction efficiency |
| `MIE.RAYLEIGH_Q_BACK` | [RAYLEIGH_Q_BACK](#rayleigh_q_back) | `x, m` | Backscattering efficiency |
| `MIE.RAYLEIGH_Q_EXT_SECOND_ORDER` | [RAYLEIGH_Q_EXT_SECOND_ORDER](#rayleigh_q_ext_second_order) | `x, m` | Second order extinction efficiency |
| `MIE.ANOMALOUS_DIFFRACTION_Q_EXT` | [ANOMALOUS_DIFFRACTION_Q_EXT](#anomalous_diffraction_q_ext) | `x, m` | Efficiency |
| `MIE.ANOMALOUS_DIFFRACTION_Q_ABS` | [ANOMALOUS_DIFFRACTION_Q_ABS](#anomalous_diffraction_q_abs) | `x, m` | Efficiency |
| `MIE.SIZE_PARAMETER` | [SIZE_PARAMETER](#size_parameter) | `radius, wavelength, n_medium` | Size parameter |
| `MIE.RELATIVE_INDEX` | [RELATIVE_INDEX](#relative_index) | `m, n_medium` | Complex relative index |
| `MIE.CROSS_SECTION` | [CROSS_SECTION](#cross_section) | `q, radius` | Squared length |
| `MIE.RADIUS_FROM_SIZE_PARAMETER` | [RADIUS_FROM_SIZE_PARAMETER](#radius_from_size_parameter) | `x, wavelength, n_medium` | Length |
| `MIE.WAVELENGTH_FROM_SIZE_PARAMETER` | [WAVELENGTH_FROM_SIZE_PARAMETER](#wavelength_from_size_parameter) | `x, radius, n_medium` | Length |
| `MIE.EFFICIENCY_FROM_CROSS_SECTION` | [EFFICIENCY_FROM_CROSS_SECTION](#efficiency_from_cross_section) | `c, radius` | Efficiency |
| `MIE.MASS_EXTINCTION_COEFFICIENT` | [MASS_EXTINCTION_COEFFICIENT](#mass_extinction_coefficient) | `q_ext, radius, density` | Squared length per mass |
| `MIE.ANOMALOUS_DIFFRACTION_Q_EXT_U` | [Uncertainty](#uncertainty) | `x, m, u_x, u_m` | Row: value, std_dev, note |
| `MIE.ANOMALOUS_DIFFRACTION_Q_ABS_U` | [Uncertainty](#uncertainty) | `x, m, u_x, u_m` | Row: value, std_dev, note |
| `MIE.HENYEY_GREENSTEIN_PHASE_U` | [Uncertainty](#uncertainty) | `g, mu, u_g, u_mu` | Row: value, std_dev, note |
| `MIE.HENYEY_GREENSTEIN_SAMPLE_U` | [Uncertainty](#uncertainty) | `g, u, u_g, u_u` | Row: value, std_dev, note |
| `MIE.RAYLEIGH_PHASE_U` | [Uncertainty](#uncertainty) | `mu, u_mu` | Row: value, std_dev, note |
| `MIE.RAYLEIGH_PHASE_SAMPLE_U` | [Uncertainty](#uncertainty) | `u, u_u` | Row: value, std_dev, note |
| `MIE.SIZE_PARAMETER_U` | [Uncertainty](#uncertainty) | `radius, wavelength, n_medium, u_radius, u_wavelength, u_n_medium` | Row: value, std_dev, note |
| `MIE.RELATIVE_INDEX_U` | [Uncertainty](#uncertainty) | `m, n_medium, u_m, u_n_medium` | Row: value, std_dev, note |
| `MIE.CROSS_SECTION_U` | [Uncertainty](#uncertainty) | `q, radius, u_q, u_radius` | Row: value, std_dev, note |
| `MIE.RADIUS_FROM_SIZE_PARAMETER_U` | [Uncertainty](#uncertainty) | `x, wavelength, n_medium, u_x, u_wavelength, u_n_medium` | Row: value, std_dev, note |
| `MIE.WAVELENGTH_FROM_SIZE_PARAMETER_U` | [Uncertainty](#uncertainty) | `x, radius, n_medium, u_x, u_radius, u_n_medium` | Row: value, std_dev, note |
| `MIE.EFFICIENCY_FROM_CROSS_SECTION_U` | [Uncertainty](#uncertainty) | `c, radius, u_c, u_radius` | Row: value, std_dev, note |
| `MIE.MASS_EXTINCTION_COEFFICIENT_U` | [Uncertainty](#uncertainty) | `q_ext, radius, density, u_q_ext, u_radius, u_density` | Row: value, std_dev, note |
| `MIE.RAYLEIGH_Q_SCA_U` | [Uncertainty](#uncertainty) | `x, m, u_x, u_m` | Row: value, std_dev, note |
| `MIE.RAYLEIGH_Q_ABS_U` | [Uncertainty](#uncertainty) | `x, m, u_x, u_m` | Row: value, std_dev, note |
| `MIE.RAYLEIGH_Q_EXT_U` | [Uncertainty](#uncertainty) | `x, m, u_x, u_m` | Row: value, std_dev, note |
| `MIE.RAYLEIGH_Q_BACK_U` | [Uncertainty](#uncertainty) | `x, m, u_x, u_m` | Row: value, std_dev, note |
| `MIE.RAYLEIGH_Q_EXT_SECOND_ORDER_U` | [Uncertainty](#uncertainty) | `x, m, u_x, u_m` | Row: value, std_dev, note |

### TERMS

- **In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

- **Call:** type `=MIE.TERMS(x)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |

- **Result:** One number. Unit: count. Integer term count.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: The size parameter breaks its limit above. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.TERMS(2)
```

Cell shows:

```text
15.0000000000
```

- **Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### WORK_LEN

- **In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

- **Call:** type `=MIE.WORK_LEN(x)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |

- **Result:** One number. Unit: count. Integer complex workspace count.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: The size parameter breaks its limit above. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.WORK_LEN(2)
```

Cell shows:

```text
30.0000000000
```

- **Method:** Doubles the term count.

### COEFFICIENTS

- **In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

- **Call:** type `=MIE.COEFFICIENTS(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** A block of cells that spills down from the formula cell: one row for each order n = 1, 2, ... with four columns `[a.re, a.im, b.re, b.im]`. Unit: dimensionless. Leave empty cells for the rows.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.COEFFICIENTS(2,{1.5,0.1})
```

Cell shows:

```text
0.447946435150 | -0.386651918603 | 0.562108295152 | -0.255046160371
0.117851224541 | -0.227189618691 | 0.0416651997596 | -0.0857501217966
0.00585619359561 | -0.0277334778828 | 0.00157150438459 | -0.00522836771596
... 15 rows
```

- **Method:** Uses downward and upward recurrences for the Mie coefficients.

### INTERNAL_COEFFICIENTS

- **In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

- **Call:** type `=MIE.INTERNAL_COEFFICIENTS(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** A block of cells that spills down from the formula cell: one row for each order n = 1, 2, ... with four columns `[c.re, c.im, d.re, d.im]`. Unit: dimensionless. Leave empty cells for the rows.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.INTERNAL_COEFFICIENTS(2,{1.5,0.1})
```

Cell shows:

```text
0.702043697067 | 0.958135606730 | 0.688816895529 | 0.644680898384
0.844329852382 | 0.131440956635 | 0.779155864518 | 0.215190876256
0.444073054999 | -0.0388052314450 | 0.440380622480 | -0.0400156224028
... 15 rows
```

- **Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

### Q_EXT

- **In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

- **Call:** type `=MIE.Q_EXT(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Extinction efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.Q_EXT(2,{1.5,0.1})
```

Cell shows:

```text
1.94147843371
```

- **Method:** Sums the real parts of the Mie coefficients.

### Q_SCA

- **In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

- **Call:** type `=MIE.Q_SCA(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Scattering efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.Q_SCA(2,{1.5,0.1})
```

Cell shows:

```text
1.28616797365
```

- **Method:** Sums squared moduli of the Mie coefficients.

### Q_ABS

- **In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

- **Call:** type `=MIE.Q_ABS(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Absorption efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.Q_ABS(2,{1.5,0.1})
```

Cell shows:

```text
0.655310460055
```

- **Method:** Subtracts the scattering sum from the extinction sum.

### Q_BACK

- **In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

- **Call:** type `=MIE.Q_BACK(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Backscattering efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.Q_BACK(2,{1.5,0.1})
```

Cell shows:

```text
0.127921396076
```

- **Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### Q_PR

- **In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

- **Call:** type `=MIE.Q_PR(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Radiation pressure efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.Q_PR(2,{1.5,0.1})
```

Cell shows:

```text
1.09635929130
```

- **Method:** Combines extinction with the direction-weighted scattering sum.

### ASYMMETRY

- **In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

- **Call:** type `=MIE.ASYMMETRY(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Mean cosine.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.ASYMMETRY(2,{1.5,0.1})
```

Cell shows:

```text
0.657083024707
```

- **Method:** Divides the direction-weighted scattering sum by the scattering sum.

### LIDAR_RATIO

- **In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

- **Call:** type `=MIE.LIDAR_RATIO(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: sr. Steradians.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.LIDAR_RATIO(2,{1.5,0.1})
```

Cell shows:

```text
190.721320171
```

- **Method:** Divides extinction by backscattering and multiplies by four pi.

### SINGLE_SCATTERING_ALBEDO

- **In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

- **Call:** type `=MIE.SINGLE_SCATTERING_ALBEDO(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Albedo in `[0, 1]`.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.SINGLE_SCATTERING_ALBEDO(2,{1.5,0.1})
```

Cell shows:

```text
0.662468328941
```

- **Method:** Divides the scattering sum by the extinction sum.

### MEAN_Q_EXT

- **In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** type `=MIE.MEAN_Q_EXT(xs, weights, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | range of numbers (read in row order) | dimensionless | nonempty dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `weights` | range of numbers (read in row order) | any one common unit | vector with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Area weighted efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.MEAN_Q_EXT({1,2,3},{1,2,1},{1.5,0.1})
```

Cell shows:

```text
2.40067678670
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### MEAN_Q_SCA

- **In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** type `=MIE.MEAN_Q_SCA(xs, weights, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | range of numbers (read in row order) | dimensionless | nonempty dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `weights` | range of numbers (read in row order) | any one common unit | vector with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Area weighted efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.MEAN_Q_SCA({1,2,3},{1,2,1},{1.5,0.1})
```

Cell shows:

```text
1.64660123211
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### MEAN_Q_ABS

- **In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** type `=MIE.MEAN_Q_ABS(xs, weights, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | range of numbers (read in row order) | dimensionless | nonempty dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `weights` | range of numbers (read in row order) | any one common unit | vector with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Area weighted efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.MEAN_Q_ABS({1,2,3},{1,2,1},{1.5,0.1})
```

Cell shows:

```text
0.754075554592
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### AMPLITUDE_S1

- **In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

- **Call:** type `=MIE.AMPLITUDE_S1(x, m, mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One row of two cells that spills right from the formula cell: real part, imaginary part. Unit: dimensionless. Complex perpendicular amplitude.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.AMPLITUDE_S1(2,{1.5,0.1},0.5)
```

Cell shows:

```text
1.18469539046 | -0.935820011868
```

- **Method:** Sums the angular Mie series with angular recurrences.

### AMPLITUDE_S2

- **In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

- **Call:** type `=MIE.AMPLITUDE_S2(x, m, mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One row of two cells that spills right from the formula cell: real part, imaginary part. Unit: dimensionless. Complex parallel amplitude.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.AMPLITUDE_S2(2,{1.5,0.1},0.5)
```

Cell shows:

```text
1.06499266142 | -0.405028371047
```

- **Method:** Sums the angular Mie series with angular recurrences.

### FORWARD_AMPLITUDE

- **In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

- **Call:** type `=MIE.FORWARD_AMPLITUDE(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One row of two cells that spills right from the formula cell: real part, imaginary part. Unit: dimensionless. Complex amplitude.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.FORWARD_AMPLITUDE(2,{1.5,0.1})
```

Cell shows:

```text
1.94147843371 | -1.86935357917
```

- **Method:** Sums coefficient pairs from highest order to lowest order.

### BACK_AMPLITUDE

- **In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

- **Call:** type `=MIE.BACK_AMPLITUDE(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One row of two cells that spills right from the formula cell: real part, imaginary part. Unit: dimensionless. Complex amplitude.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.BACK_AMPLITUDE(2,{1.5,0.1})
```

Cell shows:

```text
-0.347689356048 | 0.0838660107979
```

- **Method:** Sums alternating coefficient differences from highest order to lowest order.

### Q_EXT_OPTICAL_THEOREM

- **In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

- **Call:** type `=MIE.Q_EXT_OPTICAL_THEOREM(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.Q_EXT_OPTICAL_THEOREM(2,{1.5,0.1})
```

Cell shows:

```text
1.94147843371
```

- **Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

### MUELLER_S11

- **In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

- **Call:** type `=MIE.MUELLER_S11(x, m, mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One number. Unit: dimensionless. Mueller intensity element.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.MUELLER_S11(2,{1.5,0.1},0.5)
```

Cell shows:

```text
1.78875980651
```

- **Method:** Averages the two squared amplitude moduli.

### MUELLER_S12

- **In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

- **Call:** type `=MIE.MUELLER_S12(x, m, mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One number. Unit: dimensionless. Mueller intensity element.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.MUELLER_S12(2,{1.5,0.1},0.5)
```

Cell shows:

```text
-0.490502456283
```

- **Method:** Takes half the difference of the squared amplitude moduli.

### MUELLER_S33

- **In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

- **Call:** type `=MIE.MUELLER_S33(x, m, mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One number. Unit: dimensionless. Mueller intensity element.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.MUELLER_S33(2,{1.5,0.1},0.5)
```

Cell shows:

```text
1.64072555185
```

- **Method:** Takes the real part of S2 times the conjugate of S1.

### MUELLER_S34

- **In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

- **Call:** type `=MIE.MUELLER_S34(x, m, mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One number. Unit: dimensionless. Mueller intensity element.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.MUELLER_S34(2,{1.5,0.1},0.5)
```

Cell shows:

```text
0.516806200861
```

- **Method:** Takes the imaginary part of S2 times the conjugate of S1.

### PHASE_FUNCTION

- **In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

- **Call:** type `=MIE.PHASE_FUNCTION(x, m, mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One number. Unit: sr^-1. Phase density per steradian.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.PHASE_FUNCTION(2,{1.5,0.1},0.5)
```

Cell shows:

```text
0.110673710993
```

- **Method:** Divides angular intensity by the total scattering normalization.

### LINEAR_POLARIZATION

- **In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

- **Call:** type `=MIE.LINEAR_POLARIZATION(x, m, mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One number. Unit: dimensionless. Degree of linear polarization.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.LINEAR_POLARIZATION(2,{1.5,0.1},0.5)
```

Cell shows:

```text
0.274213706334
```

- **Method:** Divides the difference of the S1 and S2 intensities by their sum.

### HENYEY_GREENSTEIN_PHASE

- **In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

- **Call:** type `=MIE.HENYEY_GREENSTEIN_PHASE(g, mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number, or a cell that holds a number | dimensionless | dimensionless forward bias | finite and strictly between -1 and 1. |
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One number. Unit: sr^-1. Density per steradian.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.HENYEY_GREENSTEIN_PHASE(0.5,0.5)
```

Cell shows:

```text
0.0918881492370
```

- **Method:** Evaluates the Henyey-Greenstein expression.

### HENYEY_GREENSTEIN_SAMPLE

- **In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

- **Call:** type `=MIE.HENYEY_GREENSTEIN_SAMPLE(g, u)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number, or a cell that holds a number | dimensionless | dimensionless forward bias | finite and strictly between -1 and 1. |
| `u` | number, or a cell that holds a number | dimensionless | dimensionless uniform sample | finite, from 0 to 1, inclusive. |

- **Result:** One number. Unit: dimensionless. Cosine.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.HENYEY_GREENSTEIN_SAMPLE(0.5,0.3)
```

Cell shows:

```text
0.371093750000
```

- **Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### RAYLEIGH_PHASE

- **In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

- **Call:** type `=MIE.RAYLEIGH_PHASE(mu)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | number, or a cell that holds a number | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** One number. Unit: sr^-1. Density per steradian.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.RAYLEIGH_PHASE(0.5)
```

Cell shows:

```text
0.0746038795743
```

- **Method:** Evaluates the Rayleigh angular expression.

### RAYLEIGH_PHASE_SAMPLE

- **In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

- **Call:** type `=MIE.RAYLEIGH_PHASE_SAMPLE(u)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number, or a cell that holds a number | dimensionless | dimensionless uniform sample | finite, from 0 to 1, inclusive. |

- **Result:** One number. Unit: dimensionless. Cosine.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.RAYLEIGH_PHASE_SAMPLE(0.3)
```

Cell shows:

```text
-0.493315540179
```

- **Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

### RAYLEIGH_Q_SCA

- **In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

- **Call:** type `=MIE.RAYLEIGH_Q_SCA(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Scattering efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.RAYLEIGH_Q_SCA(0.01,{1.5,0.1})
```

Cell shows:

```text
2.40223752278e-9
```

- **Method:** Uses the Rayleigh dipole expression.

### RAYLEIGH_Q_ABS

- **In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

- **Call:** type `=MIE.RAYLEIGH_Q_ABS(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Absorption efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.RAYLEIGH_Q_ABS(0.01,{1.5,0.1})
```

Cell shows:

```text
0.00199251699174
```

- **Method:** Uses the imaginary part of the Rayleigh dipole response.

### RAYLEIGH_Q_EXT

- **In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

- **Call:** type `=MIE.RAYLEIGH_Q_EXT(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Extinction efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.RAYLEIGH_Q_EXT(0.01,{1.5,0.1})
```

Cell shows:

```text
0.00199251939398
```

- **Method:** Adds the Rayleigh scattering and absorption expressions.

### RAYLEIGH_Q_BACK

- **In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

- **Call:** type `=MIE.RAYLEIGH_Q_BACK(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Backscattering efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.RAYLEIGH_Q_BACK(0.01,{1.5,0.1})
```

Cell shows:

```text
3.60335628418e-9
```

- **Method:** Uses the backward Rayleigh dipole expression.

### RAYLEIGH_Q_EXT_SECOND_ORDER

- **In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

- **Call:** type `=MIE.RAYLEIGH_Q_EXT_SECOND_ORDER(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Second order extinction efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.RAYLEIGH_Q_EXT_SECOND_ORDER(0.01,{1.5,0.1})
```

Cell shows:

```text
0.00199263152839
```

- **Method:** Applies the second-order Rayleigh extinction expression.

### ANOMALOUS_DIFFRACTION_Q_EXT

- **In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

- **Call:** type `=MIE.ANOMALOUS_DIFFRACTION_Q_EXT(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.ANOMALOUS_DIFFRACTION_Q_EXT(2,{1.5,0.1})
```

Cell shows:

```text
1.63030632913
```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### ANOMALOUS_DIFFRACTION_Q_ABS

- **In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

- **Call:** type `=MIE.ANOMALOUS_DIFFRACTION_Q_ABS(x, m)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** One number. Unit: dimensionless. Efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.ANOMALOUS_DIFFRACTION_Q_ABS(2,{1.5,0.1})
```

Cell shows:

```text
0.402475423159
```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### SIZE_PARAMETER

- **In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

- **Call:** type `=MIE.SIZE_PARAMETER(radius, wavelength, n_medium)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | number, or a cell that holds a number | length | particle radius in your chosen length unit | finite and greater than 0. |
| `wavelength` | number, or a cell that holds a number | length (same unit as radius) | vacuum wavelength in the same length unit as radius | finite and greater than 0. |
| `n_medium` | number, or a cell that holds a number | dimensionless | dimensionless real index of the surrounding medium | finite and greater than 0. |

- **Result:** One number. Unit: dimensionless. Size parameter.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.SIZE_PARAMETER(0.5,0.55,1)
```

Cell shows:

```text
5.71198664289
```

- **Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### RELATIVE_INDEX

- **In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

- **Call:** type `=MIE.RELATIVE_INDEX(m_particle, n_medium)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m_particle` | range of one row with two cells: real part, imaginary part | dimensionless | dimensionless particle complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `n_medium` | number, or a cell that holds a number | dimensionless | dimensionless real index of the surrounding medium | finite and greater than 0. |

- **Result:** One row of two cells that spills right from the formula cell: real part, imaginary part. Unit: dimensionless. Complex relative index.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.RELATIVE_INDEX({1.5,0.1},1)
```

Cell shows:

```text
1.50000000000 | 0.100000000000
```

- **Method:** Divides each particle-index part by the real medium index.

### CROSS_SECTION

- **In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

- **Call:** type `=MIE.CROSS_SECTION(q, radius)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number, or a cell that holds a number | dimensionless | dimensionless efficiency | finite and at least 0. |
| `radius` | number, or a cell that holds a number | length | particle radius in your chosen length unit | finite and greater than 0. |

- **Result:** One number. Unit: length squared. Squared length.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.CROSS_SECTION(2,0.5)
```

Cell shows:

```text
1.57079632679
```

- **Method:** Multiplies efficiency by the circular outline area.

### RADIUS_FROM_SIZE_PARAMETER

- **In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

- **Call:** type `=MIE.RADIUS_FROM_SIZE_PARAMETER(x, wavelength, n_medium)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `wavelength` | number, or a cell that holds a number | length (same unit as radius) | vacuum wavelength in the same length unit as radius | finite and greater than 0. |
| `n_medium` | number, or a cell that holds a number | dimensionless | dimensionless real index of the surrounding medium | finite and greater than 0. |

- **Result:** One number. Unit: length. Length.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.RADIUS_FROM_SIZE_PARAMETER(2,0.55,1)
```

Cell shows:

```text
0.175070437401
```

- **Method:** Inverts the size-parameter definition for radius.

### WAVELENGTH_FROM_SIZE_PARAMETER

- **In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

- **Call:** type `=MIE.WAVELENGTH_FROM_SIZE_PARAMETER(x, radius, n_medium)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number, or a cell that holds a number | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `radius` | number, or a cell that holds a number | length | particle radius in your chosen length unit | finite and greater than 0. |
| `n_medium` | number, or a cell that holds a number | dimensionless | dimensionless real index of the surrounding medium | finite and greater than 0. |

- **Result:** One number. Unit: length. Length.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.WAVELENGTH_FROM_SIZE_PARAMETER(2,0.5,1)
```

Cell shows:

```text
1.57079632679
```

- **Method:** Inverts the size-parameter definition for wavelength.

### EFFICIENCY_FROM_CROSS_SECTION

- **In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

- **Call:** type `=MIE.EFFICIENCY_FROM_CROSS_SECTION(c, radius)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | number, or a cell that holds a number | length squared | cross section in the radius length unit squared | finite and at least 0. |
| `radius` | number, or a cell that holds a number | length | particle radius in your chosen length unit | finite and greater than 0. |

- **Result:** One number. Unit: dimensionless. Efficiency.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.EFFICIENCY_FROM_CROSS_SECTION(3,0.5)
```

Cell shows:

```text
3.81971863421
```

- **Method:** Divides cross section by the circular outline area.

### MASS_EXTINCTION_COEFFICIENT

- **In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

- **Call:** type `=MIE.MASS_EXTINCTION_COEFFICIENT(q_ext, radius, density)` in a cell.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q_ext` | number, or a cell that holds a number | dimensionless | dimensionless extinction efficiency | finite and at least 0. |
| `radius` | number, or a cell that holds a number | length | particle radius in your chosen length unit | finite and greater than 0. |
| `density` | number, or a cell that holds a number | mass per length cubed | particle material mass per volume in units consistent with radius | finite and greater than 0. |

- **Result:** One number. Unit: length squared per mass. Squared length per mass.
- **Errors:**

- `#NUM!` when an input breaks a limit or a result is not finite. Cause: An input breaks a limit above, or an intermediate value or result is not finite. Hover over the cell to read the field and the reason, then correct that input.
- `#VALUE!` when the call itself is malformed (for example a missing argument or text in place of a number).

- **Example:**

```excel
=MIE.MASS_EXTINCTION_COEFFICIENT(2,0.5,2.5)
```

Cell shows:

```text
1.20000000000
```

- **Method:** Divides three times extinction efficiency by four times density and radius.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

## Errors

| Failure | Excel cell | Hover message |
|---|---|---|
| `invalid_input` (including a malformed complex row) | `#NUM!` | Field and reason |
| `no_value` (undefined or nonfinite result) | `#NUM!` | Reason, with field if supplied |
| Any other error kind, including a wrong argument count | `#VALUE!` | Field and reason, or the kind name |

Hover over the cell error to read the detail. For example, an invalid `x` says `x: must be finite and between 2^-20 and 1e4`. No error gives `#N/A`. Ordinary JavaScript exceptions and wasm traps pass through unchanged.

## Uncertainty

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Existing formulas do not change. This section is for a reader who has measured values with a standard deviation.

A cell holds one number, so the plain name cannot also take a standard deviation. Each function that the library supports with an uncertainty has a second name with `_U` at the end, in the add-in and in the XLL. It takes the inputs in the order of the plain function, then one standard deviation for each input in the same order. A row `m` has a row of standard deviations `[u_re, u_im]`. An empty standard deviation cell counts as 0. The standard deviation has the unit of its input; for a temperature it would be a difference.

The result is a row of three cells: the value, the standard deviation and a note. The value has the same bits as the plain function. The note is empty, or it holds the `near_limit` warning as text, for example `near_limit: radius`. The warning means that the input plus or minus two standard deviations leaves its range. When an output is unavailable, its first two cells are `#N/A` and the note gives the reason. `MIE.RELATIVE_INDEX_U` gives two rows: the real part and the imaginary part. A standard deviation that is negative, infinite or not a number gives an error.

Plain formula, then uncertain formula:

```excel
=MIE.SIZE_PARAMETER(0.5,0.55,1)
=MIE.SIZE_PARAMETER_U(0.5,0.55,1,0.01,0.01,0)
```

Cells show:

```text
5.71198664289
5.71198664289 | 0.154390520213 |
```

The functions with a `_U` name are `ANOMALOUS_DIFFRACTION_Q_EXT`, `ANOMALOUS_DIFFRACTION_Q_ABS`, `RAYLEIGH_Q_SCA`, `RAYLEIGH_Q_ABS`, `RAYLEIGH_Q_EXT`, `RAYLEIGH_Q_BACK`, `RAYLEIGH_Q_EXT_SECOND_ORDER`, `HENYEY_GREENSTEIN_PHASE`, `HENYEY_GREENSTEIN_SAMPLE`, `CROSS_SECTION`, `EFFICIENCY_FROM_CROSS_SECTION`, `RAYLEIGH_PHASE`, `RAYLEIGH_PHASE_SAMPLE`, `SIZE_PARAMETER`, `RADIUS_FROM_SIZE_PARAMETER`, `WAVELENGTH_FROM_SIZE_PARAMETER`, `MASS_EXTINCTION_COEFFICIENT` and `RELATIVE_INDEX`.

Functions that Excel does not have today are not in scope: there is no `_U` form of a function that takes arrays of samples or of coefficients (`COEFFICIENTS`, `MEAN_Q_EXT`, and similar), and the functions that need no input range have no uncertainty. The other Excel functions (amplitudes, Mueller elements, `Q_EXT`, `Q_SCA` and `Q_ABS`) are outside the uncertainty scope in `docs/uncertainty-scope.md`.

## Number types

- A cell holds a double-precision number. Text, empty cells and booleans where a number is needed give `#VALUE!` or `#NUM!`.
- A complex value is one row of two cells `[re, im]`. A complex result spills into one row of two cells. Coefficients spill into rows of four cells. Leave space for the spill.
- A range such as `xs` or `weights` is read in row order. `xs` and `weights` need equal lengths. Numeric ranges in the XLL have at most 10,200 cells.

## Accuracy

The binding adds no calculation. It passes numbers to the Rust core, so each result has the same bits as the Rust result. The test run compares every output element, real part and imaginary part, with direct Rust results.
The Rust core was compared with a 50-digit reference (mpmath) and with scipy and numpy. The comparison covered 23 functions in double and single precision and 16,075 test rows, 522 of them input-error rows.
The largest error is 3.6 times machine epsilon times a scale set by the test row (the value `eps * scale`). It is not a relative error. There is no guarantee of accuracy beyond the compared rows, and there was no comparison with another Mie package. Read [the validation report](https://github.com/ricemath/ricemath-mie/blob/main/docs/validation-report.json) for each function.

The batch functions are available in the Rust library only.

## Release notes

Newest first. This list holds only what a user of this language can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.md).

### Unreleased

- The Excel Office add-in and the XLL can be built from a checkout. See [the XLL page](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel-xll.md) and [the install steps](#install).
- Both add-ins register 44 functions with the names `MIE.<NAME>`. They also register 18 functions with the suffix `_U` that take standard deviations. See [Uncertainty](#uncertainty).

### Release 0.1.1 (2026-12-08, Rust core)

The Rust core that this binding calls is at version 0.1.1 on crates.io. This binding is not in a package registry. Build it from a checkout.

## Help

Ask a question or report a problem on [the issues page](https://github.com/ricemath/ricemath-mie/issues).

## Technical notes

This part is for maintainers.

### Status

The package in `excel/` is private. The metadata and the wasm module provide 44 functions. The add-in calls the Rust core through the JavaScript wrapper; no Excel host is needed for the Node tests. The native XLL is described in [the XLL page](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel-xll.md).

### How it works

[`excel/src/functions.html`](https://github.com/ricemath/ricemath-mie/blob/main/excel/src/functions.html) is the shared runtime page.
It loads Office.js and the built `register.js`. After `Office.onReady`, the runtime
fetches the adjacent `ricemath_mie_wasm.wasm`, calls the JavaScript wrapper's `load`,
sets the engine, installs the Excel error factory, and associates each function ID.

[`functions.json`](https://github.com/ricemath/ricemath-mie/blob/main/excel/generated/functions.json) is generated from JSDoc
`@customfunction`, parameter, and return declarations by `excel/tools/addin.mjs`.
The manifest supplies namespace `MIE` and the page, script, and metadata URLs.
The build compiles erasable TypeScript, rewrites relative `.ts` imports to `.js`,
and copies metadata, the manifest, wrapper, and built wasm module.

The Rust bits live in `wasm/`, which exposes a plain numbered ABI over the core crate.
The wrapper copies results; the wasm layer owns work buffers. The add-in performs
no physics calculations of its own. See [the wasm document](https://github.com/ricemath/ricemath-mie/blob/main/docs/wasm.md) for the ABI.

### Build and sideload

**Owner steps** below are manual checks; the gate does not install tools, start
an HTTPS server, upload a manifest, or contact the online manifest validator.

1. Install `wasm32-unknown-unknown` and the host JavaScript tools shown below.
   From the repository root, run the gate to build and copy the wasm module to
   `target/wasm/ricemath_mie_wasm.wasm`.
2. Build the add-in with the tool binaries on `PATH`:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000` using a local
   certificate trusted by Excel. Keep its directory layout. Confirm that
   `/excel/src/functions.html`, `/excel/src/register.js`,
   `/excel/src/ricemath_mie_wasm.wasm`, and `/excel/generated/functions.json` load.
4. In an Excel host that supports custom functions and shared runtimes, use
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Availability of this command depends
   on the host and the owner's sideload policy.
5. Enter an example formula and inspect its result and error hover text.

The `https://localhost:3000/` URLs in the manifest are sideload placeholders,
not published service addresses. The page also loads the hosted Office.js script.
The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
is a separate owner check. The local manifest check is deliberately limited and
does not establish acceptance by Excel or AppSource.



### Build and sideload

**Owner steps** below are manual checks; the gate does not install tools, start
an HTTPS server, upload a manifest, or contact the online manifest validator.

1. Install `wasm32-unknown-unknown` and the host JavaScript tools shown below.
   From the repository root, run the gate to build and copy the wasm module to
   `target/wasm/ricemath_mie_wasm.wasm`.
2. Build the add-in with the tool binaries on `PATH`:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000` using a local
   certificate trusted by Excel. Keep its directory layout. Confirm that
   `/excel/src/functions.html`, `/excel/src/register.js`,
   `/excel/src/ricemath_mie_wasm.wasm`, and `/excel/generated/functions.json` load.
4. In an Excel host that supports custom functions and shared runtimes, use
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Availability of this command depends
   on the host and the owner's sideload policy.
5. Enter an example formula and inspect its result and error hover text.

The `https://localhost:3000/` URLs in the manifest are sideload placeholders,
not published service addresses. The page also loads the hosted Office.js script.
The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
is a separate owner check. The local manifest check is deliberately limited and
does not establish acceptance by Excel or AppSource.



### Lint and tests

Owner tool installation (outside the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select a different host tool prefix. The package has no
runtime npm dependency. The gate never runs `npm install`.

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps check
`functions.json` against JSDoc; run `tsc --strict --noEmit` for source and tests;
run typescript-eslint strict checks and `prettier --check excel`; check the
manifest locally; run every `excel/tests/*.test.ts` under Node over the wasm
module; and build `target/excel/dist`. Optional missing tools produce explicit
`SKIPPED` messages. A passing full gate exits 0 with final line `GATE GREEN`.

Every lint exception must use `// eslint-disable-next-line <rule> -- <reason>`.
Keep exceptions specific and justified. TypeScript must remain erasable.

For the document tests alone after building the wasm module:

```sh
RICEMATH_MIE_WASM="$PWD/target/wasm/ricemath_mie_wasm.wasm" \
  node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` checks the real example output line by line, reports the differing
document line, rejects changed output lines, checks exact source inclusion, and
checks every metadata ID and the required sections. These checks need no Excel.
The other Excel tests cover dispatch, fixture replay, metadata, and build assets.



### Example program

The program `excel/examples/example.ts` takes the wasm file as its first argument. It prints five formulas with 12 significant digits. The `{1.5,0}` literal is a two-cell row. The last row calls the dispatcher with a missing argument to show the `#VALUE!` mapping. It is a diagnostic, not an Excel formula.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_mie_wasm.wasm
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/mie.js";
import { call, engine, setEngine } from "../src/engine.ts";
import * as mie from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number): void {
  let value: string;
  try {
    value = calculate().toPrecision(12);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    value = error.message;
  }
  console.log(`${formula.padEnd(42)} | ${value}`);
}

console.log(`${"Formula".padEnd(42)} | Value`);
cell("=MIE.SIZE_PARAMETER(0.5,0.55,1)", (): number => mie.size_parameter(0.5, 0.55, 1));
cell("=MIE.Q_EXT(2,{1.5,0})", (): number => mie.q_ext(2, [[1.5, 0]]));
cell("=MIE.ASYMMETRY(2,{1.5,0})", (): number => mie.asymmetry(2, [[1.5, 0]]));
cell("=MIE.RAYLEIGH_Q_SCA(0.01,{1.5,0})", (): number => mie.rayleigh_q_sca(0.01, [[1.5, 0]]));
cell("=MIE.PHASE_FUNCTION(2,{1.5,0},0)", (): number => mie.phase_function(2, [[1.5, 0]], 0));
cell("=MIE.TERMS(-1)", (): number => mie.terms(-1));
// Exercise the real dispatcher's bad-call mapping without an Excel host.
cell("Dispatcher diagnostic: TERMS with no args", (): number =>
  call((): number => {
    engine().f64.call("terms", []);
    throw new Error("Expected the dispatcher to reject missing arguments");
  }),
);
```

<!-- expected output of excel/examples/example.ts -->

```text
Formula                                    | Value
=MIE.SIZE_PARAMETER(0.5,0.55,1)            | 5.71198664289
=MIE.Q_EXT(2,{1.5,0})                      | 1.79841816323
=MIE.ASYMMETRY(2,{1.5,0})                  | 0.625953146124
=MIE.RAYLEIGH_Q_SCA(0.01,{1.5,0})          | 2.30680507497e-9
=MIE.PHASE_FUNCTION(2,{1.5,0},0)           | 0.0268827922553
=MIE.TERMS(-1)                             | #NUM!: x: must be finite and between 2^-20 and 1e4
Dispatcher diagnostic: TERMS with no args  | #VALUE!: wrong argument count
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
