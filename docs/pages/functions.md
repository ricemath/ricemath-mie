# ricemath-mie

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.

**What you can do with it:**

- Turn a radius, a <abbr title="the distance between wave peaks, measured in vacuum unless stated otherwise.">wavelength</abbr> and a <abbr title="the material around the particle.">medium</abbr> into a <abbr title="a number that compares the particle radius with the wavelength in the medium.">size parameter</abbr> with [`size_parameter`](#size_parameter), and the two indices into one with [`relative_index`](#relative_index).
- Find how much light a sphere removes from a beam with [`q_ext`](#q_ext), and split that loss into redirected light with [`q_sca`](#q_sca) and absorbed light with [`q_abs`](#q_abs).
- Find the share of redirected light with [`single_scattering_albedo`](#single_scattering_albedo), and its forward bias with [`asymmetry`](#asymmetry).
- Find the light that returns toward its source with [`q_back`](#q_back) and [`lidar_ratio`](#lidar_ratio).
- Find the wave strength in one direction with [`amplitude_s1`](#amplitude_s1) and [`amplitude_s2`](#amplitude_s2), and the <abbr title="the amount of light power per area.">intensity</abbr> and <abbr title="the direction and pattern of the light wave's electric vibration.">polarization</abbr> with [`mueller_s11`](#mueller_s11) and [`linear_polarization`](#linear_polarization).
- Average over a mixture of sizes with [`mean_q_ext`](#mean_q_ext), or draw a random scattering direction with [`henyey_greenstein_sample`](#henyey_greenstein_sample).
- Convert an efficiency to an area with [`cross_section`](#cross_section), or to a mass-based value with [`mass_extinction_coefficient`](#mass_extinction_coefficient).

**Who uses it:**

- Atmospheric scientists estimate how <abbr title="Tiny drops or solid bits carried in air.">aerosol</abbr> and cloud drops dim sunlight, with [`q_ext`](#q_ext) and [`asymmetry`](#asymmetry).
- Lidar engineers predict the light that dust or smoke sends back to a laser, with [`q_back`](#q_back) and [`lidar_ratio`](#lidar_ratio).
- Paint and coatings chemists choose pigment sizes that scatter light well, with [`q_sca`](#q_sca).
- Sensor designers predict how beads or droplets change a measured signal, with [`phase_function`](#phase_function).

**Main topics:**

- [Mie scattering](https://en.wikipedia.org/wiki/Mie_scattering): the exact solution for light that meets one uniform sphere; the Mie series functions start with [`coefficients`](#coefficients).
- [Light scattering by particles](https://en.wikipedia.org/wiki/Light_scattering_by_particles): the general study of how small objects redirect light.
- [Absorption](https://en.wikipedia.org/wiki/Absorption_(electromagnetic_radiation)): the part of the lost light that the particle keeps.
- [Refractive index](https://en.wikipedia.org/wiki/Refractive_index): the number that tells how a material slows light, used by [`relative_index`](#relative_index).
- [Polarization](https://en.wikipedia.org/wiki/Polarization_(waves)): the direction of the light wave's vibration, used by the Mueller functions.

**A short worked example.** A glass bead has radius 0.1 µm. The light has vacuum wavelength 0.5 µm. The medium is vacuum, so its index is 1. The bead index is 1.5, with no absorption.

1. `size_parameter(0.1, 0.5, 1.0)` gives `x = 1.2566370614359172`.
2. `relative_index(Complex::new(1.5, 0.0), 1.0)` gives `m = 1.5 + 0i`.
3. `terms(x)` gives 12, so `work_len(x)` sizes the work slice.
4. `q_ext(x, m, &mut work)` and `q_sca(x, m, &mut work)` both give `0.4541540910257133`, and `q_abs` gives `0.0`. The bead does not absorb, so all lost light is redirected.
5. `asymmetry(x, m, &mut work)` gives `0.3333137666869805`, which shows a bias toward the forward direction.

## Words to know

- **[Scattering](https://en.wikipedia.org/wiki/Scattering):** light changes direction when it meets a particle.
- **[Absorption](https://en.wikipedia.org/wiki/Absorption_(electromagnetic_radiation)):** a particle takes energy from light, for example as heat.
- **[Extinction](https://en.wikipedia.org/wiki/Attenuation):** light leaves the original beam through scattering and absorption.
- **[Sphere](https://en.wikipedia.org/wiki/Sphere):** a round object with the same radius in every direction.
- **[Radius](https://en.wikipedia.org/wiki/Radius):** the distance from the centre of a sphere to its surface.
- **[Wavelength](https://en.wikipedia.org/wiki/Wavelength):** the distance between wave peaks, measured in vacuum unless stated otherwise.
- **[Medium](https://en.wikipedia.org/wiki/Transmission_medium):** the material around the particle.
- **[Refractive index](https://en.wikipedia.org/wiki/Refractive_index):** a number that describes how a material changes the speed of light.
- **Relative index:** the particle index divided by the medium index.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number):** a number with real and imaginary parts that can describe wave strength and timing.
- **[Imaginary part](https://en.wikipedia.org/wiki/Complex_number):** the second part of a complex number, which describes absorption in a refractive index.
- **[Conjugate](https://en.wikipedia.org/wiki/Complex_conjugate):** a complex number with the same real part and the opposite imaginary part.
- **[Modulus](https://en.wikipedia.org/wiki/Absolute_value):** the nonnegative size of a real or complex number.
- **[Size parameter](https://en.wikipedia.org/wiki/Size_parameter):** a number that compares the particle radius with the wavelength in the medium.
- **[Dimensionless](https://en.wikipedia.org/wiki/Dimensionless_quantity):** a value with no physical unit.
- **[Finite](https://en.wikipedia.org/wiki/NaN):** a value that is neither infinite nor NaN, the computer value for an undefined number.
- **[Cross section](https://en.wikipedia.org/wiki/Cross_section_(physics)):** an effective area that measures how strongly a particle affects light.
- **Efficiency:** a cross section divided by the area of the particle's circular outline.
- **[Backscattering](https://en.wikipedia.org/wiki/Backscatter):** light returns toward its source.
- **[Intensity](https://en.wikipedia.org/wiki/Intensity_(physics)):** the amount of light power per area.
- **[Amplitude](https://en.wikipedia.org/wiki/Amplitude):** a complex number that describes the strength and timing of a wave.
- **[Polarization](https://en.wikipedia.org/wiki/Polarization_(waves)):** the direction and pattern of the light wave's electric vibration.
- **Scattering plane:** the plane through the incoming and outgoing directions.
- **[Mueller matrix](https://en.wikipedia.org/wiki/Mueller_calculus):** a table that describes how scattering changes intensity and polarization.
- **Phase function:** a measure of how likely scattered light is to travel in each direction.
- **[Steradian (sr)](https://en.wikipedia.org/wiki/Steradian):** a unit of solid angle, which measures how much of the view a direction covers.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** an angle unit, with two pi radians in a full turn.
- **[Azimuth](https://en.wikipedia.org/wiki/Azimuth):** the angle around the incoming direction.
- **[Cosine](https://en.wikipedia.org/wiki/Trigonometric_functions):** a number that describes an angle, with 1 forward, 0 sideways, and -1 backward here.
- **Asymmetry parameter:** the mean cosine of the scattering angle, which measures the forward bias.
- **[Coefficient](https://en.wikipedia.org/wiki/Coefficient):** a number that gives the contribution of one part of a calculation.
- **[Mie series](https://en.wikipedia.org/wiki/Mie_scattering):** a sum of wave contributions that solves scattering by a uniform sphere.
- **[Recurrence](https://en.wikipedia.org/wiki/Recurrence_relation):** a calculation that uses earlier values to obtain the next value.
- **[Rayleigh approximation](https://en.wikipedia.org/wiki/Rayleigh_scattering):** a simpler model for a sphere much smaller than the wavelength.
- **[Dipole](https://en.wikipedia.org/wiki/Dipole):** the simplest pattern of electric or magnetic wave response.
- **[Anomalous diffraction approximation](https://en.wikipedia.org/wiki/Anomalous_diffraction_theory):** a simpler model for a large sphere with an index close to the medium index.
- **[Henyey-Greenstein model](https://en.wikipedia.org/wiki/Henyey%E2%80%93Greenstein_phase_function):** a simple phase function set by one forward-bias value.
- **[Uniform sample](https://en.wikipedia.org/wiki/Continuous_uniform_distribution):** a random number drawn with equal likelihood over a stated interval.
- **[Quadrature](https://en.wikipedia.org/wiki/Numerical_integration):** an estimate of an integral from values at chosen points and their weights.
- **Slice:** a view of a sequence of values in memory.
- **Work slice:** memory that the caller supplies for temporary values.
- **[Floating point](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a computer number format with limited precision and range, here `f32` or `f64`.

All calculation functions accept `f32` or `f64` through `Float`.
They return `Result`: either `Ok` with a value or `Err` with an `Error`.
`InvalidInput` names an input to correct.
`NoValue` reports a calculation with no finite result.
A function can reject a nonfinite intermediate value even when its inputs pass the checks.
The `Complex` and `Float` methods below return values directly and do not return `Error`.

## How the parts fit together

The functions fall into groups. Most calls follow the same order.

- **Prepare the numbers.** Use [`size_parameter`](#size_parameter) for `x` and [`relative_index`](#relative_index) for `m`. Check that `x` is in the Mie range and that the modulus of `m` is at most 1000.
- **Size the memory.** Call [`work_len`](#work_len) with `x`. Make a complex work slice of that length. Most Mie functions write their temporary values there. Call [`terms`](#terms) with `x` to size the two output slices for [`coefficients`](#coefficients) or [`internal_coefficients`](#internal_coefficients).
- **Choose the result.** Each of these takes `x`, `m` and the work slice, and returns a number:
  - Efficiencies: [`q_ext`](#q_ext), [`q_sca`](#q_sca), [`q_abs`](#q_abs), [`q_back`](#q_back) and [`q_pr`](#q_pr).
  - Ratios built from those results: [`asymmetry`](#asymmetry), [`lidar_ratio`](#lidar_ratio) and [`single_scattering_albedo`](#single_scattering_albedo).
  - Direction results, which also take the cosine `mu`: [`amplitude_s1`](#amplitude_s1), [`amplitude_s2`](#amplitude_s2), the Mueller functions ([`mueller_s11`](#mueller_s11), [`mueller_s12`](#mueller_s12), [`mueller_s33`](#mueller_s33), [`mueller_s34`](#mueller_s34)), [`phase_function`](#phase_function) and [`linear_polarization`](#linear_polarization).
- **Hand results on.** An efficiency from a Mie function feeds [`cross_section`](#cross_section) to give an area, and [`mass_extinction_coefficient`](#mass_extinction_coefficient) to give area per mass. [`efficiency_from_cross_section`](#efficiency_from_cross_section) goes the other way. [`radius_from_size_parameter`](#radius_from_size_parameter) and [`wavelength_from_size_parameter`](#wavelength_from_size_parameter) undo [`size_parameter`](#size_parameter) for one unknown.
- **Mix sizes.** [`mean_q_ext`](#mean_q_ext), [`mean_q_sca`](#mean_q_sca) and [`mean_q_abs`](#mean_q_abs) take slices of size parameters and weights, and use the same `m` for all sizes.
- **Check a result.** [`q_ext_optical_theorem`](#q_ext_optical_theorem) finds extinction from the forward amplitude, so you can compare it with [`q_ext`](#q_ext). [`forward_amplitude`](#forward_amplitude) and [`back_amplitude`](#back_amplitude) give the two end directions.
- **Choose an alternative.**
  - Use the Rayleigh functions ([`rayleigh_q_sca`](#rayleigh_q_sca), [`rayleigh_q_abs`](#rayleigh_q_abs), [`rayleigh_q_ext`](#rayleigh_q_ext), [`rayleigh_q_back`](#rayleigh_q_back), [`rayleigh_q_ext_second_order`](#rayleigh_q_ext_second_order)) when the sphere is much smaller than the wavelength. They need no work slice.
  - Use [`anomalous_diffraction_q_ext`](#anomalous_diffraction_q_ext) and [`anomalous_diffraction_q_abs`](#anomalous_diffraction_q_abs) for a large sphere with an index close to the medium index. They need no work slice.
  - Use [`henyey_greenstein_phase`](#henyey_greenstein_phase) or [`rayleigh_phase`](#rayleigh_phase) when you want a simple direction model instead of the exact [`phase_function`](#phase_function). Draw random directions with [`henyey_greenstein_sample`](#henyey_greenstein_sample) or [`rayleigh_phase_sample`](#rayleigh_phase_sample).
  - Use [`rayleigh_q_sca_batch`](#rayleigh_q_sca_batch), [`rayleigh_q_abs_batch`](#rayleigh_q_abs_batch) and [`rayleigh_q_ext_batch`](#rayleigh_q_ext_batch) (Rust only) for many small spheres at once. [`batch_kernel`](#batch_kernel) names the backend.
- **Helper types.** The [`Complex`](#complexnew) and [`Float`](#floatfrom_f64) methods are small tools that the other functions use. You rarely need them first.

## Choose memory and calculate wave contributions

### terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` element count.

**It fails when:** The size parameter breaks its limit above.

**Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### work_len

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` count of complex elements, twice `terms(x)`.

**It fails when:** The size parameter breaks its limit above.

**Method:** Doubles the term count.

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `a`, `b`: writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each slice; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Uses downward and upward recurrences for the Mie coefficients.

### internal_coefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `c`, `d`: writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow.

**Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

## Light removed, redirected, or absorbed

### q_ext

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the real parts of the Mie coefficients.

### q_sca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless scattering efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums squared moduli of the Mie coefficients.

### q_abs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Subtracts the scattering sum from the extinction sum.

### q_back

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### q_pr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless radiation pressure efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Combines extinction with the direction-weighted scattering sum.

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless mean cosine of the scattering angle.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined.

**Method:** Divides the direction-weighted scattering sum by the scattering sum.

### lidar_ratio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Extinction cross section divided by the backward cross section per steradian, in sr.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined.

**Method:** Divides extinction by backscattering and multiplies by four pi.

### single_scattering_albedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined.

**Method:** Divides the scattering sum by the extinction sum.

## Light from a mixture of sizes

### mean_q_ext

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### mean_q_sca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

### mean_q_abs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

## Wave strength in a chosen direction

### amplitude_s1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the angular Mie series with angular recurrences.

### amplitude_s2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the angular Mie series with angular recurrences.

### forward_amplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums coefficient pairs from highest order to lowest order.

### back_amplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless complex S1 amplitude; backward S2 has the opposite sign.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums alternating coefficient differences from highest order to lowest order.

### q_ext_optical_theorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

## Intensity and polarization

### mueller_s11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S11 intensity element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Averages the two squared amplitude moduli.

### mueller_s12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes half the difference of the squared amplitude moduli.

### mueller_s33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S33 element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes the real part of S2 times the conjugate of S1.

### mueller_s34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes the imaginary part of S2 times the conjugate of S1.

### phase_function

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined.

**Method:** Divides angular intensity by the total scattering normalization.

### linear_polarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined.

**Method:** Divides the difference of the S1 and S2 intensities by their sum.

## Simple models for scattering directions

### henyey_greenstein_phase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the Henyey-Greenstein expression.

### henyey_greenstein_sample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### rayleigh_phase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Inputs:**

- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the Rayleigh angular expression.

### rayleigh_phase_sample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Inputs:**

- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

## Small-sphere estimates

### rayleigh_q_sca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the Rayleigh dipole expression.

### rayleigh_q_abs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the imaginary part of the Rayleigh dipole response.

### rayleigh_q_ext

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Adds the Rayleigh scattering and absorption expressions.

### rayleigh_q_back

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the backward Rayleigh dipole expression.

### rayleigh_q_ext_second_order

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Applies the second-order Rayleigh extinction expression.

## Large spheres with a small index difference

### anomalous_diffraction_q_ext

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

### anomalous_diffraction_q_abs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

## Convert physical quantities

### size_parameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Inputs:**

- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless size parameter; the result is not restricted to the Mie input range.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### relative_index

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Inputs:**

- `m_particle`: dimensionless particle complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides each particle-index part by the real medium index.

### cross_section

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Inputs:**

- `q`: dimensionless efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Effective area in your length unit squared.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Multiplies efficiency by the circular outline area.

### radius_from_size_parameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Radius in the wavelength length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the size-parameter definition for radius.

### wavelength_from_size_parameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Vacuum wavelength in the radius length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the size-parameter definition for wavelength.

### efficiency_from_cross_section

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Inputs:**

- `c`: cross section in the radius length unit squared; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Dimensionless efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides cross section by the circular outline area.

### mass_extinction_coefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Inputs:**

- `q_ext`: dimensionless extinction efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `density`: particle material mass per volume in units consistent with radius; finite and greater than 0.

**Result:** Area per mass; metres and kg/m^3 give m^2/kg.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides three times extinction efficiency by four times density and radius.

## Complex number methods

### Complex::new

**In plain words:** Builds a complex number from its two parts. Use it for a material that can absorb light.

**Inputs:**

- `re`, `im`: real and imaginary parts in the same unit; any values are accepted.

**Result:** A complex number with the supplied parts.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Stores the two parts unchanged.

### Complex::real

**In plain words:** Builds a complex number with no imaginary part. Use it for a material that does not absorb light.

**Inputs:**

- `re`: real part in your chosen unit; any value is accepted.

**Result:** A complex number with imaginary part zero.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Stores the real part and zero.

### Complex::conj

**In plain words:** Reverses the sign of the imaginary part. Use it to combine wave amplitudes in intensity calculations.

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.

**Result:** Complex conjugate in the input unit.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Negates the imaginary part.

### Complex::norm_sqr

**In plain words:** Tells you the squared size of a complex number. Use it to get intensity from a wave amplitude.

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.

**Result:** Squared modulus in the input unit squared; large parts can overflow.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Adds the squares of the two parts.

### Complex::abs

**In plain words:** Tells you the size of a complex number. Use it to check how large an index or amplitude is.

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.

**Result:** Nonnegative modulus in the input unit.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Uses hypot to avoid overflow from squaring each part.

### Complex::scale

**In plain words:** Changes the size of a complex number by a real factor. Use it to adjust both parts by the same amount.

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.
- `s`: real multiplier; any value is accepted; units multiply with the input units.

**Result:** The scaled complex number.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Multiplies each part by the real factor.

### Complex::is_finite

**In plain words:** Checks whether both parts are ordinary finite numbers. Use it before you accept a complex result.

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.

**Result:** A Boolean: true only when both parts are finite.

**It fails when:** Never returns an error; reports false for a nonfinite part.

**Method:** Tests both components for finiteness.

## Floating point methods

### Float::from_f64

**In plain words:** Converts a double-precision value to the number type in use. Use it to make a constant for either precision.

**Inputs:**

- `v`: f64 value in any unit; any value is accepted.

**Result:** Value in the target type and input unit; conversion to f32 can round or overflow.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Rounds to nearest with ties to even for f32 and preserves f64.

### Float::to_f64

**In plain words:** Converts a value to double precision. Use it when an interface needs f64.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** Exact f64 representation in the input unit for finite f32 and f64 values.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Widens f32 or preserves f64.

### Float::abs

**In plain words:** Removes the sign from a real number. Use it to compare a size with a limit.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** Nonnegative magnitude in the input unit.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Clears the sign bit.

### Float::min

**In plain words:** Chooses the smaller of two numbers. Use it to set an upper bound on a value.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.
- `other`: any floating point value in the same unit.

**Result:** The smaller value; returns other when self is NaN, and returns NaN when other is NaN.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Compares self with other.

### Float::max

**In plain words:** Chooses the larger of two numbers. Use it to set a lower bound on a value.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.
- `other`: any floating point value in the same unit.

**Result:** The larger value; returns other when self is NaN, and returns NaN when other is NaN.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Compares self with other.

### Float::sqrt

**In plain words:** Finds the nonnegative number whose square is the input. Use it to turn a squared size back into a size.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** Square root with square-root units; negative inputs give NaN.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm square root.

### Float::cbrt

**In plain words:** Finds the real number whose cube is the input. Use it when a size rule needs a cube root.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** Cube root with cube-root units, including for negative inputs.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm cube root.

### Float::sin

**In plain words:** Finds the sine of an angle. Use it in a wave or direction calculation.

**Inputs:**

- `self`: angle in radians; any value is accepted; infinite angles give NaN.

**Result:** Dimensionless sine.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm sine.

### Float::cos

**In plain words:** Finds the cosine of an angle. Use it to turn an angle into the direction input for scattering.

**Inputs:**

- `self`: angle in radians; any value is accepted; infinite angles give NaN.

**Result:** Dimensionless cosine.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm cosine.

### Float::hypot

**In plain words:** Finds a distance from two perpendicular components. Use it to find the size of a complex number without squaring large parts directly.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.
- `other`: second component in the same unit; any value is accepted.

**Result:** Nonnegative distance in the input unit.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm hypot function.

### Float::is_nan

**In plain words:** Checks whether a number represents an undefined value. Use it when you need to identify NaN.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** A Boolean: true for NaN.

**It fails when:** Never returns an error; returns a Boolean.

**Method:** Tests the floating point representation.

### Float::is_finite

**In plain words:** Checks whether a number is finite. Use it to reject infinite or undefined results.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** A Boolean: false for infinity and NaN.

**It fails when:** Never returns an error; returns a Boolean.

**Method:** Tests the floating point representation.

## Batch functions

### rayleigh_q_sca_batch

**In plain words:** Calculates small-sphere scattering for a list of particles.
**Languages:** Rust only. **Inputs:** Equal length slices `xs`, `m`, and `out`, in `f32` or `f64`. Uses the scalar input rules of `rayleigh_q_sca`. **Result:** The scalar bits or error per lane. Empty batches succeed. Lane errors do not stop other lanes. **It fails when:** Lengths differ. Checks `m` before `out`. Returns `BatchError::LengthMismatch` with the name, expected length, and actual length; writes nothing. **Method:** Scalar calls in groups of at most 64 on the stack, with no allocation.

### rayleigh_q_abs_batch

**In plain words:** Calculates small-sphere absorption for a list of particles.
**Languages:** Rust only. **Inputs:** Equal length slices `xs`, `m`, and `out`, in `f32` or `f64`. Uses the scalar input rules of `rayleigh_q_abs`. **Result:** The scalar bits or error per lane. Empty batches succeed. Lane errors do not stop other lanes. **It fails when:** Lengths differ. Checks `m` before `out`. Returns `BatchError::LengthMismatch` with the name, expected length, and actual length; writes nothing. **Method:** Scalar calls in groups of at most 64 on the stack, with no allocation.

### rayleigh_q_ext_batch

**In plain words:** Calculates small-sphere extinction for a list of particles.
**Languages:** Rust only. **Inputs:** Equal length slices `xs`, `m`, and `out`, in `f32` or `f64`. Uses the scalar input rules of `rayleigh_q_ext`. **Result:** The scalar bits or error per lane. Empty batches succeed. Lane errors do not stop other lanes. **It fails when:** Lengths differ. Checks `m` before `out`. Returns `BatchError::LengthMismatch` with the name, expected length, and actual length; writes nothing. **Method:** Scalar calls in groups of at most 64 on the stack, with no allocation.

### batch_kernel

**In plain words:** Tells you which batch calculation method is in use.
**Languages:** Rust only. **Inputs:** None. **Result:** The string `"scalar"`. **It fails when:** It cannot fail. **Method:** Returns the name of the scalar backend.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
