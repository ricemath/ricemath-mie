# ricemath-mie for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-mie/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-mie/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-mie/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-mie/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

Call the C library of ricemath-mie from GnuCOBOL 3 or later with `CALL STATIC`. Copybooks are in `cobol/copy/`.

## Build

```
cobc -x -free -fstatic-call -I cobol/copy -o fog cobol/example/fog.cob -Ltarget/release -lricemath_mie_capi
```

## Plain usage

Pass numbers `BY VALUE`, results and the error detail `BY REFERENCE`. A call returns a status: 0 is good.

A call that is not good gives a non-zero status. `DET-FIELD` names the input. The program goes on.
The full example is `cobol/example/fog.cob`. Each function has its own section below.

## Examples

The program `cobol/example/functions.cob` calls one function of each group. Build it as in the Build section, with `cobol/example/functions.cob` in place of `fog.cob`. The output is the same on each run.

**Conversions:** `size_parameter` and `radius_from_size_parameter`.

```cobol
CALL STATIC "rm_mie_size_parameter" USING BY VALUE RADIUS BY VALUE WAVELENGTH
    BY VALUE N-MEDIUM BY REFERENCE X BY REFERENCE DET RETURNING RC
```

**Efficiencies:** `q_sca` and `cross_section`.

```cobol
CALL STATIC "rm_mie_q_sca" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK-BUF BY VALUE WORK-LEN BY REFERENCE Q-SCA
    BY REFERENCE DET RETURNING RC
```

**Angles:** `amplitude_s1` and `phase_function`.

```cobol
CALL STATIC "rm_mie_phase_function" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY VALUE MU BY REFERENCE WORK-BUF BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Simple phase models:** `henyey_greenstein_phase` and `rayleigh_phase`.

```cobol
CALL STATIC "rm_mie_henyey_greenstein_phase" USING BY VALUE G BY VALUE MU
    BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

Output of the program, with a radius of 5, a wavelength of 0.55, a medium index of 1, a particle index of 1.33 and mu 0.5:

```
size parameter   57.1198
radius back    5.0000
q_sca    2.1532
cross section  169.1174
s1 real part -  0.9551
phase function    0.0128
henyey-greenstein    0.0577
rayleigh phase    0.0746
```

## Functions

The functions follow the order of the [function reference](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/functions.md). The names of the C library have the prefix `rm_mie_`. The page names each function by its short name. This page has the functions of the double-precision C library; add `_f32` to the C name for the single-precision form, with `COMP-1` in place of `COMP-2`. The `_u` and `_propagate` sections are the measured-input forms; they come after the plain sections, in the section that has the -U entries.

### terms

**In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

**Call:**

```cobol
CALL STATIC "rm_mie_terms" USING BY VALUE X BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `out`: `PIC 9(18) COMP-5`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` element count. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** The size parameter breaks its limit above.

### work_len

**In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

**Call:**

```cobol
CALL STATIC "rm_mie_work_len" USING BY VALUE X BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `out`: `PIC 9(18) COMP-5`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.

**Result:** A `usize` count of complex elements, twice `terms(x)`. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** The size parameter breaks its limit above.

### coefficients

**In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

**Call:**

```cobol
CALL STATIC "rm_mie_coefficients" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE A BY VALUE A-LEN BY REFERENCE B BY VALUE B-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `a`: table of `COMP-2` pairs, by reference.
- `a_len`: `PIC 9(18) COMP-5`, by value.
- `b`: table of `COMP-2` pairs, by reference.
- `b_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `PIC 9(18) COMP-5`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `a`, `b`: writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each slice; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### internal_coefficients

**In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

**Call:**

```cobol
CALL STATIC "rm_mie_internal_coefficients" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE A BY VALUE A-LEN BY REFERENCE B BY VALUE B-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `a`: table of `COMP-2` pairs, by reference.
- `a_len`: `PIC 9(18) COMP-5`, by value.
- `b`: table of `COMP-2` pairs, by reference.
- `b_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `PIC 9(18) COMP-5`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `c`, `d`: writable slices of dimensionless complex output values; each needs at least `terms(x)` elements.

**Result:** The number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow.

### q_ext

**In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

**Call:**

```cobol
CALL STATIC "rm_mie_q_ext" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### q_sca

