# ricemath-mie

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

The numeric forms use `f64` for `name`, `f32` for `name_f32` with one rounding, measured values for `name_u`, and integers or exact ratios for `name_ratio`. A ratio form returns an exact result when its function has an exact rational formula; otherwise it rounds each ratio once and returns the plain result. Integers that `f64` cannot represent exactly are rejected. See `docs/number-forms.tsv` for the complete list.

For example, `rayleigh_phase(0.0)` gives `0.75`; `rayleigh_phase_f32(0.0_f32)` gives `0.75`; `rayleigh_phase_u(Measured::exact(0.0))` gives value `0.75` and standard deviation `0.0`; and `mass_extinction_coefficient_ratio(2, 1, 3)` gives the exact ratio `1/2`.

## In plain words

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a <abbr title="a round object with the same radius in every direction.">sphere</abbr> made of one material.
The light arrives as a <abbr title="a plane wave: a wave whose equal-phase surfaces are parallel planes.">flat wave</abbr> in a surrounding material that does not take in light.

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
- <abbr title="light detection and ranging: using returned laser light to sense objects or particles.">Lidar</abbr> engineers predict the light that dust or smoke sends back to a laser, with [`q_back`](#q_back) and [`lidar_ratio`](#lidar_ratio).
- Paint and coatings chemists choose pigment sizes that scatter light well, with [`q_sca`](#q_sca).
- Sensor designers predict how beads or droplets change a measured signal, with [`phase_function`](#phase_function).

**Main topics:**

- [Mie scattering](https://en.wikipedia.org/wiki/Mie_scattering): the exact solution for light that meets one uniform sphere; the Mie series functions start with [`coefficients`](#coefficients).
- [Light scattering by particles](https://en.wikipedia.org/wiki/Light_scattering_by_particles): the general study of how small objects redirect light.
- [Absorption](https://en.wikipedia.org/wiki/Absorption_(electromagnetic_radiation)): the part of the lost light that the particle keeps.
- [Refractive index](https://en.wikipedia.org/wiki/Refractive_index): the number that tells how a material slows light, used by [`relative_index`](#relative_index).
- [Polarization](https://en.wikipedia.org/wiki/Polarization_(waves)): the direction of the light wave's vibration, used by the Mueller functions.

**A short worked example.** A glass bead has radius 0.1 µm. The light has vacuum wavelength 0.5 µm. The medium is <abbr title="space with no material, used here as a medium with refractive index one.">vacuum</abbr>, so its index is 1. The bead index is 1.5, with no absorption.

1. `size_parameter(0.1, 0.5, 1.0)` gives `x = 1.2566370614359172`.
2. `relative_index(Complex::new(1.5, 0.0), 1.0)` gives `m = 1.5 + 0i`.
3. `terms(x)` gives 12, so `work_len(x)` sizes the work slice.
4. `q_ext(x, m, &mut work)` and `q_sca(x, m, &mut work)` both give `0.4541540910257133`, and `q_abs` gives `0.0`. The bead does not absorb, so all lost light is redirected.
5. `asymmetry(x, m, &mut work)` gives `0.3333137666869805`, which shows a bias toward the forward direction.

## New in Ada

The Ada package now has eight more functions: `relative_index`, `cross_section`, `radius_from_size_parameter`, `wavelength_from_size_parameter`, `henyey_greenstein_phase`, `henyey_greenstein_sample`, `rayleigh_phase` and `rayleigh_phase_sample`. Each is a procedure with a `Fault` out parameter. The [Ada page](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) gives units, errors and one example for each. The Ada forms with an uncertainty are not offered for these eight yet.

## Words to know

- **[Scattering](https://en.wikipedia.org/wiki/Scattering):** light changes direction when it meets a particle.
- **[Absorption](https://en.wikipedia.org/wiki/Absorption_(electromagnetic_radiation)):** a particle takes energy from light, for example as heat.
- **[Extinction](https://en.wikipedia.org/wiki/Attenuation):** light leaves the original beam through scattering and absorption.
- **[Sphere](https://en.wikipedia.org/wiki/Sphere):** a round object with the same radius in every direction.
- **[Radius](https://en.wikipedia.org/wiki/Radius):** the distance from the centre of a sphere to its surface.
- **[Wavelength](https://en.wikipedia.org/wiki/Wavelength):** the distance between wave peaks, measured in vacuum unless stated otherwise.
- **[Medium](https://en.wikipedia.org/wiki/Transmission_medium):** the material around the particle.
- **[Refractive index](https://en.wikipedia.org/wiki/Refractive_index):** a number that describes how a material changes the speed of light.
- **[Relative index](https://en.wikipedia.org/wiki/Refractive_index):** the particle index divided by the medium index.
- **[Complex number](https://en.wikipedia.org/wiki/Complex_number):** a number with real and imaginary parts that can describe wave strength and timing.
- **[Imaginary part](https://en.wikipedia.org/wiki/Complex_number):** the second part of a complex number, which describes absorption in a refractive index.
- **[Conjugate](https://en.wikipedia.org/wiki/Complex_conjugate):** a complex number with the same real part and the opposite imaginary part.
- **[Modulus](https://en.wikipedia.org/wiki/Absolute_value):** the nonnegative size of a real or complex number.
- **[Size parameter](https://en.wikipedia.org/wiki/Size_parameter):** a number that compares the particle radius with the wavelength in the medium.
- **[Dimensionless](https://en.wikipedia.org/wiki/Dimensionless_quantity):** a value with no physical unit.
- **[Finite](https://en.wikipedia.org/wiki/NaN):** a value that is neither infinite nor NaN, the computer value for an undefined number.
- **[Cross section](https://en.wikipedia.org/wiki/Cross_section_(physics)):** an effective area that measures how strongly a particle affects light.
- **[Efficiency](https://en.wikipedia.org/wiki/Scattering_cross_section):** a cross section divided by the area of the particle's circular outline.
- **[Backscattering](https://en.wikipedia.org/wiki/Backscatter):** light returns toward its source.
- **[Intensity](https://en.wikipedia.org/wiki/Intensity_(physics)):** the amount of light power per area.
- **[Amplitude](https://en.wikipedia.org/wiki/Amplitude):** a complex number that describes the strength and timing of a wave.
- **[Polarization](https://en.wikipedia.org/wiki/Polarization_(waves)):** the direction and pattern of the light wave's electric vibration.
- **[Scattering plane](https://en.wikipedia.org/wiki/Scattering):** the plane through the incoming and outgoing directions.
- **[Mueller matrix](https://en.wikipedia.org/wiki/Mueller_calculus):** a table that describes how scattering changes intensity and polarization.
- **[Phase function](https://en.wikipedia.org/wiki/Phase_function):** a measure of how likely scattered light is to travel in each direction.
- **[Steradian (sr)](https://en.wikipedia.org/wiki/Steradian):** a unit of solid angle, which measures how much of the view a direction covers.
- **[Radian](https://en.wikipedia.org/wiki/Radian):** an angle unit, with two pi radians in a full turn.
- **[Azimuth](https://en.wikipedia.org/wiki/Azimuth):** the angle around the incoming direction.
- **[Cosine](https://en.wikipedia.org/wiki/Trigonometric_functions):** a number that describes an angle, with 1 forward, 0 sideways, and -1 backward here.
- **[Asymmetry parameter](https://en.wikipedia.org/wiki/Mie_scattering):** the mean cosine of the scattering angle, which measures the forward bias.
- **[Coefficient](https://en.wikipedia.org/wiki/Coefficient):** a number that gives the contribution of one part of a calculation.
- **[Mie series](https://en.wikipedia.org/wiki/Mie_scattering):** a sum of wave contributions that solves scattering by a uniform sphere.
- **[Recurrence](https://en.wikipedia.org/wiki/Recurrence_relation):** a calculation that uses earlier values to obtain the next value.
- **[Rayleigh approximation](https://en.wikipedia.org/wiki/Rayleigh_scattering):** a simpler model for a sphere much smaller than the wavelength.
- **[Dipole](https://en.wikipedia.org/wiki/Dipole):** the simplest pattern of electric or magnetic wave response.
- **[Anomalous diffraction approximation](https://en.wikipedia.org/wiki/Anomalous_diffraction_theory):** a simpler model for a large sphere with an index close to the medium index.
- **[Henyey-Greenstein model](https://en.wikipedia.org/wiki/Henyey%E2%80%93Greenstein_phase_function):** a simple phase function set by one forward-bias value.
- **[Uniform sample](https://en.wikipedia.org/wiki/Continuous_uniform_distribution):** a random number drawn with equal likelihood over a stated interval.
- **[Quadrature](https://en.wikipedia.org/wiki/Numerical_integration):** an estimate of an <abbr title="a continuous total obtained by adding contributions over an interval or region.">integral</abbr> from values at chosen points and their weights.
- **[Slice](https://en.wikipedia.org/wiki/Array_slicing):** a view of a sequence of values in memory.
- **[Work slice](https://en.wikipedia.org/wiki/Scratchpad_memory):** memory that the caller supplies for temporary values.
- **[Floating point](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** a computer number format with limited precision and range, here `f32` or `f64`.

- **[Multipole](https://en.wikipedia.org/wiki/Multipole_expansion):** one wave pattern in a sequence of increasingly detailed angular patterns.
- **[Riccati-Bessel functions](https://en.wikipedia.org/wiki/Bessel_function#Riccati%E2%80%93Bessel_functions):** radial wave functions multiplied by their argument, used to match waves at a sphere surface.
- **[Logarithmic derivative](https://en.wikipedia.org/wiki/Logarithmic_derivative):** the derivative of a function divided by the function itself; a derivative measures how fast a value changes.
- **[Optical theorem](https://en.wikipedia.org/wiki/Optical_theorem):** the relation between the forward scattered wave and total removal from the incident beam.
- **[Normalization](https://en.wikipedia.org/wiki/Normalization_(statistics)):** scaling a result so its total over the allowed directions is one.
- **[Probability density](https://en.wikipedia.org/wiki/Probability_density_function):** a value that gives probability after integration over an interval or region.
- **[Cumulative distribution](https://en.wikipedia.org/wiki/Cumulative_distribution_function):** the probability accumulated up to a chosen value.
- **[Inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling):** drawing a value by inverting a cumulative distribution at a uniform random number.
- **[Taylor series](https://en.wikipedia.org/wiki/Taylor_series):** a sum of powers that describes a function near a chosen argument.
- **[Cancellation](https://en.wikipedia.org/wiki/Catastrophic_cancellation):** loss of relative precision when nearly equal rounded values are subtracted.
- **[Overflow](https://en.wikipedia.org/wiki/Arithmetic_overflow):** a calculation whose magnitude exceeds the finite range of the number type.
- **[Underflow](https://en.wikipedia.org/wiki/Arithmetic_underflow):** a calculation whose nonzero magnitude is too small to retain full precision in the number type.
- **[NaN](https://en.wikipedia.org/wiki/NaN):** not a number, the floating-point marker for an undefined numeric value.
- **[Hypotenuse](https://en.wikipedia.org/wiki/Hypot):** the length opposite the right angle in a right triangle, computed from its two shorter sides.
- **[Round to nearest, ties to even](https://en.wikipedia.org/wiki/IEEE_754#Rounding_rules):** choose the closest representable value; a tie chooses the value with an even last <abbr title="the digits that carry precision in a floating-point value.">significand</abbr> bit.
- **[Cartesian representation](https://en.wikipedia.org/wiki/Complex_number):** the real and imaginary parts used as two coordinates of a complex number.
- **[Geometric area](https://en.wikipedia.org/wiki/Area_of_a_circle):** the area pi times radius squared of the sphere outline.
- **[Solid angle](https://en.wikipedia.org/wiki/Solid_angle):** the amount of directional space covered by a region, measured in steradians.
- **[Circular polarization](https://en.wikipedia.org/wiki/Circular_polarization):** a wave whose electric vibration rotates around its direction of travel.
- **[Batch](https://en.wikipedia.org/wiki/Batch_processing):** a group of particles processed in one call.
- **[Lane](https://en.wikipedia.org/wiki/SIMD):** one particle position in a batch, with its own input and output.
- **[SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data):** single instruction, multiple data: applying one operation to several values together.
- **[Scalar computation](https://en.wikipedia.org/wiki/Scalar_processor):** processing one value at a time.
- **[Boolean](https://en.wikipedia.org/wiki/Boolean_data_type):** a value that is either true or false.
- **[libm](https://en.wikipedia.org/wiki/C_mathematical_functions):** the math library used here for roots and trigonometric functions.
- **[Float type](https://en.wikipedia.org/wiki/Floating-point_arithmetic):** the chosen number format: `f32` has less precision and range than `f64`.
- **[Pole](https://en.wikipedia.org/wiki/Pole_(complex_analysis)):** an argument where a formula grows without a finite bound.
- **[Wave delay](https://en.wikipedia.org/wiki/Phase_(waves)):** the timing shift of one wave relative to another.
- **[Momentum](https://en.wikipedia.org/wiki/Radiation_pressure):** the quantity carried by light that can produce a force when transferred.
- **[Uniform sphere](https://en.wikipedia.org/wiki/Homogeneity_(physics)):** a sphere with the same material properties throughout.

- **[Vacuum](https://en.wikipedia.org/wiki/Vacuum):** space with no material, used here as the reference medium with index one.
- **[Plane wave](https://en.wikipedia.org/wiki/Plane_wave):** a wave with parallel flat surfaces at the same stage of vibration.
- **[Lidar](https://en.wikipedia.org/wiki/Lidar):** light detection and ranging: using the return from laser light to sense objects or particles.
- **[Wave order](https://en.wikipedia.org/wiki/Multipole_expansion):** the position of a wave contribution in the Mie sequence, starting at order one.
- **[Field](https://en.wikipedia.org/wiki/Electromagnetic_field):** the electric or magnetic influence whose strength and timing describe the light wave.
- **[Precision](https://en.wikipedia.org/wiki/Precision_(computer_science)):** how much numerical detail a number format can retain.
- **[Weight](https://en.wikipedia.org/wiki/Weighted_arithmetic_mean):** a supplied nonnegative value that sets how much a chosen size contributes to an average.
- **[Bit](https://en.wikipedia.org/wiki/Bit):** one binary digit in a computer representation.
- **[Scalar backend](https://en.wikipedia.org/wiki/Scalar_processor):** the implementation that processes individual values instead of several values together.

- **[Significand](https://en.wikipedia.org/wiki/Significand):** the digits that carry precision in a floating-point value.
- **[Integral](https://en.wikipedia.org/wiki/Integral):** a continuous total obtained by adding contributions over an interval or region.
- **[Vector](https://en.wikipedia.org/wiki/Euclidean_vector):** a quantity described by components along chosen directions.
- **[Cubic equation](https://en.wikipedia.org/wiki/Cubic_equation):** an equation whose highest power of the unknown value is three.
- **[Attenuation](https://en.wikipedia.org/wiki/Attenuation):** reduction of a beam as it travels through material.

Wikipedia links are optional reading aids for the named concepts and methods.
The explanations here follow the library implementation, not those linked articles.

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

**More detail:** The result counts the wave orders retained in the [Mie series](https://en.wikipedia.org/wiki/Mie_scattering).
The term rule takes the integer part of the size parameter plus eight times its cube root plus three.
It uses `f64` even for `f32` inputs, so the count avoids rounding in the narrower type.

**How it fits:** Call this before [`coefficients`](#coefficients) to size each output slice; use [`work_len`](#work_len) for temporary storage.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` element count.

**It fails when:** The size parameter breaks its limit above.

**Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

**Sources:** Method: docs/methods/coefficients.md, section terms (kind: algorithm). Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the rule has fitted constants; the named source was not read.

### work_len

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**More detail:** The result counts temporary complex values rather than bytes.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) method stores one sequence for each of its two coefficient families, so it doubles the term count.
The integer result uses the same checked size range as the term rule.

**How it fits:** Call this before [`q_ext`](#q_ext) or [`amplitude_s1`](#amplitude_s1), then supply that many complex values as work storage.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` count of complex elements, twice `terms(x)`.

**It fails when:** The size parameter breaks its limit above.

**Method:** Doubles the term count.

**Sources:** Method: docs/methods/coefficients.md, section work_len (kind: definition).

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**More detail:** The two output sequences give the electric and magnetic multipole contributions outside the sphere.
The [Riccati-Bessel recurrence](https://en.wikipedia.org/wiki/Bessel_function#Riccati%E2%80%93Bessel_functions) method matches the fields at the sphere surface through ratios of radial wave functions.
It computes logarithmic derivatives downward and switches to radial ratios above the size parameter to avoid loss of small values in an upward recurrence.
Arithmetic stays in the chosen float type, apart from the term count; a nonfinite coefficient gives `NoValue`.

**How it fits:** Size each output with [`terms`](#terms); use [`internal_coefficients`](#internal_coefficients) for fields inside the sphere, or [`q_sca`](#q_sca) for a summed result.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `a`, `b`: writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each slice; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Uses downward and upward recurrences for the Mie coefficients.

**Sources:** Method: docs/methods/coefficients.md, section coefficients (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### internal_coefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**More detail:** The output sequences describe the wave inside the sphere rather than the wave sent outward.
The [Riccati-Bessel recurrence](https://en.wikipedia.org/wiki/Bessel_function#Riccati%E2%80%93Bessel_functions) method combines logarithmic derivatives with ratios that enforce the surface conditions.
Its internal radial functions can overflow for a large imaginary part of the index times size, so valid inputs can still give `NoValue`.

**How it fits:** Use [`terms`](#terms) for the two output lengths; choose [`coefficients`](#coefficients) when you need the external scattering contributions.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `c`, `d`: writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow.

**Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

**Sources:** Method: docs/methods/coefficients.md, section internal_coefficients (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

## Light removed, redirected, or absorbed

![Call flow from physical inputs through work storage to Mie efficiencies and angular results](../images/mie-call-flow.svg)

The drawing shows call choices; each Mie result call fills its own supplied work storage.
This is an illustration, not to scale.

### q_ext

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**More detail:** The result measures removal from the incoming beam relative to the sphere outline area.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) weights the real part of each coefficient pair by twice its order plus one, then scales the sum by two divided by size squared.
The full series uses the stated Mie input range and arithmetic in the selected float type.

**How it fits:** Prepare storage with [`work_len`](#work_len), then compare with [`q_sca`](#q_sca) and [`q_abs`](#q_abs) or convert the result with [`cross_section`](#cross_section).

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the real parts of the Mie coefficients.

**Sources:** Method: docs/methods/efficiency.md, section q_ext (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### q_sca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**More detail:** The result measures power redirected into all outgoing directions relative to the sphere outline area.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) weights the squared moduli of both coefficient families by twice their order plus one and scales their sum by two divided by size squared.
It uses the full checked Mie range rather than a small-sphere approximation.

**How it fits:** Use [`work_len`](#work_len) first; combine this result with [`q_abs`](#q_abs) to interpret [`q_ext`](#q_ext).

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless scattering efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums squared moduli of the Mie coefficients.

**Sources:** Method: docs/methods/efficiency.md, section q_sca (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### q_abs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**More detail:** The result measures energy retained by the sphere relative to its outline area.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) subtracts the scattering sum from the extinction sum before applying their common size factor.
Cancellation can leave a small negative result for a nonabsorbing sphere; the implementation does not clamp it.

**How it fits:** Compare with [`q_ext`](#q_ext) and [`q_sca`](#q_sca); use [`rayleigh_q_abs`](#rayleigh_q_abs) when the small-sphere conditions apply.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Subtracts the scattering sum from the extinction sum.

**Sources:** Method: docs/methods/efficiency.md, section q_abs (kind: definition).

### q_back

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**More detail:** The result measures the return in exactly the backward direction using the stated four-pi convention.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) alternates signs between wave orders in the difference of the coefficient families, then squares the sum modulus and divides by size squared.
It uses the full checked Mie range; small backward returns can be sensitive to cancellation.

**How it fits:** Use [`back_amplitude`](#back_amplitude) for the complex return wave, or [`lidar_ratio`](#lidar_ratio) to compare that return with beam loss.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

**Sources:** Method: docs/methods/backscatter.md, section q_back (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### q_pr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**More detail:** The result measures the momentum transferred along the incoming beam relative to the incident momentum on the sphere outline.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) subtracts direction-weighted scattering from extinction, equivalent to extinction minus asymmetry times scattering efficiency.
It computes this combination directly from the sums, so it does not divide by a possibly zero scattering efficiency.

**How it fits:** Compare with [`asymmetry`](#asymmetry), [`q_ext`](#q_ext) and [`q_sca`](#q_sca) to separate beam loss from the effect of scattering direction.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless radiation pressure efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Combines extinction with the direction-weighted scattering sum.

**Sources:** Method: docs/methods/asymmetry.md, section q_pr (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**More detail:** The result is the average outgoing angle cosine, weighted by scattered power.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) combines products from neighboring wave orders and the two coefficient families, then divides by total scattering.
Zero scattering makes the ratio undefined, and the finite-result check returns `NoValue`.

**How it fits:** Use it with [`q_sca`](#q_sca) to interpret [`q_pr`](#q_pr), or as a bias for the approximate [`henyey_greenstein_phase`](#henyey_greenstein_phase).

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless mean cosine of the scattering angle.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined.

**Method:** Divides the direction-weighted scattering sum by the scattering sum.

**Sources:** Method: docs/methods/asymmetry.md, section asymmetry (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### lidar_ratio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**More detail:** The result compares removal from a beam with the return per unit solid angle toward its source.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) forms extinction and the alternating backward sum, then divides their corresponding powers with the four-pi factor.
A zero backward return cannot define the ratio and gives `NoValue`.

**How it fits:** Use [`q_ext`](#q_ext) for the beam-loss efficiency alone, or [`q_back`](#q_back) for the backward efficiency alone.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Extinction cross section divided by the backward cross section per steradian, in sr.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined.

**Method:** Divides extinction by backscattering and multiplies by four pi.

**Sources:** Method: docs/methods/backscatter.md, section lidar_ratio (kind: derived).

### single_scattering_albedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**More detail:** The result is the fraction of removed power that is scattered rather than absorbed.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) divides its scattering sum by its extinction sum.
It rejects zero extinction and an index equal to the medium, then clamps a finite ratio to the physical interval after rounding.

**How it fits:** Compare [`q_sca`](#q_sca) with [`q_ext`](#q_ext) to see the two parts of this ratio; use [`q_abs`](#q_abs) for absorbed power.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined.

**Method:** Divides the scattering sum by the extinction sum.

**Sources:** Method: docs/methods/efficiency.md, section single_scattering_albedo (kind: definition).

## Light from a mixture of sizes

### mean_q_ext

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**More detail:** The result averages the efficiency for light removed from the beam, giving larger particle outlines more weight.
The [quadrature method](https://en.wikipedia.org/wiki/Numerical_integration) multiplies each supplied weight by size squared and its individual efficiency, then divides by the sum of area weights.
Weights are scaled by their largest value before summing to reduce overflow risk, but the caller must assess the integration error.

**How it fits:** Use [`q_ext`](#q_ext) for one size, and [`work_len`](#work_len) at the largest size to prepare shared storage.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

**Sources:** Method: docs/methods/efficiency.md, section mean_q_ext (kind: definition).

### mean_q_sca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**More detail:** The result averages the efficiency for light redirected, giving larger particle outlines more weight.
The [quadrature method](https://en.wikipedia.org/wiki/Numerical_integration) multiplies each supplied weight by size squared and its individual efficiency, then divides by the sum of area weights.
Weights are scaled by their largest value before summing to reduce overflow risk, but the caller must assess the integration error.

**How it fits:** Use [`q_sca`](#q_sca) for one size, and [`work_len`](#work_len) at the largest size to prepare shared storage.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

**Sources:** Method: docs/methods/efficiency.md, section mean_q_sca (kind: definition).

### mean_q_abs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**More detail:** The result averages the efficiency for light absorbed, giving larger particle outlines more weight.
The [quadrature method](https://en.wikipedia.org/wiki/Numerical_integration) multiplies each supplied weight by size squared and its individual efficiency, then divides by the sum of area weights.
Weights are scaled by their largest value before summing to reduce overflow risk, but the caller must assess the integration error.

**How it fits:** Use [`q_abs`](#q_abs) for one size, and [`work_len`](#work_len) at the largest size to prepare shared storage.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

**Method:** Sums efficiencies at the supplied quadrature points with area weights.

**Sources:** Method: docs/methods/efficiency.md, section mean_q_abs (kind: definition).

## Wave strength in a chosen direction

The lower panel of the [call-flow and angle drawing](../images/mie-call-flow.svg) shows the `mu` convention.
Forward is 1, sideways is 0, and backward is -1.

### amplitude_s1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**More detail:** The complex result describes the outgoing wave for the perpendicular polarization component.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) combines both coefficient families with angle-dependent factors generated by recurrence.
The cosine range includes both endpoints, and arithmetic uses the chosen float type.

**How it fits:** Call [`work_len`](#work_len) first; pair this with [`amplitude_s2`](#amplitude_s2) or use [`mueller_s11`](#mueller_s11) for unpolarized intensity.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the angular Mie series with angular recurrences.

**Sources:** Method: docs/methods/amplitude.md, section amplitude_s1 (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### amplitude_s2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**More detail:** The complex result describes the outgoing wave for the parallel polarization component.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) exchanges the angular factors attached to the two coefficient families compared with the perpendicular amplitude.
The cosine range includes both endpoints, and arithmetic uses the chosen float type.

**How it fits:** Pair it with [`amplitude_s1`](#amplitude_s1) for polarization calculations; use [`forward_amplitude`](#forward_amplitude) when only the forward direction matters.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums the angular Mie series with angular recurrences.

**Sources:** Method: docs/methods/amplitude.md, section amplitude_s2 (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### forward_amplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**More detail:** The result is the common value of the two amplitudes straight ahead.
The endpoint [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) sums coefficient pairs with half their wave-order weight, from highest order to lowest.
This avoids the angular recurrence at the endpoint but still uses the full Mie range and work storage.

**How it fits:** Use [`amplitude_s1`](#amplitude_s1) for other directions, or [`q_ext_optical_theorem`](#q_ext_optical_theorem) to turn the forward wave into extinction.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums coefficient pairs from highest order to lowest order.

**Sources:** Method: docs/methods/amplitude.md, section forward_amplitude (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### back_amplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**More detail:** The result is the perpendicular amplitude straight back toward the source.
The endpoint [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) sums alternating coefficient differences with half their wave-order weight, from highest order to lowest.
The parallel amplitude has the opposite sign there; both use the same full Mie input range.

**How it fits:** Use [`amplitude_s2`](#amplitude_s2) for the parallel wave at an arbitrary angle, or [`q_back`](#q_back) for backward power efficiency.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless complex S1 amplitude; backward S2 has the opposite sign.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Sums alternating coefficient differences from highest order to lowest order.

**Sources:** Method: docs/methods/amplitude.md, section back_amplitude (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### q_ext_optical_theorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**More detail:** The result is extinction recovered from the forward scattered wave.
The [optical theorem](https://en.wikipedia.org/wiki/Optical_theorem) uses four times the real forward amplitude divided by size squared in this library convention.
It inherits the forward-amplitude input checks and finite-result checks.

**How it fits:** Compare with [`q_ext`](#q_ext) as a consistency check; use [`forward_amplitude`](#forward_amplitude) when you need the complex wave itself.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

**Sources:** Method: docs/methods/amplitude.md, section q_ext_optical_theorem (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

## Intensity and polarization

### mueller_s11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**More detail:** The result gives the intensity factor for incident light with no preferred polarization.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method averages the squared moduli of the two amplitudes.
It inherits the Mie size and index limits and checks the final intensity for finiteness.

**How it fits:** Use [`amplitude_s1`](#amplitude_s1) and [`amplitude_s2`](#amplitude_s2) for wave information, or [`phase_function`](#phase_function) for a normalized angular density.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S11 intensity element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Averages the two squared amplitude moduli.

**Sources:** Method: docs/methods/mueller.md, section mueller_s11 (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### mueller_s12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**More detail:** The result records the signed difference between the two linear polarization intensity factors.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method subtracts the perpendicular squared amplitude from the parallel one and halves the difference.
Cancellation can reduce precision when the two intensities nearly agree; the full Mie input limits still apply.

**How it fits:** Read it with [`mueller_s11`](#mueller_s11); [`linear_polarization`](#linear_polarization) returns the corresponding perpendicular preference as a ratio.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes half the difference of the squared amplitude moduli.

**Sources:** Method: docs/methods/mueller.md, section mueller_s12 (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### mueller_s33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**More detail:** The result retains information about the relative timing of the two polarization components.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method takes the real part of the parallel amplitude times the conjugate of the perpendicular amplitude.
The amplitude input limits apply, and a nonfinite product gives `NoValue`.

**How it fits:** Use [`mueller_s34`](#mueller_s34) for the imaginary part of the same product, together with [`mueller_s11`](#mueller_s11) and [`mueller_s12`](#mueller_s12).

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S33 element.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes the real part of S2 times the conjugate of S1.

**Sources:** Method: docs/methods/mueller.md, section mueller_s33 (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### mueller_s34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**More detail:** The result describes coupling between tilted linear and circular polarization components.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method takes the imaginary part of the parallel amplitude times the conjugate of the perpendicular amplitude.
Its sign follows the stated time convention; a nonfinite product gives `NoValue`.

**How it fits:** Pair it with [`mueller_s33`](#mueller_s33) for the real part, or inspect [`amplitude_s1`](#amplitude_s1) and [`amplitude_s2`](#amplitude_s2) directly.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Takes the imaginary part of S2 times the conjugate of S1.

**Sources:** Method: docs/methods/mueller.md, section mueller_s34 (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### phase_function

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**More detail:** The result is an angular probability density whose integral over the sphere is one.
The [Mie series](https://en.wikipedia.org/wiki/Mie_scattering) method divides the sum of squared amplitudes by four pi times the scattering sum.
The normalization is undefined when scattering vanishes, so a nonfinite ratio gives `NoValue`.

**How it fits:** Use [`mueller_s11`](#mueller_s11) for the intensity before normalization, or [`henyey_greenstein_phase`](#henyey_greenstein_phase) for a simpler angular model.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined.

**Method:** Divides angular intensity by the total scattering normalization.

**Sources:** Method: docs/methods/phase.md, section phase_function (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### linear_polarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**More detail:** The result measures preference for perpendicular over parallel linear polarization.
The [Mueller calculus](https://en.wikipedia.org/wiki/Mueller_calculus) method divides the perpendicular-minus-parallel intensity difference by their sum.
A direction with zero total intensity has no defined polarization ratio and gives `NoValue`.

**How it fits:** Compare [`mueller_s12`](#mueller_s12) with [`mueller_s11`](#mueller_s11), remembering the opposite sign of the S12 difference.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined.

**Method:** Divides the difference of the S1 and S2 intensities by their sum.

**Sources:** Method: docs/methods/phase.md, section linear_polarization (kind: textbook). Bohren, C. F. (1998), formula; locator: missing; not read. Wiscombe, W. J. (1980), algorithm; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

## Simple models for scattering directions

### henyey_greenstein_phase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**More detail:** The result is an angular probability density specified by one mean-cosine parameter.
The [Henyey-Greenstein method](https://en.wikipedia.org/wiki/Henyey%E2%80%93Greenstein_phase_function) divides one minus bias squared by four pi times an angle-dependent factor raised to the three-halves power.
The implementation requires bias strictly between the endpoints; it does not reproduce all details of a Mie angular pattern.

**How it fits:** Use [`asymmetry`](#asymmetry) to obtain a sphere bias, [`henyey_greenstein_sample`](#henyey_greenstein_sample) to draw directions, or [`phase_function`](#phase_function) for the Mie pattern.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the Henyey-Greenstein expression.

**Sources:** Method: docs/methods/phase.md, section henyey_greenstein_phase (kind: definition).

### henyey_greenstein_sample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**More detail:** The result turns a uniform random number into an outgoing angle cosine with the requested forward bias.
The [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling) method solves the cumulative Henyey-Greenstein distribution.
It uses a first-order expansion for bias modulus below 0.001 to avoid cancellation near zero bias, and returns the backward and forward endpoints exactly for the two uniform endpoints.

**How it fits:** Use [`henyey_greenstein_phase`](#henyey_greenstein_phase) to evaluate the density; choose [`rayleigh_phase_sample`](#rayleigh_phase_sample) for the small-sphere angular model.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

**Sources:** Method: docs/methods/phase.md, section henyey_greenstein_sample (kind: derived).

### rayleigh_phase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**More detail:** The result is the angular density for unpolarized light in the dipole limit.
The [Rayleigh scattering](https://en.wikipedia.org/wiki/Rayleigh_scattering) method multiplies one plus cosine squared by three divided by sixteen pi.
It checks the cosine interval but takes no size or index, so the caller must decide whether the dipole model applies.

**How it fits:** Use [`rayleigh_phase_sample`](#rayleigh_phase_sample) to draw an angle from this density, or [`phase_function`](#phase_function) for the full sphere calculation.

**Inputs:**

- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the Rayleigh angular expression.

**Sources:** Method: docs/methods/phase.md, section rayleigh_phase (kind: definition).

### rayleigh_phase_sample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**More detail:** The result is an angle cosine drawn from the unpolarized dipole angular distribution.
The [inverse transform sampling](https://en.wikipedia.org/wiki/Inverse_transform_sampling) method solves its cubic cumulative equation using square and cube roots.
A rearranged expression avoids subtracting nearly equal roots near the middle, and the uniform input includes both endpoints.

**How it fits:** Use [`rayleigh_phase`](#rayleigh_phase) to evaluate this density, or [`henyey_greenstein_sample`](#henyey_greenstein_sample) for a model with adjustable forward bias.

**Inputs:**

- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

**Sources:** Method: docs/methods/phase.md, section rayleigh_phase_sample (kind: derived).

## Small-sphere estimates

### rayleigh_q_sca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**More detail:** The result estimates total scattering efficiency from the sphere dipole response.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) multiplies the squared modulus of the index response by size to the fourth power and eight thirds.
Both size and index modulus times size must be much smaller than one for the approximation; the implementation checks positive size but does not enforce those conditions.

**How it fits:** Use [`q_sca`](#q_sca) for the full Mie series, or combine with [`rayleigh_q_abs`](#rayleigh_q_abs) through [`rayleigh_q_ext`](#rayleigh_q_ext).

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the Rayleigh dipole expression.

**Sources:** Method: docs/methods/rayleigh.md, section rayleigh_q_sca (kind: textbook). Gap: small-sphere formula; the specs name no work for it, so there is no source to read.

### rayleigh_q_abs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**More detail:** The result estimates absorption efficiency from the sphere dipole response.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) multiplies the imaginary part of the index response by four times size.
The approximation needs both size and index modulus times size much smaller than one; a pole of the response or overflow gives `NoValue`.

**How it fits:** Use [`q_abs`](#q_abs) for the full Mie series, or [`rayleigh_q_ext`](#rayleigh_q_ext) to include small-sphere scattering.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the imaginary part of the Rayleigh dipole response.

**Sources:** Method: docs/methods/rayleigh.md, section rayleigh_q_abs (kind: textbook). Gap: small-sphere formula; the specs name no work for it, so there is no source to read.

### rayleigh_q_ext

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**More detail:** The result estimates beam removal as dipole scattering plus dipole absorption.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) adds the size-to-the-fourth scattering contribution and the size-linear absorption contribution from the same index response.
Small-size validity is the caller responsibility, and the result is checked for finiteness.

**How it fits:** Use [`rayleigh_q_sca`](#rayleigh_q_sca) and [`rayleigh_q_abs`](#rayleigh_q_abs) for the parts, or [`q_ext`](#q_ext) outside the small-sphere limit.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Adds the Rayleigh scattering and absorption expressions.

**Sources:** Method: docs/methods/rayleigh.md, section rayleigh_q_ext (kind: textbook). Gap: small-sphere formula; the specs name no work for it, so there is no source to read.

### rayleigh_q_back

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**More detail:** The result estimates backward efficiency with the same convention as the full-series backward result.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) multiplies the squared modulus of the index response by four times size to the fourth power.
It needs size and index modulus times size much smaller than one, although the function does not enforce that regime.

**How it fits:** Compare with [`rayleigh_q_sca`](#rayleigh_q_sca) for all directions, or use [`q_back`](#q_back) for the full Mie result.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Uses the backward Rayleigh dipole expression.

**Sources:** Method: docs/methods/rayleigh.md, section rayleigh_q_back (kind: textbook). Gap: small-sphere formula; the specs name no work for it, so there is no source to read.

### rayleigh_q_ext_second_order

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**More detail:** The result refines the leading small-sphere extinction estimate.
The [Rayleigh expansion](https://en.wikipedia.org/wiki/Rayleigh_scattering) adds a size-squared correction to the absorption response before including the dipole scattering contribution.
It remains a small-size approximation rather than an error estimate, and its validity is not checked automatically.

**How it fits:** Compare with [`rayleigh_q_ext`](#rayleigh_q_ext), or choose [`q_ext`](#q_ext) when the full series is needed.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

**Method:** Applies the second-order Rayleigh extinction expression.

**Sources:** Method: docs/methods/rayleigh.md, section rayleigh_q_ext_second_order (kind: textbook). Gap: small-sphere formula; the specs name no work for it, so there is no source to read.

## Large spheres with a small index difference

### anomalous_diffraction_q_ext

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**More detail:** The result estimates beam removal for a large sphere with a relative index close to one.
The [anomalous diffraction method](https://en.wikipedia.org/wiki/Anomalous_diffraction_theory) combines attenuation and the wave delay across the sphere in a complex expression.
The implementation switches to a Taylor series near zero to avoid cancellation, but does not check the physical approximation conditions.

**How it fits:** Use [`anomalous_diffraction_q_abs`](#anomalous_diffraction_q_abs) for the absorbed part, or [`q_ext`](#q_ext) for the full Mie series within its range.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

**Sources:** Method: docs/methods/efficiency.md, section anomalous_diffraction_q_ext (kind: textbook). van de Hulst, H. C. (1957), formula; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

### anomalous_diffraction_q_abs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**More detail:** The result estimates absorption for a large sphere whose relative index is close to one.
The [anomalous diffraction method](https://en.wikipedia.org/wiki/Anomalous_diffraction_theory) uses an attenuation argument of four times size times the imaginary index.
A Taylor series handles arguments near zero; positive size alone does not ensure that this approximation is physically suitable.

**How it fits:** Pair it with [`anomalous_diffraction_q_ext`](#anomalous_diffraction_q_ext), or use [`q_abs`](#q_abs) for the full Mie calculation within its range.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Evaluates the anomalous diffraction expression with a series near zero.

**Sources:** Method: docs/methods/efficiency.md, section anomalous_diffraction_q_abs (kind: textbook). van de Hulst, H. C. (1957), formula; locator: missing; not read. Gap: the specs name only a work that nobody read; the formula is not traced to a source that was read.

## Convert physical quantities

### size_parameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**More detail:** The result compares the sphere radius with the wavelength inside the surrounding medium.
The [size-parameter definition](https://en.wikipedia.org/wiki/Size_parameter) multiplies radius by two pi and medium index, then divides by vacuum wavelength.
The two lengths must share a unit; the output can lie outside the range accepted by the Mie functions.

**How it fits:** Pair it with [`relative_index`](#relative_index) before [`q_ext`](#q_ext); use [`radius_from_size_parameter`](#radius_from_size_parameter) to reverse the conversion.

**Inputs:**

- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless size parameter; the result is not restricted to the Mie input range.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

**Sources:** Method: docs/methods/physical.md, section size_parameter (kind: definition).

### relative_index

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**More detail:** The result expresses the particle optical index relative to its surroundings.
The [relative refractive index](https://en.wikipedia.org/wiki/Refractive_index) method divides both complex parts of the particle index by the positive real medium index.
It checks the particle index first, but does not cap the modulus of the divided result for a subsequent Mie call.

**How it fits:** Use it with [`size_parameter`](#size_parameter) before [`coefficients`](#coefficients) or another Mie result function.

**Inputs:**

- `m_particle`: dimensionless particle complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides each particle-index part by the real medium index.

**Sources:** Method: docs/methods/physical.md, section relative_index (kind: definition).

### cross_section

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**More detail:** The result expresses the light interaction as an effective area.
The [scattering cross-section definition](https://en.wikipedia.org/wiki/Scattering_cross_section) multiplies efficiency by pi times radius squared.
The function accepts only nonnegative efficiency, so a small negative absorption value from rounding must be resolved before conversion.

**How it fits:** Feed it an efficiency from [`q_ext`](#q_ext) or [`q_sca`](#q_sca); reverse the conversion with [`efficiency_from_cross_section`](#efficiency_from_cross_section).

**Inputs:**

- `q`: dimensionless efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Effective area in your length unit squared.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Multiplies efficiency by the circular outline area.

**Sources:** Method: docs/methods/physical.md, section cross_section (kind: definition).

### radius_from_size_parameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**More detail:** The result recovers the sphere radius in the same length unit as the vacuum wavelength.
The [size-parameter definition](https://en.wikipedia.org/wiki/Size_parameter) is rearranged to divide size times wavelength by two pi times the medium index.
Every input must be positive and finite, but size is not limited to the full Mie range.

**How it fits:** Use [`size_parameter`](#size_parameter) to check the reverse conversion, or [`wavelength_from_size_parameter`](#wavelength_from_size_parameter) when wavelength is unknown.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Radius in the wavelength length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the size-parameter definition for radius.

**Sources:** Method: docs/methods/physical.md, section radius_from_size_parameter (kind: definition).

### wavelength_from_size_parameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**More detail:** The result recovers the vacuum wavelength in the radius length unit.
The [size-parameter definition](https://en.wikipedia.org/wiki/Size_parameter) is rearranged to divide two pi times radius times medium index by size.
Positive finite inputs are required, and overflow of the computed wavelength gives `NoValue`.

**How it fits:** Use [`size_parameter`](#size_parameter) for the forward conversion, or [`radius_from_size_parameter`](#radius_from_size_parameter) when radius is unknown.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Vacuum wavelength in the radius length unit; no Mie size-range check is applied.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Inverts the size-parameter definition for wavelength.

**Sources:** Method: docs/methods/physical.md, section wavelength_from_size_parameter (kind: definition).

### efficiency_from_cross_section

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**More detail:** The result removes the geometric area scale from an effective cross section.
The [scattering cross-section definition](https://en.wikipedia.org/wiki/Scattering_cross_section) divides the supplied area by pi times radius squared.
The area must use the square of the radius unit, and overflow or division producing a nonfinite result gives `NoValue`.

**How it fits:** Use [`cross_section`](#cross_section) for the reverse conversion; compare the resulting efficiency with [`q_ext`](#q_ext) or [`q_sca`](#q_sca).

**Inputs:**

- `c`: cross section in the radius length unit squared; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Dimensionless efficiency.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides cross section by the circular outline area.

**Sources:** Method: docs/methods/physical.md, section efficiency_from_cross_section (kind: definition).

### mass_extinction_coefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**More detail:** The result measures beam-removal area per unit particle mass.
The [mass attenuation coefficient](https://en.wikipedia.org/wiki/Mass_attenuation_coefficient) method divides the sphere extinction area by its mass, giving three times efficiency divided by four times density times radius.
Consistent length and density units are required, and the calculation assumes one uniform sphere.

**How it fits:** Obtain the efficiency with [`q_ext`](#q_ext); use [`cross_section`](#cross_section) when area per particle is the desired result.

**Inputs:**

- `q_ext`: dimensionless extinction efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `density`: particle material mass per volume in units consistent with radius; finite and greater than 0.

**Result:** Area per mass; metres and kg/m^3 give m^2/kg.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

**Method:** Divides three times extinction efficiency by four times density and radius.

**Sources:** Method: docs/methods/physical.md, section mass_extinction_coefficient (kind: derived).

## Complex number methods

### Complex::new

**In plain words:** Builds a complex number from its two parts. Use it for a material that can absorb light.

**More detail:** The result holds the supplied real and imaginary parts as a single value.
The [Cartesian complex-number representation](https://en.wikipedia.org/wiki/Complex_number) stores the pair without arithmetic or rounding beyond the input representation.
No range check is applied here, so an index built this way still needs validation by the consuming calculation.

**How it fits:** Use [`Complex::real`](#complexreal) for a zero imaginary part, or [`Complex::is_finite`](#complexis_finite) to check both parts.

**Inputs:**

- `re`, `im`: real and imaginary parts in the same unit; any values are accepted.

**Result:** A complex number with the supplied parts.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Stores the two parts unchanged.

**Sources:** Method: docs/methods/complex.md, section complexnew (kind: definition).

### Complex::real

**In plain words:** Builds a complex number with no imaginary part. Use it for a material that does not absorb light.

**More detail:** The result represents a real value as a complex pair with zero imaginary part.
The [Cartesian complex-number representation](https://en.wikipedia.org/wiki/Complex_number) stores the supplied real part and an exact zero.
This constructor accepts nonfinite real values without a check.

**How it fits:** Use [`Complex::new`](#complexnew) when both parts are known, then [`relative_index`](#relative_index) to express a particle index relative to a medium.

**Inputs:**

- `re`: real part in your chosen unit; any value is accepted.

**Result:** A complex number with imaginary part zero.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Stores the real part and zero.

**Sources:** Method: docs/methods/complex.md, section complexreal (kind: definition).

### Complex::conj

**In plain words:** Reverses the sign of the imaginary part. Use it to combine wave amplitudes in intensity calculations.

**More detail:** The result reflects a complex value across the real axis.
The [complex conjugation](https://en.wikipedia.org/wiki/Complex_conjugate) method keeps the real part and negates the imaginary part.
For finite values this changes a sign without rounding the magnitude.

**How it fits:** Use it when forming amplitude products such as [`mueller_s33`](#mueller_s33); [`Complex::norm_sqr`](#complexnorm_sqr) gives the real product with the conjugate.

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.

**Result:** Complex conjugate in the input unit.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Negates the imaginary part.

**Sources:** Method: docs/methods/complex.md, section complexconj (kind: definition).

### Complex::norm_sqr

**In plain words:** Tells you the squared size of a complex number. Use it to get intensity from a wave amplitude.

**More detail:** The result is the squared distance of the complex value from zero.
The [squared-modulus formula](https://en.wikipedia.org/wiki/Absolute_value#Complex_numbers) adds the squares of the real and imaginary parts without taking a square root.
Squaring can overflow or underflow even when both input parts are finite.

**How it fits:** Use [`Complex::abs`](#complexabs) for a magnitude with safer intermediate scaling; squared moduli enter [`q_sca`](#q_sca).

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.

**Result:** Squared modulus in the input unit squared; large parts can overflow.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Adds the squares of the two parts.

**Sources:** Method: docs/methods/complex.md, section complexnorm_sqr (kind: definition).

### Complex::abs

**In plain words:** Tells you the size of a complex number. Use it to check how large an index or amplitude is.

**More detail:** The result is the distance of the complex value from zero.
The [hypotenuse method](https://en.wikipedia.org/wiki/Hypot) computes the length of the two-component vector without directly overflowing the component squares.
The final magnitude can still overflow when the true length exceeds the float range.

**How it fits:** Choose [`Complex::norm_sqr`](#complexnorm_sqr) when squared magnitude is needed; [`Float::hypot`](#floathypot) exposes the same real calculation.

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.

**Result:** Nonnegative modulus in the input unit.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Uses hypot to avoid overflow from squaring each part.

**Sources:** Method: docs/methods/complex.md, section complexabs (kind: definition).

### Complex::scale

**In plain words:** Changes the size of a complex number by a real factor. Use it to adjust both parts by the same amount.

**More detail:** The result multiplies a complex wave value by one real factor.
The [complex scalar multiplication](https://en.wikipedia.org/wiki/Complex_number#Multiplication_and_square) method multiplies both stored parts independently.
Each product rounds in the chosen type and can overflow without returning an error.

**How it fits:** Build the initial value with [`Complex::new`](#complexnew), and inspect the result with [`Complex::is_finite`](#complexis_finite) when range matters.

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.
- `s`: real multiplier; any value is accepted; units multiply with the input units.

**Result:** The scaled complex number.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Multiplies each part by the real factor.

**Sources:** Method: docs/methods/complex.md, section complexscale (kind: definition).

### Complex::is_finite

**In plain words:** Checks whether both parts are ordinary finite numbers. Use it before you accept a complex result.

**More detail:** The result reports whether both parts can represent ordinary finite numbers.
The [floating-point classification](https://en.wikipedia.org/wiki/IEEE_754#Comparison_predicates) method combines the finiteness tests of the two parts.
It accepts finite parts even when a later squared modulus would overflow.

**How it fits:** Use [`Float::is_finite`](#floatis_finite) for one real value, or [`Complex::abs`](#complexabs) to obtain the complex magnitude.

**Inputs:**

- `self`: a complex number; any component values are accepted; units depend on the value you represent.

**Result:** A Boolean: true only when both parts are finite.

**It fails when:** Never returns an error; reports false for a nonfinite part.

**Method:** Tests both components for finiteness.

**Sources:** Method: docs/methods/complex.md, section complexis_finite (kind: definition).

## Floating point methods

### Float::from_f64

**In plain words:** Converts a double-precision value to the number type in use. Use it to make a constant for either precision.

**More detail:** The result converts a value into the selected library float type.
The [round-to-nearest, ties-to-even method](https://en.wikipedia.org/wiki/IEEE_754#Rounding_rules) narrows to `f32`, while `f64` keeps the input value.
A finite value can become infinity or zero when the narrower range cannot represent it.

**How it fits:** Use [`Float::to_f64`](#floatto_f64) for the widening direction, or [`Float::is_finite`](#floatis_finite) to inspect the converted value.

**Inputs:**

- `v`: f64 value in any unit; any value is accepted.

**Result:** Value in the target type and input unit; conversion to f32 can round or overflow.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Rounds to nearest with ties to even for f32 and preserves f64.

### Float::to_f64

**In plain words:** Converts a value to double precision. Use it when an interface needs f64.

**More detail:** The result expresses the stored value in the wider supported float format.
The [floating-point conversion](https://en.wikipedia.org/wiki/Floating-point_arithmetic) method widens `f32` exactly or leaves `f64` unchanged.
It does not recover precision lost in earlier arithmetic.

**How it fits:** Use [`Float::from_f64`](#floatfrom_f64) to convert in the other direction, with possible rounding for `f32`.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** Exact f64 representation in the input unit for finite f32 and f64 values.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Widens f32 or preserves f64.

### Float::abs

**In plain words:** Removes the sign from a real number. Use it to compare a size with a limit.

**More detail:** The result is the nonnegative magnitude of a real value.
The [absolute-value method](https://en.wikipedia.org/wiki/Absolute_value) clears the sign bit without arithmetic rounding.
This turns negative zero into positive zero and leaves a NaN classified as NaN.

**How it fits:** Use [`Complex::abs`](#complexabs) for a complex value, or [`Float::is_nan`](#floatis_nan) to test an undefined value.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** Nonnegative magnitude in the input unit.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Clears the sign bit.

### Float::min

**In plain words:** Chooses the smaller of two numbers. Use it to set an upper bound on a value.

**More detail:** The result selects the smaller of two comparable values.
The [floating-point comparison](https://en.wikipedia.org/wiki/IEEE_754#Comparison_predicates) method returns the receiver only when it is strictly less than the other value.
An unordered comparison with NaN returns the other argument, so reversing the argument order can change the result.

**How it fits:** Use [`Float::max`](#floatmax) for the larger value, and [`Float::is_nan`](#floatis_nan) when NaN needs separate handling.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.
- `other`: any floating point value in the same unit.

**Result:** The smaller value; returns other when self is NaN, and returns NaN when other is NaN.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Compares self with other.

### Float::max

**In plain words:** Chooses the larger of two numbers. Use it to set a lower bound on a value.

**More detail:** The result selects the larger of two comparable values.
The [floating-point comparison](https://en.wikipedia.org/wiki/IEEE_754#Comparison_predicates) method returns the receiver only when it is strictly greater than the other value.
An unordered comparison with NaN returns the other argument, so reversing the argument order can change the result.

**How it fits:** Use [`Float::min`](#floatmin) for the smaller value, and [`Float::is_nan`](#floatis_nan) when NaN needs separate handling.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.
- `other`: any floating point value in the same unit.

**Result:** The larger value; returns other when self is NaN, and returns NaN when other is NaN.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Compares self with other.

### Float::sqrt

**In plain words:** Finds the nonnegative number whose square is the input. Use it to turn a squared size back into a size.

**More detail:** The result is the nonnegative value whose square equals the input, within floating-point rounding.
The [square-root method](https://en.wikipedia.org/wiki/Square_root) is delegated to `libm` in the input type.
Negative inputs give NaN through this direct numeric method rather than a library `Error`.

**How it fits:** Use [`Float::hypot`](#floathypot) for a two-component length without directly squaring the parts, or [`Float::cbrt`](#floatcbrt) for a cube root.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** Square root with square-root units; negative inputs give NaN.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm square root.

### Float::cbrt

**In plain words:** Finds the real number whose cube is the input. Use it when a size rule needs a cube root.

**More detail:** The result is a real value whose cube equals the input, within floating-point rounding.
The [cube-root method](https://en.wikipedia.org/wiki/Cube_root) is delegated to `libm` in the input type.
Negative inputs have negative real cube roots, so they do not need the domain rejection of a real square root.

**How it fits:** Compare with [`Float::sqrt`](#floatsqrt); the library uses cube roots in [`terms`](#terms) and [`rayleigh_phase_sample`](#rayleigh_phase_sample).

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** Cube root with cube-root units, including for negative inputs.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm cube root.

### Float::sin

**In plain words:** Finds the sine of an angle. Use it in a wave or direction calculation.

**More detail:** The result is the sine of an angle measured in radians.
The [trigonometric sine method](https://en.wikipedia.org/wiki/Trigonometric_functions) delegates to the matching `libm` function for the input type.
The float representation limits how accurately a very large input can specify an angle.

**How it fits:** Use [`Float::cos`](#floatcos) for the complementary angular component; both support the radial calculations behind [`coefficients`](#coefficients).

**Inputs:**

- `self`: angle in radians; any value is accepted; infinite angles give NaN.

**Result:** Dimensionless sine.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm sine.

### Float::cos

**In plain words:** Finds the cosine of an angle. Use it to turn an angle into the direction input for scattering.

**More detail:** The result is the cosine of an angle measured in radians.
The [trigonometric cosine method](https://en.wikipedia.org/wiki/Trigonometric_functions) delegates to the matching `libm` function for the input type.
The float representation limits how accurately a very large input can specify an angle.

**How it fits:** Use [`Float::sin`](#floatsin) for the other angular component, or pass an angle cosine as `mu` to [`amplitude_s1`](#amplitude_s1).

**Inputs:**

- `self`: angle in radians; any value is accepted; infinite angles give NaN.

**Result:** Dimensionless cosine.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm cosine.

### Float::hypot

**In plain words:** Finds a distance from two perpendicular components. Use it to find the size of a complex number without squaring large parts directly.

**More detail:** The result is the length of a vector with the two supplied components.
The [hypotenuse method](https://en.wikipedia.org/wiki/Hypot) delegates to `libm` without directly overflowing or underflowing the component squares.
The final distance can still exceed the representable range.

**How it fits:** Use [`Complex::abs`](#complexabs) for the same operation on a complex pair; use [`Float::sqrt`](#floatsqrt) when you already have a safe squared value.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.
- `other`: second component in the same unit; any value is accepted.

**Result:** Nonnegative distance in the input unit.

**It fails when:** No input validation or Error return; nonfinite inputs or overflow can give nonfinite values.

**Method:** Calls the libm hypot function.

### Float::is_nan

**In plain words:** Checks whether a number represents an undefined value. Use it when you need to identify NaN.

**More detail:** The result identifies the special floating-point value used for undefined numeric results.
The [NaN classification](https://en.wikipedia.org/wiki/NaN) method examines the float representation without a tolerance comparison.
Infinity is not NaN, so this test alone does not establish finiteness.

**How it fits:** Use [`Float::is_finite`](#floatis_finite) to reject both infinity and NaN, or [`Complex::is_finite`](#complexis_finite) for two parts.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** A Boolean: true for NaN.

**It fails when:** Never returns an error; returns a Boolean.

**Method:** Tests the floating point representation.

### Float::is_finite

**In plain words:** Checks whether a number is finite. Use it to reject infinite or undefined results.

**More detail:** The result distinguishes ordinary finite numbers from infinity and NaN.
The [floating-point classification](https://en.wikipedia.org/wiki/IEEE_754#Comparison_predicates) method examines the input representation.
Zero and underflowed values that remain finite pass this test; it does not check the physical input range.

**How it fits:** Use [`Float::is_nan`](#floatis_nan) to distinguish NaN from infinity, or [`Complex::is_finite`](#complexis_finite) for a complex value.

**Inputs:**

- `self`: a floating point value; any value is accepted; units follow your quantity.

**Result:** A Boolean: false for infinity and NaN.

**It fails when:** Never returns an error; returns a Boolean.

**Method:** Tests the floating point representation.

## Batch functions

### rayleigh_q_sca_batch

**In plain words:** Calculates small-sphere scattering for a list of particles.

**More detail:** Each output lane holds the small-sphere efficiency for light redirected, or its scalar input error.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) applies the same dipole formula to each paired size and index.
Small-sphere validity remains the caller responsibility, and a length mismatch returns before any output is written.

**How it fits:** Use [`rayleigh_q_sca`](#rayleigh_q_sca) for one particle, or [`batch_kernel`](#batch_kernel) to identify the batch calculation path.

**Languages:** Rust only. **Inputs:** Equal length slices `xs`, `m`, and `out`, in `f32` or `f64`. Uses the scalar input rules of `rayleigh_q_sca`. **Result:** The scalar bits or error per lane. Empty batches succeed. Lane errors do not stop other lanes. **It fails when:** Lengths differ. Checks `m` before `out`. Returns `BatchError::LengthMismatch` with the name, expected length, and actual length; writes nothing. **Method:** Scalar calls in groups of at most 64 on the stack, with no allocation.

### rayleigh_q_abs_batch

**In plain words:** Calculates small-sphere absorption for a list of particles.

**More detail:** Each output lane holds the small-sphere efficiency for light absorbed, or its scalar input error.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) applies the same dipole formula to each paired size and index.
Small-sphere validity remains the caller responsibility, and a length mismatch returns before any output is written.

**How it fits:** Use [`rayleigh_q_abs`](#rayleigh_q_abs) for one particle, or [`batch_kernel`](#batch_kernel) to identify the batch calculation path.

**Languages:** Rust only. **Inputs:** Equal length slices `xs`, `m`, and `out`, in `f32` or `f64`. Uses the scalar input rules of `rayleigh_q_abs`. **Result:** The scalar bits or error per lane. Empty batches succeed. Lane errors do not stop other lanes. **It fails when:** Lengths differ. Checks `m` before `out`. Returns `BatchError::LengthMismatch` with the name, expected length, and actual length; writes nothing. **Method:** Scalar calls in groups of at most 64 on the stack, with no allocation.

### rayleigh_q_ext_batch

**In plain words:** Calculates small-sphere extinction for a list of particles.

**More detail:** Each output lane holds the small-sphere efficiency for light removed from the beam, or its scalar input error.
The [Rayleigh method](https://en.wikipedia.org/wiki/Rayleigh_scattering) applies the same dipole formula to each paired size and index.
Small-sphere validity remains the caller responsibility, and a length mismatch returns before any output is written.

**How it fits:** Use [`rayleigh_q_ext`](#rayleigh_q_ext) for one particle, or [`batch_kernel`](#batch_kernel) to identify the batch calculation path.

**Languages:** Rust only. **Inputs:** Equal length slices `xs`, `m`, and `out`, in `f32` or `f64`. Uses the scalar input rules of `rayleigh_q_ext`. **Result:** The scalar bits or error per lane. Empty batches succeed. Lane errors do not stop other lanes. **It fails when:** Lengths differ. Checks `m` before `out`. Returns `BatchError::LengthMismatch` with the name, expected length, and actual length; writes nothing. **Method:** Scalar calls in groups of at most 64 on the stack, with no allocation.

### batch_kernel

**In plain words:** Tells you which batch calculation method is in use.

**More detail:** The result names the active implementation of the batch operations.
The default [scalar computation](https://en.wikipedia.org/wiki/Scalar_processor) path handles each particle separately; an optional SIMD build can select a vector implementation.
This reports the selected path rather than an accuracy estimate or a particle count.

**How it fits:** Read it alongside [`rayleigh_q_sca_batch`](#rayleigh_q_sca_batch) or [`rayleigh_q_ext_batch`](#rayleigh_q_ext_batch) when identifying the batch execution path.

**Languages:** Rust only. **Inputs:** None. **Result:** The string `"scalar"`. **It fails when:** It cannot fail. **Method:** Returns the name of the scalar backend.

## Numbers with an uncertainty (Rust)

| Measured form | Plain function | Units |
|---|---|---|
| [`forward_amplitude_u`](#forward_amplitude_u) | `forward_amplitude` | dimensionless |
| [`back_amplitude_u`](#back_amplitude_u) | `back_amplitude` | dimensionless |
| [`q_ext_optical_theorem_u`](#q_ext_optical_theorem_u) | `q_ext_optical_theorem` | dimensionless |
| [`amplitude_s1_u`](#amplitude_s1_u) | `amplitude_s1` | dimensionless |
| [`amplitude_s2_u`](#amplitude_s2_u) | `amplitude_s2` | dimensionless |
| [`asymmetry_u`](#asymmetry_u) | `asymmetry` | dimensionless |
| [`q_pr_u`](#q_pr_u) | `q_pr` | dimensionless |
| [`q_back_u`](#q_back_u) | `q_back` | dimensionless |
| [`lidar_ratio_u`](#lidar_ratio_u) | `lidar_ratio` | dimensionless |
| [`mean_q_ext_u`](#mean_q_ext_u) | `mean_q_ext` | dimensionless |
| [`mean_q_sca_u`](#mean_q_sca_u) | `mean_q_sca` | dimensionless |
| [`mean_q_abs_u`](#mean_q_abs_u) | `mean_q_abs` | dimensionless |
| [`q_ext_u`](#q_ext_u) | `q_ext` | dimensionless |
| [`q_sca_u`](#q_sca_u) | `q_sca` | dimensionless |
| [`q_abs_u`](#q_abs_u) | `q_abs` | dimensionless |
| [`single_scattering_albedo_u`](#single_scattering_albedo_u) | `single_scattering_albedo` | dimensionless |
| [`mueller_s11_u`](#mueller_s11_u) | `mueller_s11` | dimensionless |
| [`mueller_s12_u`](#mueller_s12_u) | `mueller_s12` | dimensionless |
| [`mueller_s33_u`](#mueller_s33_u) | `mueller_s33` | dimensionless |
| [`mueller_s34_u`](#mueller_s34_u) | `mueller_s34` | dimensionless |
| [`phase_function_u`](#phase_function_u) | `phase_function` | dimensionless |
| [`linear_polarization_u`](#linear_polarization_u) | `linear_polarization` | dimensionless |


The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries: they are the types of the crate `ricemath-core` (alias `num_core`, module `measured`), and `ricemath_mie::uncertain` exports them again. A `Measured` value of another ricemath library goes into a `_u` function with no conversion. `Measured::from_fraction` is available through the exported `Fraction`.

Each function below takes a measured number for each real input, in the order of its plain function. A measured number is a value and a standard deviation. The value of the result has the same bits as the plain result. A standard deviation of 0 means an exact input. The warning `near_limit` names an input whose value plus or minus 2 standard deviations leaves its range; the result is still complete. These functions have no corner and no jump.

Excel XLL: each of these functions has a form with the ending `_U` (for example `MIE.SIZE_PARAMETER_U`). Each real input is followed by its standard deviation. The result is a row with value, std_dev and note; `MIE.RELATIVE_INDEX_U` gives two rows. See [Excel XLL](../excel-xll.md).

**Which functions take measured numbers**

Read the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md) first.

Each function in this table has an uncertain form with the ending `_u`. The warning `near_limit` appears when an input, plus or minus 2 standard deviations, leaves the range in the second column. No function in this table has a corner or a jump: the result is always complete, and no output is unavailable. Every other function in this document takes plain numbers only.

| Function | Uncertain form | Limits that give a `near_limit` warning | Jump where an output is unavailable |
|---|---|---|---|
| `anomalous_diffraction_q_ext` | [`anomalous_diffraction_q_ext_u`](#anomalous_diffraction_q_ext_u) | x > 0; index m inside its range | None |
| `anomalous_diffraction_q_abs` | [`anomalous_diffraction_q_abs_u`](#anomalous_diffraction_q_abs_u) | x > 0; index m inside its range | None |
| `henyey_greenstein_phase` | [`henyey_greenstein_phase_u`](#henyey_greenstein_phase_u) | -1 < g < 1; -1 <= mu <= 1 | None |
| `henyey_greenstein_sample` | [`henyey_greenstein_sample_u`](#henyey_greenstein_sample_u) | -1 < g < 1; 0 <= u <= 1 | None |
| `rayleigh_phase` | [`rayleigh_phase_u`](#rayleigh_phase_u) | -1 <= mu <= 1 | None |
| `rayleigh_phase_sample` | [`rayleigh_phase_sample_u`](#rayleigh_phase_sample_u) | 0 <= u <= 1 | None |
| `size_parameter` | [`size_parameter_u`](#size_parameter_u) | radius, wavelength and n_medium > 0 | None |
| `relative_index` | [`relative_index_u`](#relative_index_u) | the index of the particle inside its range; n_medium > 0 | None (the result has a real and an imaginary part) |
| `cross_section` | [`cross_section_u`](#cross_section_u) | q >= 0; radius > 0 | None |
| `radius_from_size_parameter` | [`radius_from_size_parameter_u`](#radius_from_size_parameter_u) | x, wavelength and n_medium > 0 | None |
| `wavelength_from_size_parameter` | [`wavelength_from_size_parameter_u`](#wavelength_from_size_parameter_u) | x, radius and n_medium > 0 | None |
| `efficiency_from_cross_section` | [`efficiency_from_cross_section_u`](#efficiency_from_cross_section_u) | c >= 0; radius > 0 | None |
| `mass_extinction_coefficient` | [`mass_extinction_coefficient_u`](#mass_extinction_coefficient_u) | q_ext >= 0; radius and density > 0 | None |
| `rayleigh_q_sca` | [`rayleigh_q_sca_u`](#rayleigh_q_sca_u) | x > 0; index m inside its range | None |
| `rayleigh_q_abs` | [`rayleigh_q_abs_u`](#rayleigh_q_abs_u) | x > 0; index m inside its range | None |
| `rayleigh_q_ext` | [`rayleigh_q_ext_u`](#rayleigh_q_ext_u) | x > 0; index m inside its range | None |
| `rayleigh_q_back` | [`rayleigh_q_back_u`](#rayleigh_q_back_u) | x > 0; index m inside its range | None |
| `rayleigh_q_ext_second_order` | [`rayleigh_q_ext_second_order_u`](#rayleigh_q_ext_second_order_u) | x > 0; index m inside its range | None |

### size_parameter_u

**In plain words:** Gives the size parameter and its standard deviation from a measured radius, wavelength and medium index.

**More detail:** The value is the plain `size_parameter` result. The standard deviation comes from the exact partial derivatives of the formula.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`size_parameter`](#size_parameter) when the inputs are measured.

**Inputs:**

- `radius`: measured radius; finite and greater than 0.
- `wavelength`: measured vacuum wavelength in the same unit; finite and greater than 0.
- `n_medium`: measured dimensionless index; finite and greater than 0.

**Result:** The size parameter with its standard deviation and an optional `near_limit` warning.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as size_parameter; see its sources.

### size_parameter_propagate

**In plain words:** Gives the same result as `size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`size_parameter_u`](#size_parameter_u) for independent inputs.

**Inputs:**

- `values`: radius, wavelength and medium index, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of three numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as size_parameter; see its sources.

### relative_index_u

**In plain words:** Gives the relative refractive index and its standard deviations from a measured particle index and medium index.

**More detail:** The inputs are the real part, the imaginary part and the medium index. The result has a real part and an imaginary part, each with a standard deviation.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`relative_index`](#relative_index) when the inputs are measured.

**Inputs:**

- `m_re`: measured real part of the particle index; at least 0.
- `m_im`: measured imaginary part; at least 0.
- `n_medium`: measured medium index; finite and greater than 0.

**Result:** A real part and an imaginary part, each with a standard deviation and an optional `near_limit` warning.

**It fails when:** A standard deviation is not valid, or the plain call fails.

**Method:** Divides each part by the medium index and uses the exact derivatives.

**Sources:** Same method as relative_index; see its sources.

### relative_index_propagate

**In plain words:** Gives the same result as `relative_index_u` from arrays, with an optional correlation matrix, and also the gradients.

**More detail:** It returns the real part and the imaginary part, each with its gradient of three numbers.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`relative_index_u`](#relative_index_u).

**Inputs:**

- `values`: real part, imaginary part and medium index.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** Two outputs with their gradients.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as relative_index; see its sources.

### rayleigh_phase_u

**In plain words:** Gives the Rayleigh phase density and its standard deviation from a measured scattering cosine.

**More detail:** The value is the plain result. The standard deviation uses the exact derivative `3 mu / (8 pi)`.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`rayleigh_phase`](#rayleigh_phase) when the cosine is measured.

**Inputs:**

- `mu`: measured scattering cosine; from -1 to 1.

**Result:** The density with its standard deviation. The warning `near_limit` names `mu` when it may leave the range.

**It fails when:** The standard deviation is not valid, or the plain call fails.

**Method:** Multiplies the exact derivative by the standard deviation.

**Sources:** Same method as rayleigh_phase; see its sources.

### rayleigh_phase_propagate

**In plain words:** Gives the same result as `rayleigh_phase_u` from arrays, and also the gradient.

**More detail:** One input, so the correlation matrix has one entry, 1.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** See [`rayleigh_phase_u`](#rayleigh_phase_u).

**Inputs:**

- `values`: the cosine in an array of one.
- `std_devs`: its standard deviation in an array of one.
- `correlation`: none, or the matrix with one entry, 1.

**Result:** The output with its standard deviation and the gradient of one number.

**It fails when:** The standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Multiplies the exact derivative by the standard deviation.

**Sources:** Same method as rayleigh_phase; see its sources.

### henyey_greenstein_phase_u

**In plain words:** Gives the Henyey-Greenstein phase density and its standard deviation from a measured mean cosine and scattering cosine.

**More detail:** The value is the plain result. The standard deviation uses the exact derivatives with respect to `g` and `mu`.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`henyey_greenstein_phase`](#henyey_greenstein_phase) when the inputs are measured.

**Inputs:**

- `g`: measured mean cosine; greater than -1 and less than 1.
- `mu`: measured scattering cosine; from -1 to 1.

**Result:** The density with its standard deviation. The warning `near_limit` names the first input that may leave its range.

**It fails when:** A standard deviation is not valid, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as henyey_greenstein_phase; see its sources.

### henyey_greenstein_phase_propagate

**In plain words:** Gives the same result as `henyey_greenstein_phase_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the derivative with respect to `g` and to `mu`, also when an input is exact.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** See [`henyey_greenstein_phase_u`](#henyey_greenstein_phase_u).

**Inputs:**

- `values`: `g` and `mu`.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of two numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as henyey_greenstein_phase; see its sources.

### henyey_greenstein_sample_u

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured mean cosine and a measured uniform number.

**More detail:** The value is the plain result. The standard deviation uses the exact derivatives with respect to `g` and `u`.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`henyey_greenstein_sample`](#henyey_greenstein_sample) when the inputs are measured.

**Inputs:**

- `g`: measured mean cosine; greater than -1 and less than 1.
- `u`: measured uniform number; from 0 to 1.

**Result:** The cosine with its standard deviation. The warning `near_limit` names the first input that may leave its range.

**It fails when:** A standard deviation is not valid, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as henyey_greenstein_sample; see its sources.

### henyey_greenstein_sample_propagate

**In plain words:** Gives the same result as `henyey_greenstein_sample_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the derivative with respect to `g` and to `u`, also when an input is exact.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** See [`henyey_greenstein_sample_u`](#henyey_greenstein_sample_u).

**Inputs:**

- `values`: `g` and `u`.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of two numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as henyey_greenstein_sample; see its sources.

### rayleigh_phase_sample_u

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured uniform number.

**More detail:** The value is the plain result. The standard deviation uses the implicit derivative `8 / (3 (1 + mu^2))` of the equation that the sample solves.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`rayleigh_phase_sample`](#rayleigh_phase_sample) when the uniform number is measured.

**Inputs:**

- `u`: measured uniform number; from 0 to 1.

**Result:** The cosine with its standard deviation. The warning `near_limit` names `u` when it may leave the range.

**It fails when:** The standard deviation is not valid, or the plain call fails.

**Method:** Multiplies the implicit derivative by the standard deviation.

**Sources:** Same method as rayleigh_phase_sample; see its sources.

### rayleigh_phase_sample_propagate

**In plain words:** Gives the same result as `rayleigh_phase_sample_u` from arrays, and also the gradient.

**More detail:** One input, so the correlation matrix has one entry, 1.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** See [`rayleigh_phase_sample_u`](#rayleigh_phase_sample_u).

**Inputs:**

- `values`: the uniform number in an array of one.
- `std_devs`: its standard deviation in an array of one.
- `correlation`: none, or the matrix with one entry, 1.

**Result:** The output with its standard deviation and the gradient of one number.

**It fails when:** The standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Multiplies the implicit derivative by the standard deviation.

**Sources:** Same method as rayleigh_phase_sample; see its sources.

### anomalous_diffraction_q_ext_u

**In plain words:** Gives the result of `anomalous_diffraction_q_ext` with its standard deviation from measured `x`, `m.re` and `m.im`.

**More detail:** The value is the plain result. The standard deviation comes from the exact partial derivatives of the closed form. The division seams of the closed form have a value step of 0, so no output is unavailable. A `near_limit` warning shows when an input is within 2 standard deviations of its range.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`anomalous_diffraction_q_ext`](#anomalous_diffraction_q_ext) when the inputs are measured.

**Inputs:**

- `x`: measured size parameter; finite and greater than 0.
- `m_re`: measured real part of the relative index; at least 0.
- `m_im`: measured imaginary part of the relative index; at least 0.

**Result:** The efficiency with its standard deviation and an optional `near_limit` warning.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as anomalous_diffraction_q_ext; see its sources. Gap: same as anomalous_diffraction_q_ext, which is in the gap list.

### anomalous_diffraction_q_ext_propagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`anomalous_diffraction_q_ext_u`](#anomalous_diffraction_q_ext_u) for independent inputs.

**Inputs:**

- `values`: `x`, `m.re` and `m.im`, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of three numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as anomalous_diffraction_q_ext; see its sources. Gap: same as anomalous_diffraction_q_ext, which is in the gap list.

### anomalous_diffraction_q_abs_u

**In plain words:** Gives the result of `anomalous_diffraction_q_abs` with its standard deviation from measured `x`, `m.re` and `m.im`.

**More detail:** The value is the plain result. The standard deviation comes from the exact partial derivatives of the closed form. The division seams of the closed form have a value step of 0, so no output is unavailable. A `near_limit` warning shows when an input is within 2 standard deviations of its range.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`anomalous_diffraction_q_abs`](#anomalous_diffraction_q_abs) when the inputs are measured.

**Inputs:**

- `x`: measured size parameter; finite and greater than 0.
- `m_re`: measured real part of the relative index; at least 0.
- `m_im`: measured imaginary part of the relative index; at least 0.

**Result:** The efficiency with its standard deviation and an optional `near_limit` warning.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as anomalous_diffraction_q_abs; see its sources. Gap: same as anomalous_diffraction_q_abs, which is in the gap list.

### anomalous_diffraction_q_abs_propagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`anomalous_diffraction_q_abs_u`](#anomalous_diffraction_q_abs_u) for independent inputs.

**Inputs:**

- `values`: `x`, `m.re` and `m.im`, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of three numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as anomalous_diffraction_q_abs; see its sources. Gap: same as anomalous_diffraction_q_abs, which is in the gap list.

### cross_section_u

**In plain words:** Gives a cross section and its standard deviation from measured inputs.

**More detail:** The value is the plain `cross_section` result. The standard deviation comes from the exact partial derivatives of the formula. A warning when q or radius is within 2 standard deviations of 0.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`cross_section`](#cross_section) when the inputs are measured.

**Inputs:**

- `q`: measured; efficiency; finite and at least 0.
- `radius`: measured; measured radius; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as cross_section; see its sources.

### cross_section_propagate

**In plain words:** Gives the same result as `cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`cross_section_u`](#cross_section_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 2 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as cross_section; see its sources.

### radius_from_size_parameter_u

**In plain words:** Gives a radius and its standard deviation from measured inputs.

**More detail:** The value is the plain `radius_from_size_parameter` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that is within 2 standard deviations of 0.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`radius_from_size_parameter`](#radius_from_size_parameter) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `wavelength`: measured; vacuum wavelength; finite and greater than 0.
- `n_medium`: measured; medium index; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as radius_from_size_parameter; see its sources.

### radius_from_size_parameter_propagate

**In plain words:** Gives the same result as `radius_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`radius_from_size_parameter_u`](#radius_from_size_parameter_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as radius_from_size_parameter; see its sources.

### wavelength_from_size_parameter_u

**In plain words:** Gives a vacuum wavelength and its standard deviation from measured inputs.

**More detail:** The value is the plain `wavelength_from_size_parameter` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that is within 2 standard deviations of 0.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`wavelength_from_size_parameter`](#wavelength_from_size_parameter) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `radius`: measured; radius; finite and greater than 0.
- `n_medium`: measured; medium index; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as wavelength_from_size_parameter; see its sources.

### wavelength_from_size_parameter_propagate

**In plain words:** Gives the same result as `wavelength_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`wavelength_from_size_parameter_u`](#wavelength_from_size_parameter_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as wavelength_from_size_parameter; see its sources.

### efficiency_from_cross_section_u

**In plain words:** Gives an efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `efficiency_from_cross_section` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that is within 2 standard deviations of 0.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`efficiency_from_cross_section`](#efficiency_from_cross_section) when the inputs are measured.

**Inputs:**

- `c`: measured; cross section; finite and at least 0.
- `radius`: measured; radius; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as efficiency_from_cross_section; see its sources.

### efficiency_from_cross_section_propagate

**In plain words:** Gives the same result as `efficiency_from_cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`efficiency_from_cross_section_u`](#efficiency_from_cross_section_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 2 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as efficiency_from_cross_section; see its sources.

### mass_extinction_coefficient_u

**In plain words:** Gives a mass extinction coefficient and its standard deviation from measured inputs.

**More detail:** The value is the plain `mass_extinction_coefficient` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that is within 2 standard deviations of 0.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`mass_extinction_coefficient`](#mass_extinction_coefficient) when the inputs are measured.

**Inputs:**

- `q_ext`: measured; extinction efficiency; finite and at least 0.
- `radius`: measured; radius; finite and greater than 0.
- `density`: measured; particle density; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as mass_extinction_coefficient; see its sources.

### mass_extinction_coefficient_propagate

**In plain words:** Gives the same result as `mass_extinction_coefficient_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`mass_extinction_coefficient_u`](#mass_extinction_coefficient_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as mass_extinction_coefficient; see its sources.

### rayleigh_q_sca_u

**In plain words:** Gives the scattering efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_sca` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`rayleigh_q_sca`](#rayleigh_q_sca) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as rayleigh_q_sca; see its sources. Gap: same as rayleigh_q_sca, which is in the gap list.

### rayleigh_q_sca_propagate

**In plain words:** Gives the same result as `rayleigh_q_sca_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_sca_u`](#rayleigh_q_sca_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as rayleigh_q_sca; see its sources. Gap: same as rayleigh_q_sca, which is in the gap list.

### rayleigh_q_abs_u

**In plain words:** Gives the absorption efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_abs` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`rayleigh_q_abs`](#rayleigh_q_abs) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as rayleigh_q_abs; see its sources. Gap: same as rayleigh_q_abs, which is in the gap list.

### rayleigh_q_abs_propagate

**In plain words:** Gives the same result as `rayleigh_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_abs_u`](#rayleigh_q_abs_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as rayleigh_q_abs; see its sources. Gap: same as rayleigh_q_abs, which is in the gap list.

### rayleigh_q_ext_u

**In plain words:** Gives the extinction efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_ext` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`rayleigh_q_ext`](#rayleigh_q_ext) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as rayleigh_q_ext; see its sources. Gap: same as rayleigh_q_ext, which is in the gap list.

### rayleigh_q_ext_propagate

**In plain words:** Gives the same result as `rayleigh_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_ext_u`](#rayleigh_q_ext_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as rayleigh_q_ext; see its sources. Gap: same as rayleigh_q_ext, which is in the gap list.

### rayleigh_q_back_u

**In plain words:** Gives the backscattering efficiency and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_back` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`rayleigh_q_back`](#rayleigh_q_back) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as rayleigh_q_back; see its sources. Gap: same as rayleigh_q_back, which is in the gap list.

### rayleigh_q_back_propagate

**In plain words:** Gives the same result as `rayleigh_q_back_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_back_u`](#rayleigh_q_back_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as rayleigh_q_back; see its sources. Gap: same as rayleigh_q_back, which is in the gap list.

### rayleigh_q_ext_second_order_u

**In plain words:** Gives the extinction efficiency with the second-order term and its standard deviation from measured inputs.

**More detail:** The value is the plain `rayleigh_q_ext_second_order` result. The standard deviation comes from the exact partial derivatives of the formula. The warning `near_limit` names the input that leaves its range, also the modulus of the index above 1000. The two corners where the complex division changes its form give the same value and slope on both sides, so no output is unavailable.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`rayleigh_q_ext_second_order`](#rayleigh_q_ext_second_order) when the inputs are measured.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

**Method:** Adds the squares of each partial derivative times each standard deviation.

**Sources:** Same method as rayleigh_q_ext_second_order; see its sources. Gap: same as rayleigh_q_ext_second_order, which is in the gap list.

### rayleigh_q_ext_second_order_propagate

**In plain words:** Gives the same result as `rayleigh_q_ext_second_order_u` from arrays, with an optional correlation matrix, and also the gradient.

**More detail:** The gradient holds the partial derivative of every input, also of an exact input.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it when inputs are linked; see [`rayleigh_q_ext_second_order_u`](#rayleigh_q_ext_second_order_u) for independent inputs.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

**Method:** Uses the sum over i and j of the gradient, the standard deviations and the correlation.

**Sources:** Same method as rayleigh_q_ext_second_order; see its sources. Gap: same as rayleigh_q_ext_second_order, which is in the gap list.



### forward_amplitude_u

**In plain words:** Gives `forward_amplitude` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`forward_amplitude`](#forward_amplitude) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** An array of the real and imaginary components with their standard deviations, in that order; their covariance is not returned. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section forward_amplitude_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### back_amplitude_u

**In plain words:** Gives `back_amplitude` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`back_amplitude`](#back_amplitude) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** An array of the real and imaginary components with their standard deviations, in that order; their covariance is not returned. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section back_amplitude_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_ext_optical_theorem_u

**In plain words:** Gives `q_ext_optical_theorem` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`q_ext_optical_theorem`](#q_ext_optical_theorem) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section q_ext_optical_theorem_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### amplitude_s1_u

**In plain words:** Gives `amplitude_s1` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`amplitude_s1`](#amplitude_s1) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** An array of the real and imaginary components with their standard deviations, in that order; their covariance is not returned. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section amplitude_s1_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### amplitude_s2_u

**In plain words:** Gives `amplitude_s2` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`amplitude_s2`](#amplitude_s2) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** An array of the real and imaginary components with their standard deviations, in that order; their covariance is not returned. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section amplitude_s2_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### asymmetry_u

**In plain words:** Gives `asymmetry` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`asymmetry`](#asymmetry) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section asymmetry_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_pr_u

**In plain words:** Gives `q_pr` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`q_pr`](#q_pr) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section q_pr_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_back_u

**In plain words:** Gives `q_back` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`q_back`](#q_back) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section q_back_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### lidar_ratio_u

**In plain words:** Gives `lidar_ratio` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`lidar_ratio`](#lidar_ratio) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section lidar_ratio_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mean_q_ext_u

**In plain words:** Gives `mean_q_ext` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`mean_q_ext`](#q_ext) when the physical inputs are measured independently.

**Inputs:** Equal nonempty slices of measured size nodes and number weights, measured `m_re` and `m_im`, real scratch with twice the node count, and complex workspace sized for perturbed nodes. All values and deviations are dimensionless `f64`. The index measurements are shared by all nodes.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Differentiate normalized area weights analytically in the weights and use checked slopes for nodes and the shared index. Combine independent contributions with the hypotenuse operation. Exact inputs are not varied; correlations and quadrature error are excluded.

**Sources:** Method: docs/methods/uncertain-rest-2.md, section mean_q_ext_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mean_q_sca_u

**In plain words:** Gives `mean_q_sca` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`mean_q_sca`](#q_ext) when the physical inputs are measured independently.

**Inputs:** Equal nonempty slices of measured size nodes and number weights, measured `m_re` and `m_im`, real scratch with twice the node count, and complex workspace sized for perturbed nodes. All values and deviations are dimensionless `f64`. The index measurements are shared by all nodes.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Differentiate normalized area weights analytically in the weights and use checked slopes for nodes and the shared index. Combine independent contributions with the hypotenuse operation. Exact inputs are not varied; correlations and quadrature error are excluded.

**Sources:** Method: docs/methods/uncertain-rest-2.md, section mean_q_sca_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mean_q_abs_u

**In plain words:** Gives `mean_q_abs` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`mean_q_abs`](#q_ext) when the physical inputs are measured independently.

**Inputs:** Equal nonempty slices of measured size nodes and number weights, measured `m_re` and `m_im`, real scratch with twice the node count, and complex workspace sized for perturbed nodes. All values and deviations are dimensionless `f64`. The index measurements are shared by all nodes.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Differentiate normalized area weights analytically in the weights and use checked slopes for nodes and the shared index. Combine independent contributions with the hypotenuse operation. Exact inputs are not varied; correlations and quadrature error are excluded.

**Sources:** Method: docs/methods/uncertain-rest-2.md, section mean_q_abs_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_ext_u

**In plain words:** Gives `q_ext` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`q_ext`](#q_ext) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section q_ext_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_sca_u

**In plain words:** Gives `q_sca` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`q_sca`](#q_sca) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section q_sca_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### q_abs_u

**In plain words:** Gives `q_abs` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`q_abs`](#q_abs) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section q_abs_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### single_scattering_albedo_u

**In plain words:** Gives `single_scattering_albedo` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`single_scattering_albedo`](#single_scattering_albedo) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section single_scattering_albedo_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mueller_s11_u

**In plain words:** Gives `mueller_s11` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`mueller_s11`](#mueller_s11) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section mueller_s11_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mueller_s12_u

**In plain words:** Gives `mueller_s12` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`mueller_s12`](#mueller_s12) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section mueller_s12_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mueller_s33_u

**In plain words:** Gives `mueller_s33` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`mueller_s33`](#mueller_s33) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section mueller_s33_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### mueller_s34_u

**In plain words:** Gives `mueller_s34` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`mueller_s34`](#mueller_s34) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section mueller_s34_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### phase_function_u

**In plain words:** Gives `phase_function` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`phase_function`](#phase_function) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section phase_function_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

### linear_polarization_u

**In plain words:** Gives `linear_polarization` and its standard deviation from independent measured inputs.

**More detail:** The value keeps the bits of the plain result and the uncertainty uses checked numerical slopes.
See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).

**How it fits:** Use it in place of [`linear_polarization`](#linear_polarization) when the physical inputs are measured independently.

**Inputs:** Measured `x`, `m_re`, `m_im`, and `mu`; all dimensionless, in `f64`, plus a caller work slice sized for the perturbed size parameters.

**Result:** The plain dimensionless value with its standard deviation. A near-limit warning identifies an input whose two-standard-deviation interval leaves the domain.

**It fails when:** The plain call fails or no consistent finite slope is found. Too little work space at a perturbed size can also make the slope unavailable.

**Method:** Combine independent slope contributions with the hypotenuse operation; exact inputs are not varied.

**Sources:** Method: docs/methods/uncertain-rest.md, section linear_polarization_u (kind: derived).

**Precision:** The value is bit-identical to the plain `f64` result; differences and uncertainty accumulation use `f64`.

**Languages:** Rust only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