**In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

**Call:**

```cobol
CALL STATIC "rm_mie_q_sca" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless scattering efficiency. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### q_abs

**In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

**Call:**

```cobol
CALL STATIC "rm_mie_q_abs" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### q_back

**In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

**Call:**

```cobol
CALL STATIC "rm_mie_q_back" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### q_pr

**In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

**Call:**

```cobol
CALL STATIC "rm_mie_q_pr" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM BY REFERENCE WORK
    BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless radiation pressure efficiency. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### asymmetry

**In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

**Call:**

```cobol
CALL STATIC "rm_mie_asymmetry" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless mean cosine of the scattering angle. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined.

### lidar_ratio

**In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

**Call:**

```cobol
CALL STATIC "rm_mie_lidar_ratio" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Extinction cross section divided by the backward cross section per steradian, in sr. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined.

### single_scattering_albedo

**In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

**Call:**

```cobol
CALL STATIC "rm_mie_single_scattering_albedo" USING BY VALUE X BY VALUE M-RE
    BY VALUE M-IM BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined.

### mean_q_ext

**In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:**

```cobol
CALL STATIC "rm_mie_mean_q_ext" USING BY REFERENCE XS BY VALUE XS-LEN
    BY REFERENCE WEIGHTS BY VALUE WEIGHTS-LEN BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `xs`: table of `COMP-2` values, by reference.
- `xs_len`: `PIC 9(18) COMP-5`, by value.
- `weights`: table of `COMP-2` values, by reference.
- `weights_len`: `PIC 9(18) COMP-5`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

### mean_q_sca

**In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:**

```cobol
CALL STATIC "rm_mie_mean_q_sca" USING BY REFERENCE XS BY VALUE XS-LEN
    BY REFERENCE WEIGHTS BY VALUE WEIGHTS-LEN BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `xs`: table of `COMP-2` values, by reference.
- `xs_len`: `PIC 9(18) COMP-5`, by value.
- `weights`: table of `COMP-2` values, by reference.
- `weights_len`: `PIC 9(18) COMP-5`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

### mean_q_abs

**In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

**Call:**

```cobol
CALL STATIC "rm_mie_mean_q_abs" USING BY REFERENCE XS BY VALUE XS-LEN
    BY REFERENCE WEIGHTS BY VALUE WEIGHTS-LEN BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `xs`: table of `COMP-2` values, by reference.
- `xs_len`: `PIC 9(18) COMP-5`, by value.
- `weights`: table of `COMP-2` values, by reference.
- `weights_len`: `PIC 9(18) COMP-5`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `xs`: nonempty slice of dimensionless size parameters; each must be finite and meet the `x` limit of [2^-20, 1e4].
- `weights`: slice with the same length as `xs`; finite nonnegative weights in any one common unit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable complex temporary values; at least `work_len(max(xs))` elements.

**Result:** Dimensionless efficiency weighted by both the supplied weights and particle outline areas. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error.

### amplitude_s1

**In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

**Call:**

```cobol
CALL STATIC "rm_mie_amplitude_s1" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY VALUE MU BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `mu`: `COMP-2`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: a `COMP-2` pair, real part then imaginary part (copybook `RMCOMPLEX`), by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### amplitude_s2

**In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

**Call:**

```cobol
CALL STATIC "rm_mie_amplitude_s2" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY VALUE MU BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `mu`: `COMP-2`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: a `COMP-2` pair, real part then imaginary part (copybook `RMCOMPLEX`), by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** A dimensionless complex amplitude. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### forward_amplitude

**In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

**Call:**

```cobol
CALL STATIC "rm_mie_forward_amplitude" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: a `COMP-2` pair, real part then imaginary part (copybook `RMCOMPLEX`), by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### back_amplitude

**In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

**Call:**

```cobol
CALL STATIC "rm_mie_back_amplitude" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: a `COMP-2` pair, real part then imaginary part (copybook `RMCOMPLEX`), by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless complex S1 amplitude; backward S2 has the opposite sign. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### q_ext_optical_theorem

**In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

**Call:**

```cobol
CALL STATIC "rm_mie_q_ext_optical_theorem" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless extinction efficiency. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### mueller_s11

**In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

**Call:**

```cobol
CALL STATIC "rm_mie_mueller_s11" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY VALUE MU BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `mu`: `COMP-2`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S11 intensity element. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### mueller_s12

**In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

**Call:**

```cobol
CALL STATIC "rm_mie_mueller_s12" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY VALUE MU BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `mu`: `COMP-2`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### mueller_s33

**In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

**Call:**

```cobol
CALL STATIC "rm_mie_mueller_s33" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY VALUE MU BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `mu`: `COMP-2`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S33 element. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### mueller_s34

**In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

**Call:**

```cobol
CALL STATIC "rm_mie_mueller_s34" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY VALUE MU BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `mu`: `COMP-2`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### phase_function

**In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

**Call:**

```cobol
CALL STATIC "rm_mie_phase_function" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY VALUE MU BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `mu`: `COMP-2`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined.

### linear_polarization

**In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

**Call:**

```cobol
CALL STATIC "rm_mie_linear_polarization" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY VALUE MU BY REFERENCE WORK BY VALUE WORK-LEN BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `mu`: `COMP-2`, by value.
- `work`: table of `COMP-2` pairs, by reference.
- `work_len`: `PIC 9(18) COMP-5`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite, from `2^-20` to `1e4`, inclusive.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.
- `work`: writable slice of complex temporary values; at least `work_len(x)` elements; initial values do not matter.

**Result:** Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined.

### henyey_greenstein_phase

**In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

**Call:**

```cobol
CALL STATIC "rm_mie_henyey_greenstein_phase" USING BY VALUE G BY VALUE MU
    BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `g`: `COMP-2`, by value.
- `mu`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### henyey_greenstein_sample

**In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

**Call:**

```cobol
CALL STATIC "rm_mie_henyey_greenstein_sample" USING BY VALUE G BY VALUE U
    BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `g`: `COMP-2`, by value.
- `u`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `g`: dimensionless forward bias; finite and strictly between -1 and 1.
- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### rayleigh_phase

**In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_phase" USING BY VALUE MU BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `mu`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `mu`: dimensionless cosine of the scattering angle; finite, from -1 to 1, inclusive.

**Result:** Phase function in sr^-1, with integral 1 over all directions. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### rayleigh_phase_sample

**In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_phase_sample" USING BY VALUE U BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `u`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `u`: dimensionless uniform sample; finite, from 0 to 1, inclusive.

**Result:** Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### rayleigh_q_sca

**In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_sca" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless scattering efficiency. Small-size validity is not checked. No work slice is needed. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### rayleigh_q_abs

**In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_abs" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless absorption efficiency. Small-size validity is not checked. No work slice is needed. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### rayleigh_q_ext

**In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_ext" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless extinction efficiency. Small-size validity is not checked. No work slice is needed. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### rayleigh_q_back

**In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_back" USING BY VALUE X BY VALUE M-RE BY VALUE M-IM
    BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### rayleigh_q_ext_second_order

**In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_ext_second_order" USING BY VALUE X BY VALUE M-RE
    BY VALUE M-IM BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value.

### anomalous_diffraction_q_ext

**In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

**Call:**

```cobol
CALL STATIC "rm_mie_anomalous_diffraction_q_ext" USING BY VALUE X BY VALUE M-RE
    BY VALUE M-IM BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### anomalous_diffraction_q_abs

**In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

**Call:**

```cobol
CALL STATIC "rm_mie_anomalous_diffraction_q_abs" USING BY VALUE X BY VALUE M-RE
    BY VALUE M-IM BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `m`: dimensionless relative complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.

**Result:** Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### size_parameter

**In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

**Call:**

```cobol
CALL STATIC "rm_mie_size_parameter" USING BY VALUE RADIUS BY VALUE WAVELENGTH
    BY VALUE N-MEDIUM BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `radius`: `COMP-2`, by value.
- `wavelength`: `COMP-2`, by value.
- `n_medium`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless size parameter; the result is not restricted to the Mie input range. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### relative_index

**In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

**Call:**

```cobol
CALL STATIC "rm_mie_relative_index" USING BY VALUE M-RE BY VALUE M-IM BY VALUE N-MEDIUM
    BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `m`: two `COMP-2` items `M-RE` and `M-IM`, by value.
- `n_medium`: `COMP-2`, by value.
- `out`: a `COMP-2` pair, real part then imaginary part (copybook `RMCOMPLEX`), by reference; written only when the status is 0.

**Inputs:**

- `m_particle`: dimensionless particle complex index; finite nonnegative parts, with modulus greater than 0 and at most 1000.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### cross_section

**In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

**Call:**

```cobol
CALL STATIC "rm_mie_cross_section" USING BY VALUE Q BY VALUE RADIUS BY REFERENCE OUT
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `q`: `COMP-2`, by value.
- `radius`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `q`: dimensionless efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Effective area in your length unit squared. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### radius_from_size_parameter

**In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

**Call:**

```cobol
CALL STATIC "rm_mie_radius_from_size_parameter" USING BY VALUE X BY VALUE WAVELENGTH
    BY VALUE N-MEDIUM BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `wavelength`: `COMP-2`, by value.
- `n_medium`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `wavelength`: vacuum wavelength in the same length unit as radius; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Radius in the wavelength length unit; no Mie size-range check is applied. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### wavelength_from_size_parameter

**In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

**Call:**

```cobol
CALL STATIC "rm_mie_wavelength_from_size_parameter" USING BY VALUE X BY VALUE RADIUS
    BY VALUE N-MEDIUM BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `x`: `COMP-2`, by value.
- `radius`: `COMP-2`, by value.
- `n_medium`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `x`: dimensionless size parameter; finite and greater than 0; no upper input limit.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `n_medium`: dimensionless real index of the surrounding medium; finite and greater than 0.

**Result:** Vacuum wavelength in the radius length unit; no Mie size-range check is applied. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### efficiency_from_cross_section

**In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

**Call:**

```cobol
CALL STATIC "rm_mie_efficiency_from_cross_section" USING BY VALUE C BY VALUE RADIUS
    BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `c`: `COMP-2`, by value.
- `radius`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `c`: cross section in the radius length unit squared; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.

**Result:** Dimensionless efficiency. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

### mass_extinction_coefficient

**In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

**Call:**

```cobol
CALL STATIC "rm_mie_mass_extinction_coefficient" USING BY VALUE Q-EXT BY VALUE RADIUS
    BY VALUE DENSITY BY REFERENCE OUT BY REFERENCE DET RETURNING RC
```

**Types:**

- `q_ext`: `COMP-2`, by value.
- `radius`: `COMP-2`, by value.
- `density`: `COMP-2`, by value.
- `out`: `COMP-2`, by reference; written only when the status is 0.

**Inputs:**

- `q_ext`: dimensionless extinction efficiency; finite and at least 0.
- `radius`: particle radius in your chosen length unit; finite and greater than 0.
- `density`: particle material mass per volume in units consistent with radius; finite and greater than 0.

**Result:** Area per mass; metres and kg/m^3 give m^2/kg. The call returns a status; 0 is good. A rejected input gives a non-zero status and `DET-FIELD` names it.

**It fails when:** An input breaks a limit above, or an intermediate value or result is not finite.

## Uncertainty

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is optional. Copy `RMUNCERT.cpy` to get the -U entries, one for each function that has
a measured form (for example `RM-SIZE-PARAMETER-U` for `rm_mie_size_parameter_propagate`). libcob limits a dynamic CALL name to 31 characters, so for a longer C name use `CALL STATIC` with the literal and compile with `cobc -fstatic-call`.
The plain calls do not change: same signatures, same status codes, same result bits.

Plain call and call with uncertainty, side by side:

```cobol
*> plain call
CALL STATIC "rm_mie_size_parameter" USING BY VALUE RADIUS BY VALUE WAVELENGTH
    BY VALUE N-MEDIUM BY REFERENCE X BY REFERENCE DET RETURNING RC

*> call with uncertainty: measured inputs in the same order, arrays by reference
CALL RM-SIZE-PARAMETER-U USING RMU-V(1) RMU-S(1) BY VALUE NO-PTR
    BY REFERENCE RMU-OUT-V(1) RMU-OUT-S(1) RMU-OUT-NOTE(1) RMU-GRAD(1) DET
    RETURNING RC
```

`RMU-V` holds the values, `RMU-S` the standard deviations (0 means exact). The correlation is a row-major
n by n array by reference, or `NO-PTR BY VALUE` for independent inputs. `RMU-GRAD` holds one row for each
output and one column for each input. Outputs are written only when the status is 0.
A bad standard deviation gives status 6 and the field name `std_dev`.

### Notes

Always read the note after status 0: a warning keeps a valid result. The note is `kind + 256 * input`.
`RMU-NOTE-KIND` is 1 for near a limit or a corner and 2 for an unavailable output (value and
standard deviation are NaN). `RMU-NOTE-INPUT` is the one-based input. Call `rm_mie_note_text` with the
note, set the address of `RMU-NOTE-TEXT` to the returned pointer and read up to the first `LOW-VALUE`.
The example `cobol/example/uncertain.cob` shows this, and `cobol/test/uncertainty.cob` checks it.

### size_parameter_u

**In plain words:** Gives the size parameter and its standard deviation from a measured radius, wavelength and medium index.

**Call:**

```cobol
CALL RM-SIZE-PARAMETER-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `radius`: measured radius; finite and greater than 0.
- `wavelength`: measured vacuum wavelength in the same unit; finite and greater than 0.
- `n_medium`: measured dimensionless index; finite and greater than 0.

**Result:** The size parameter with its standard deviation and an optional `near_limit` warning. The C name is `rm_mie_size_parameter_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### size_parameter_propagate

**In plain words:** Gives the same result as `size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_size_parameter_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: radius, wavelength and medium index, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of three numbers. The C name is `rm_mie_size_parameter_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### relative_index_u

**In plain words:** Gives the relative refractive index and its standard deviations from a measured particle index and medium index.

**Call:**

```cobol
CALL RM-RELATIVE-INDEX-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `m_re`: measured real part of the particle index; at least 0.
- `m_im`: measured imaginary part; at least 0.
- `n_medium`: measured medium index; finite and greater than 0.

**Result:** A real part and an imaginary part, each with a standard deviation and an optional `near_limit` warning. The C name is `rm_mie_relative_index_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is not valid, or the plain call fails.

### relative_index_propagate

**In plain words:** Gives the same result as `relative_index_u` from arrays, with an optional correlation matrix, and also the gradients.

**Call:**

```cobol
CALL STATIC "rm_mie_relative_index_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: real part, imaginary part and medium index.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** Two outputs with their gradients. The C name is `rm_mie_relative_index_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### rayleigh_phase_u

**In plain words:** Gives the Rayleigh phase density and its standard deviation from a measured scattering cosine.

**Call:**

```cobol
CALL RM-RAYLEIGH-PHASE-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `mu`: measured scattering cosine; from -1 to 1.

**Result:** The density with its standard deviation. The warning `near_limit` names `mu` when it may leave the range. The C name is `rm_mie_rayleigh_phase_propagate`. Read the note after status 0.

**It fails when:** The standard deviation is not valid, or the plain call fails.

### rayleigh_phase_propagate

**In plain words:** Gives the same result as `rayleigh_phase_u` from arrays, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_phase_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the cosine in an array of one.
- `std_devs`: its standard deviation in an array of one.
- `correlation`: none, or the matrix with one entry, 1.

**Result:** The output with its standard deviation and the gradient of one number. The C name is `rm_mie_rayleigh_phase_propagate`. Read the note after status 0.

**It fails when:** The standard deviation or the matrix is not valid, or the plain call fails.

### henyey_greenstein_phase_u

**In plain words:** Gives the Henyey-Greenstein phase density and its standard deviation from a measured mean cosine and scattering cosine.

**Call:**

```cobol
CALL RM-HENYEY-GREENSTEIN-PHASE-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `g`: measured mean cosine; greater than -1 and less than 1.
- `mu`: measured scattering cosine; from -1 to 1.

**Result:** The density with its standard deviation. The warning `near_limit` names the first input that may leave its range. The C name is `rm_mie_henyey_greenstein_phase_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is not valid, or the plain call fails.

### henyey_greenstein_phase_propagate

**In plain words:** Gives the same result as `henyey_greenstein_phase_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_henyey_greenstein_phase_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: `g` and `mu`.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of two numbers. The C name is `rm_mie_henyey_greenstein_phase_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### henyey_greenstein_sample_u

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured mean cosine and a measured uniform number.

**Call:**

```cobol
CALL RM-HENYEY-GREENSTEIN-SAMPLE-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `g`: measured mean cosine; greater than -1 and less than 1.
- `u`: measured uniform number; from 0 to 1.

**Result:** The cosine with its standard deviation. The warning `near_limit` names the first input that may leave its range. The C name is `rm_mie_henyey_greenstein_sample_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is not valid, or the plain call fails.

### henyey_greenstein_sample_propagate

**In plain words:** Gives the same result as `henyey_greenstein_sample_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_henyey_greenstein_sample_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: `g` and `u`.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of two numbers. The C name is `rm_mie_henyey_greenstein_sample_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### rayleigh_phase_sample_u

**In plain words:** Gives a sampled scattering cosine and its standard deviation from a measured uniform number.

**Call:**

```cobol
CALL RM-RAYLEIGH-PHASE-SAMPLE-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `u`: measured uniform number; from 0 to 1.

**Result:** The cosine with its standard deviation. The warning `near_limit` names `u` when it may leave the range. The C name is `rm_mie_rayleigh_phase_sample_propagate`. Read the note after status 0.

**It fails when:** The standard deviation is not valid, or the plain call fails.

### rayleigh_phase_sample_propagate

**In plain words:** Gives the same result as `rayleigh_phase_sample_u` from arrays, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_phase_sample_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the uniform number in an array of one.
- `std_devs`: its standard deviation in an array of one.
- `correlation`: none, or the matrix with one entry, 1.

**Result:** The output with its standard deviation and the gradient of one number. The C name is `rm_mie_rayleigh_phase_sample_propagate`. Read the note after status 0.

**It fails when:** The standard deviation or the matrix is not valid, or the plain call fails.

### anomalous_diffraction_q_ext_u

**In plain words:** Gives the result of `anomalous_diffraction_q_ext` with its standard deviation from measured `x`, `m.re` and `m.im`.

**Call:**

```cobol
CALL RM-ANOMALOUS-DIFFRACTION-Q-EXT-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `x`: measured size parameter; finite and greater than 0.
- `m_re`: measured real part of the relative index; at least 0.
- `m_im`: measured imaginary part of the relative index; at least 0.

**Result:** The efficiency with its standard deviation and an optional `near_limit` warning. The C name is `rm_mie_anomalous_diffraction_q_ext_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### anomalous_diffraction_q_ext_propagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_anomalous_diffraction_q_ext_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: `x`, `m.re` and `m.im`, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of three numbers. The C name is `rm_mie_anomalous_diffraction_q_ext_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### anomalous_diffraction_q_abs_u

**In plain words:** Gives the result of `anomalous_diffraction_q_abs` with its standard deviation from measured `x`, `m.re` and `m.im`.

**Call:**

```cobol
CALL RM-ANOMALOUS-DIFFRACTION-Q-ABS-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `x`: measured size parameter; finite and greater than 0.
- `m_re`: measured real part of the relative index; at least 0.
- `m_im`: measured imaginary part of the relative index; at least 0.

**Result:** The efficiency with its standard deviation and an optional `near_limit` warning. The C name is `rm_mie_anomalous_diffraction_q_abs_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### anomalous_diffraction_q_abs_propagate

**In plain words:** Gives the same result as `anomalous_diffraction_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_anomalous_diffraction_q_abs_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: `x`, `m.re` and `m.im`, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of three numbers. The C name is `rm_mie_anomalous_diffraction_q_abs_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### cross_section_u

**In plain words:** Gives a cross section and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-CROSS-SECTION-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `q`: measured; efficiency; finite and at least 0.
- `radius`: measured; measured radius; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_cross_section_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### cross_section_propagate

**In plain words:** Gives the same result as `cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_cross_section_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 2 numbers. The C name is `rm_mie_cross_section_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### radius_from_size_parameter_u

**In plain words:** Gives a radius and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-RADIUS-FROM-SIZE-PARAMETER-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `wavelength`: measured; vacuum wavelength; finite and greater than 0.
- `n_medium`: measured; medium index; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_radius_from_size_parameter_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### radius_from_size_parameter_propagate

**In plain words:** Gives the same result as `radius_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_radius_from_size_parameter_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers. The C name is `rm_mie_radius_from_size_parameter_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### wavelength_from_size_parameter_u

**In plain words:** Gives a vacuum wavelength and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-WAVELENGTH-FROM-SIZE-PARAMETER-U USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `radius`: measured; radius; finite and greater than 0.
- `n_medium`: measured; medium index; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_wavelength_from_size_parameter_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### wavelength_from_size_parameter_propagate

**In plain words:** Gives the same result as `wavelength_from_size_parameter_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_wavelength_from_size_parameter_propagate" USING
    BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1)
    BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1)
    BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers. The C name is `rm_mie_wavelength_from_size_parameter_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### efficiency_from_cross_section_u

**In plain words:** Gives an efficiency and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-EFFICIENCY-FROM-CROSS-SECTION-U USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `c`: measured; cross section; finite and at least 0.
- `radius`: measured; radius; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_efficiency_from_cross_section_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### efficiency_from_cross_section_propagate

**In plain words:** Gives the same result as `efficiency_from_cross_section_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_efficiency_from_cross_section_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 2 numbers. The C name is `rm_mie_efficiency_from_cross_section_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### mass_extinction_coefficient_u

**In plain words:** Gives a mass extinction coefficient and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-MASS-EXTINCTION-COEFFICIENT-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `q_ext`: measured; extinction efficiency; finite and at least 0.
- `radius`: measured; radius; finite and greater than 0.
- `density`: measured; particle density; finite and greater than 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_mass_extinction_coefficient_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### mass_extinction_coefficient_propagate

**In plain words:** Gives the same result as `mass_extinction_coefficient_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_mass_extinction_coefficient_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers. The C name is `rm_mie_mass_extinction_coefficient_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### rayleigh_q_sca_u

**In plain words:** Gives the scattering efficiency and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-RAYLEIGH-Q-SCA-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_rayleigh_q_sca_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### rayleigh_q_sca_propagate

**In plain words:** Gives the same result as `rayleigh_q_sca_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_sca_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers. The C name is `rm_mie_rayleigh_q_sca_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### rayleigh_q_abs_u

**In plain words:** Gives the absorption efficiency and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-RAYLEIGH-Q-ABS-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_rayleigh_q_abs_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### rayleigh_q_abs_propagate

**In plain words:** Gives the same result as `rayleigh_q_abs_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_abs_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers. The C name is `rm_mie_rayleigh_q_abs_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### rayleigh_q_ext_u

**In plain words:** Gives the extinction efficiency and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-RAYLEIGH-Q-EXT-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_rayleigh_q_ext_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### rayleigh_q_ext_propagate

**In plain words:** Gives the same result as `rayleigh_q_ext_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_ext_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers. The C name is `rm_mie_rayleigh_q_ext_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### rayleigh_q_back_u

**In plain words:** Gives the backscattering efficiency and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-RAYLEIGH-Q-BACK-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_rayleigh_q_back_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### rayleigh_q_back_propagate

**In plain words:** Gives the same result as `rayleigh_q_back_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_back_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers. The C name is `rm_mie_rayleigh_q_back_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

### rayleigh_q_ext_second_order_u

**In plain words:** Gives the extinction efficiency with the second-order term and its standard deviation from measured inputs.

**Call:**

```cobol
CALL RM-RAYLEIGH-Q-EXT-SECOND-ORDER-U USING BY REFERENCE RMU-V(1) BY REFERENCE RMU-S(1)
    BY VALUE NO-PTR BY REFERENCE RMU-OUT-V(1) BY REFERENCE RMU-OUT-S(1)
    BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1) BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `x`: measured; size parameter; finite and greater than 0.
- `m_re`: measured; real part of the index; finite and at least 0.
- `m_im`: measured; imaginary part of the index; finite and at least 0.

**Result:** The value with its standard deviation and an optional `near_limit` warning. No input has a jump where an output is unavailable. The C name is `rm_mie_rayleigh_q_ext_second_order_propagate`. Read the note after status 0.

**It fails when:** A standard deviation is negative, infinite or NaN, or the plain call fails.

### rayleigh_q_ext_second_order_propagate

**In plain words:** Gives the same result as `rayleigh_q_ext_second_order_u` from arrays, with an optional correlation matrix, and also the gradient.

**Call:**

```cobol
CALL STATIC "rm_mie_rayleigh_q_ext_second_order_propagate" USING BY REFERENCE RMU-V(1)
    BY REFERENCE RMU-S(1) BY REFERENCE RMU-R(1) BY REFERENCE RMU-OUT-V(1)
    BY REFERENCE RMU-OUT-S(1) BY REFERENCE RMU-OUT-NOTE(1) BY REFERENCE RMU-GRAD(1)
    BY REFERENCE DET RETURNING RC
```

**Types:**

- `values`, `std_devs`: tables of `COMP-2` (`RMU-V`, `RMU-S` of copybook `RMUNCERT`), by reference.
- `correlation`: a row-major `COMP-2` table (`RMU-R`) by reference, or `BY VALUE NO-PTR` for independent inputs.
- `RMU-OUT-V`, `RMU-OUT-S`, `RMU-OUT-NOTE`, `RMU-GRAD`: the value, the standard deviation, the note and the gradient; written only when the status is 0.

**Inputs:**

- `values`: the inputs, as in the plain call.
- `std_devs`: one standard deviation for each value; at least 0.
- `correlation`: none, or a symmetric matrix with a diagonal of 1 that is positive semidefinite.

**Result:** The output with its standard deviation and the gradient of 3 numbers. The C name is `rm_mie_rayleigh_q_ext_second_order_propagate`. Read the note after status 0.

**It fails when:** A standard deviation or the matrix is not valid, or the plain call fails.

## Functions that this language does not have

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite

## Number types

The existing plain and single precision calls remain available. The new C forms
ending in `_f32`, `_ratio` or `_i64` have no additional binding here when the plain
function is already bound: the forms of this language come with its own task.
The integer and ratio forms require that language's own input and result types.


## Release notes

- 0.1.2: every function has a section on this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
