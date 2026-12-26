# Math::RiceMath::Mie, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

This library calculates what happens when light meets a round particle.
It tells you how much light changes direction and how much the particle takes in.
It also tells you which directions the light travels after it meets the particle.
Scientists and engineers use these results to study drops, dust, and small beads.
For example, you can estimate how a glass bead changes the light in a sensor.
The model treats each particle as a sphere made of one material.
The light arrives as a flat wave in a surrounding material that does not take in light.

The Perl module is `Math::RiceMath::Mie`. It calls the C library of this project through `FFI::Platypus`. It has no formulas of its own, so every result has the same bits as the Rust library.

## Install

Install `FFI::Platypus` version 2.00 or later. The module needs no C compiler and no XS code.

Install a prebuilt C library from the [release downloads](https://github.com/ricemath/ricemath-mie/releases). Set `RICEMATH_MIE_LIB` to its file path. You can also install the C library on your system and configure the library search path.

Install the Perl module from [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Mie):

```sh
cpanm Math::RiceMath::Mie
```

To build the C library from source, use a checkout:

```sh
git clone https://github.com/ricemath/ricemath-mie
cd ricemath-mie
cargo build --release -p ricemath-mie-capi
perl -Iperl/lib perl/examples/example.pl
```

The module loads `target/release/libricemath_mie_capi.so` (`.dylib` on macOS) relative to the checkout. It runs on Linux and macOS. A missing library dies with `Math::RiceMath::Mie::Error::LibraryNotFound`.
- Import names with `use Math::RiceMath::Mie qw(q_ext terms);`. All names in `@EXPORT_OK` can be imported.

## Quick start

This program gets results for a water droplet (radius 0.5 and vacuum wavelength 0.55 micrometres, medium index 1, particle index 1.33). At the end it causes an error on purpose and catches it with `eval`. Its printed output follows the marker line.

```perl
#!/usr/bin/perl
# Water droplet: lengths are in micrometres, like the C and Python examples.
use strict;
use warnings;
use Math::RiceMath::Mie qw(
    size_parameter relative_index work_len q_ext q_sca q_abs
    asymmetry cross_section phase_function amplitude_s1 q_ext_f32
);

my ( $radius, $wavelength, $n_medium ) = ( 0.5, 0.55, 1.0 );
my $x = size_parameter( $radius, $wavelength, $n_medium );
printf "size_parameter = %.15g\n", $x;
my $m = relative_index( 1.33, $n_medium );
printf "relative_index = %.15g %.15g\n", $m->{re}, $m->{im};
printf "work_len = %d\n", work_len($x);
my $ext = q_ext( $x, $m );
printf "q_ext = %.15g\n",         $ext;
printf "q_sca = %.15g\n",         q_sca( $x, $m );
printf "q_abs = %.15g\n",         q_abs( $x, $m );
printf "asymmetry = %.15g\n",     asymmetry( $x, $m );
printf "cross_section = %.15g\n", cross_section( $ext, $radius );

for my $mu ( -1, 0, 1 ) {
    printf "phase_function(%d) = %.15g\n", $mu, phase_function( $x, $m, $mu );
}
my $s1 = amplitude_s1( $x, $m, 1.0 );
printf "amplitude_s1(1) = %.15g %.15g\n", $s1->{re}, $s1->{im};
printf "q_ext_f32 = %.6g\n", q_ext_f32( $x, $m );

my $ok    = eval { q_ext( 2e4, $m ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Mie::Error::InvalidInput') ) {
    printf "q_ext(2e4) = %d %d %s %s\n", $error->status, $error->kind, $error->kind_name,
        $error->field;
}
else {
    print "q_ext(2e4) did not fail as expected\n";
}
```

<!-- expected output of perl/examples/example.pl -->
```text
size_parameter = 5.71198664289053
relative_index = 1.33 0
work_len = 46
q_ext = 3.92639210421455
q_sca = 3.92639210421455
q_abs = 0
asymmetry = 0.855569147269044
cross_section = 3.08378114742835
phase_function(-1) = 0.0102390345096381
phase_function(0) = 0.00750128811449071
phase_function(1) = 2.67545744925453
amplitude_s1(1) = 32.0263940431061 -7.14582038829476
q_ext_f32 = 3.92639
q_ext(2e4) = 257 1 invalid_input x
```

This shorter program shows only the error. A size parameter of 0 is outside the limits, so `terms` dies with an exception object.

```perl
use Math::RiceMath::Mie qw(terms);
my $ok    = eval { terms(0.0); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Mie::Error::InvalidInput') ) {
    printf "%s\n%s\n%s\n", $error->kind_name, $error->field, $error->reason;
}
```

```text
invalid_input
x
must be finite and between 2^-20 and 1e4
```

## Functions

Arguments are positional. The index `m` is a number (a real index), an array ref `[re, im]` or a hash ref `{re, im}`. The optional last argument `work` is a count of work elements. The default is the count that `work_len` gives, so you can leave it out. `mu` is the cosine of the scattering angle. A complex result is a hash ref `{re, im}`. Each function has a single-precision twin with the suffix `_f32`.

| Function | Use |
|---|---|
| [`terms`](#terms) | Tells you how many wave contributions the calculation needs. |
| [`work_len`](#work_len) | Tells you how much temporary memory a full scattering calculation needs. |
| [`coefficients`](#coefficients) | Gives the separate wave contributions outside the particle. |
| [`internal_coefficients`](#internal_coefficients) | Gives the separate wave contributions inside the particle. |
| [`q_ext`](#q_ext) | Tells you how much light the particle removes from the original beam. |
| [`q_sca`](#q_sca) | Tells you how much light the particle sends into other directions. |
| [`q_abs`](#q_abs) | Tells you how much light energy the particle takes in. |
| [`q_back`](#q_back) | Tells you how strongly the particle returns light toward its source. |
| [`q_pr`](#q_pr) | Tells you how strongly light pushes the particle along the incoming beam. |
| [`asymmetry`](#asymmetry) | Tells you whether scattered light mostly goes forward or backward. |
| [`lidar_ratio`](#lidar_ratio) | Tells you how beam loss compares with the light returned to its source. |
| [`single_scattering_albedo`](#single_scattering_albedo) | Tells you what share of the removed light is redirected rather than taken in. |
| [`mean_q_ext`](#mean_q_ext) | Tells you the mean efficiency for light removed from the beam by particles of different sizes. |
| [`mean_q_sca`](#mean_q_sca) | Tells you the mean efficiency for light redirected by particles of different sizes. |
| [`mean_q_abs`](#mean_q_abs) | Tells you the mean efficiency for light taken in by particles of different sizes. |
| [`amplitude_s1`](#amplitude_s1) | Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. |
| [`amplitude_s2`](#amplitude_s2) | Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. |
| [`forward_amplitude`](#forward_amplitude) | Tells you the wave strength and timing straight ahead. |
| [`back_amplitude`](#back_amplitude) | Tells you the wave strength and timing straight back toward the source. |
| [`q_ext_optical_theorem`](#q_ext_optical_theorem) | Tells you the beam loss from the wave that travels straight ahead. |
| [`mueller_s11`](#mueller_s11) | Tells you the scattered intensity factor for light with no preferred polarization. |
| [`mueller_s12`](#mueller_s12) | Tells you how two perpendicular linear polarizations differ in intensity. |
| [`mueller_s33`](#mueller_s33) | Tells you how scattering keeps part of the relation between two polarization directions. |
| [`mueller_s34`](#mueller_s34) | Tells you how scattering transfers between tilted linear and circular polarization. |
| [`phase_function`](#phase_function) | Tells you which directions scattered light is likely to take. |
| [`linear_polarization`](#linear_polarization) | Tells you how strongly scattered light prefers one linear polarization direction. |
| [`henyey_greenstein_phase`](#henyey_greenstein_phase) | Gives a simple estimate of the chance of scattering in a direction. |
| [`henyey_greenstein_sample`](#henyey_greenstein_sample) | Chooses a scattering direction from a random number and a forward bias. |
| [`rayleigh_phase`](#rayleigh_phase) | Gives the relative chance of each direction for scattering by a very small sphere. |
| [`rayleigh_phase_sample`](#rayleigh_phase_sample) | Chooses a scattering direction for a very small sphere from a random number. |
| [`rayleigh_q_sca`](#rayleigh_q_sca) | Estimates how much light a very small sphere redirects. |
| [`rayleigh_q_abs`](#rayleigh_q_abs) | Estimates how much light energy a very small sphere takes in. |
| [`rayleigh_q_ext`](#rayleigh_q_ext) | Estimates how much light a very small sphere removes from a beam. |
| [`rayleigh_q_back`](#rayleigh_q_back) | Estimates how much light a very small sphere returns toward its source. |
| [`rayleigh_q_ext_second_order`](#rayleigh_q_ext_second_order) | Estimates beam loss with a correction to the simplest small-sphere model. |
| [`anomalous_diffraction_q_ext`](#anomalous_diffraction_q_ext) | Estimates how much light a large sphere removes from the beam. |
| [`anomalous_diffraction_q_abs`](#anomalous_diffraction_q_abs) | Estimates how much light a large sphere takes in. |
| [`size_parameter`](#size_parameter) | Compares the particle size with the light wavelength in its surroundings. |
| [`relative_index`](#relative_index) | Compares the optical material of the particle with its surroundings. |
| [`cross_section`](#cross_section) | Turns an efficiency into an effective area. |
| [`radius_from_size_parameter`](#radius_from_size_parameter) | Tells you the particle radius for a chosen optical size. |
| [`wavelength_from_size_parameter`](#wavelength_from_size_parameter) | Tells you which vacuum wavelength gives a chosen optical size. |
| [`efficiency_from_cross_section`](#efficiency_from_cross_section) | Turns an effective area into an efficiency. |
| [`mass_extinction_coefficient`](#mass_extinction_coefficient) | Tells you the beam loss per unit mass of particles. |

### `terms`

- **In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

- **Call:** `Math::RiceMath::Mie::terms( $x )`, after `use Math::RiceMath::Mie qw(terms);`. The single-precision twin is `terms_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |

- **Result:** an integer. A integer element count.
- **Errors:** the call dies with an exception object. The size parameter breaks its limit above. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(terms);
my $x = 5.71198664289053;
my $r = terms( $x );
printf "%d\n", $r;
```

```text
23
```

- **Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### `work_len`

- **In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

- **Call:** `Math::RiceMath::Mie::work_len( $x )`, after `use Math::RiceMath::Mie qw(work_len);`. The single-precision twin is `work_len_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |

- **Result:** an integer. A integer count of complex elements, twice `terms(x)`.
- **Errors:** the call dies with an exception object. The size parameter breaks its limit above. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(work_len);
my $x = 5.71198664289053;
my $r = work_len( $x );
printf "%d\n", $r;
```

```text
46
```

- **Method:** Doubles the term count.

### `coefficients`

- **In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

- **Call:** `Math::RiceMath::Mie::coefficients( $x, $m )`, after `use Math::RiceMath::Mie qw(coefficients);`. The single-precision twin is `coefficients_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `a` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |
| `b` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a hash ref `{count, a, b}` (or `{count, c, d}`): `count` is an integer and each other key is a list of `{re, im}` hash refs. The number of values written to each slice; order 1 starts at index 0. Extra elements stay unchanged. On failure, the used elements can hold partial results.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(coefficients);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $r = coefficients( $x, $m );
printf "%d %.15g %.15g\n", $r->{count}, $r->{a}[0]{re}, $r->{a}[0]{im};
```

```text
23 0.887336445207849 0.193770352618438
```

- **Method:** Uses downward and upward recurrences for the Mie coefficients.

### `internal_coefficients`

- **In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

- **Call:** `Math::RiceMath::Mie::internal_coefficients( $x, $m )`, after `use Math::RiceMath::Mie qw(internal_coefficients);`. The single-precision twin is `internal_coefficients_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `c` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |
| `d` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a hash ref `{count, a, b}` (or `{count, c, d}`): `count` is an integer and each other key is a list of `{re, im}` hash refs. The number of values written to each slice, starting with order 1 at index 0. Extra elements stay unchanged. Used elements can hold partial results on failure.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(internal_coefficients);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $r = internal_coefficients( $x, $m );
printf "%d %.15g %.15g\n", $r->{count}, $r->{c}[0]{re}, $r->{c}[0]{im};
```

```text
23 -0.283249104058086 0.912019165654055
```

- **Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

### `q_ext`

- **In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

- **Call:** `Math::RiceMath::Mie::q_ext( $x, $m )`, after `use Math::RiceMath::Mie qw(q_ext);`. The single-precision twin is `q_ext_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless extinction efficiency.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(q_ext);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", q_ext( $x, $m );
```

```text
3.77483540433579
```

- **Method:** Sums the real parts of the Mie coefficients.

### `q_sca`

- **In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

- **Call:** `Math::RiceMath::Mie::q_sca( $x, $m )`, after `use Math::RiceMath::Mie qw(q_sca);`. The single-precision twin is `q_sca_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless scattering efficiency.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(q_sca);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", q_sca( $x, $m );
```

```text
3.54649115342323
```

- **Method:** Sums squared moduli of the Mie coefficients.

### `q_abs`

- **In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

- **Call:** `Math::RiceMath::Mie::q_abs( $x, $m )`, after `use Math::RiceMath::Mie qw(q_abs);`. The single-precision twin is `q_abs_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless absorption efficiency; rounding can give a small negative value for a nonabsorbing sphere.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(q_abs);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", q_abs( $x, $m );
```

```text
0.228344250912564
```

- **Method:** Subtracts the scattering sum from the extinction sum.

### `q_back`

- **In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

- **Call:** `Math::RiceMath::Mie::q_back( $x, $m )`, after `use Math::RiceMath::Mie qw(q_back);`. The single-precision twin is `q_back_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless backscattering efficiency: four pi times the backward cross section per steradian, divided by the circular outline area.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(q_back);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", q_back( $x, $m );
```

```text
0.36117591950382
```

- **Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### `q_pr`

- **In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

- **Call:** `Math::RiceMath::Mie::q_pr( $x, $m )`, after `use Math::RiceMath::Mie qw(q_pr);`. The single-precision twin is `q_pr_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless radiation pressure efficiency.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(q_pr);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", q_pr( $x, $m );
```

```text
0.710425382694998
```

- **Method:** Combines extinction with the direction-weighted scattering sum.

### `asymmetry`

- **In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

- **Call:** `Math::RiceMath::Mie::asymmetry( $x, $m )`, after `use Math::RiceMath::Mie qw(asymmetry);`. The single-precision twin is `asymmetry_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless mean cosine of the scattering angle.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(asymmetry);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", asymmetry( $x, $m );
```

```text
0.864068142023389
```

- **Method:** Divides the direction-weighted scattering sum by the scattering sum.

### `lidar_ratio`

- **In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

- **Call:** `Math::RiceMath::Mie::lidar_ratio( $x, $m )`, after `use Math::RiceMath::Mie qw(lidar_ratio);`. The single-precision twin is `lidar_ratio_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Extinction cross section divided by the backward cross section per steradian, in sr.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(lidar_ratio);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", lidar_ratio( $x, $m );
```

```text
131.337606239793
```

- **Method:** Divides extinction by backscattering and multiplies by four pi.

### `single_scattering_albedo`

- **In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

- **Call:** `Math::RiceMath::Mie::single_scattering_albedo( $x, $m )`, after `use Math::RiceMath::Mie qw(single_scattering_albedo);`. The single-precision twin is `single_scattering_albedo_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless scattering-to-extinction ratio, limited to [0, 1] after rounding.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(single_scattering_albedo);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", single_scattering_albedo( $x, $m );
```

```text
0.939508819205657
```

- **Method:** Divides the scattering sum by the extinction sum.

### `mean_q_ext`

- **In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** `Math::RiceMath::Mie::mean_q_ext( $xs, $weights, $m )`, after `use Math::RiceMath::Mie qw(mean_q_ext);`. The single-precision twin is `mean_q_ext_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | array ref of numbers | none | nonempty slice of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4] |
| `weights` | array ref of numbers | none | slice with the same length as `xs` | finite nonnegative weights in any one common unit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless efficiency weighted by both the supplied weights and particle outline areas.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(mean_q_ext);
my $xs = [ 4.0, 5.0, 6.0 ];
my $weights = [ 0.2, 0.5, 0.3 ];
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", mean_q_ext( $xs, $weights, $m );
```

```text
3.50688329508416
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `mean_q_sca`

- **In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** `Math::RiceMath::Mie::mean_q_sca( $xs, $weights, $m )`, after `use Math::RiceMath::Mie qw(mean_q_sca);`. The single-precision twin is `mean_q_sca_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | array ref of numbers | none | nonempty slice of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4] |
| `weights` | array ref of numbers | none | slice with the same length as `xs` | finite nonnegative weights in any one common unit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless efficiency weighted by both the supplied weights and particle outline areas.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(mean_q_sca);
my $xs = [ 4.0, 5.0, 6.0 ];
my $weights = [ 0.2, 0.5, 0.3 ];
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", mean_q_sca( $xs, $weights, $m );
```

```text
3.30131364952375
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `mean_q_abs`

- **In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** `Math::RiceMath::Mie::mean_q_abs( $xs, $weights, $m )`, after `use Math::RiceMath::Mie qw(mean_q_abs);`. The single-precision twin is `mean_q_abs_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | array ref of numbers | none | nonempty slice of dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4] |
| `weights` | array ref of numbers | none | slice with the same length as `xs` | finite nonnegative weights in any one common unit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless efficiency weighted by both the supplied weights and particle outline areas.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(mean_q_abs);
my $xs = [ 4.0, 5.0, 6.0 ];
my $weights = [ 0.2, 0.5, 0.3 ];
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", mean_q_abs( $xs, $weights, $m );
```

```text
0.205569645560413
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `amplitude_s1`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

- **Call:** `Math::RiceMath::Mie::amplitude_s1( $x, $m, $mu )`, after `use Math::RiceMath::Mie qw(amplitude_s1);`. The single-precision twin is `amplitude_s1_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a hash ref `{re, im}` with two numbers. A dimensionless complex amplitude.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(amplitude_s1);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $mu = 0.5;
my $r = amplitude_s1( $x, $m, $mu );
printf "%.15g %.15g\n", $r->{re}, $r->{im};
```

```text
-2.79775703703312 0.00627783177437139
```

- **Method:** Sums the angular Mie series with angular recurrences.

### `amplitude_s2`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

- **Call:** `Math::RiceMath::Mie::amplitude_s2( $x, $m, $mu )`, after `use Math::RiceMath::Mie qw(amplitude_s2);`. The single-precision twin is `amplitude_s2_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a hash ref `{re, im}` with two numbers. A dimensionless complex amplitude.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(amplitude_s2);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $mu = 0.5;
my $r = amplitude_s2( $x, $m, $mu );
printf "%.15g %.15g\n", $r->{re}, $r->{im};
```

```text
-3.0190713494698 -0.867752040210338
```

- **Method:** Sums the angular Mie series with angular recurrences.

### `forward_amplitude`

- **In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

- **Call:** `Math::RiceMath::Mie::forward_amplitude( $x, $m )`, after `use Math::RiceMath::Mie qw(forward_amplitude);`. The single-precision twin is `forward_amplitude_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a hash ref `{re, im}` with two numbers. Dimensionless complex amplitude, equal to both S1 and S2 in the forward direction.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(forward_amplitude);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $r = forward_amplitude( $x, $m );
printf "%.15g %.15g\n", $r->{re}, $r->{im};
```

```text
30.7901918347276 -6.66154672939467
```

- **Method:** Sums coefficient pairs from highest order to lowest order.

### `back_amplitude`

- **In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

- **Call:** `Math::RiceMath::Mie::back_amplitude( $x, $m )`, after `use Math::RiceMath::Mie qw(back_amplitude);`. The single-precision twin is `back_amplitude_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a hash ref `{re, im}` with two numbers. Dimensionless complex S1 amplitude; backward S2 has the opposite sign.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(back_amplitude);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $r = back_amplitude( $x, $m );
printf "%.15g %.15g\n", $r->{re}, $r->{im};
```

```text
-1.12870497204311 1.29306919109019
```

- **Method:** Sums alternating coefficient differences from highest order to lowest order.

### `q_ext_optical_theorem`

- **In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

- **Call:** `Math::RiceMath::Mie::q_ext_optical_theorem( $x, $m )`, after `use Math::RiceMath::Mie qw(q_ext_optical_theorem);`. The single-precision twin is `q_ext_optical_theorem_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless extinction efficiency.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(q_ext_optical_theorem);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", q_ext_optical_theorem( $x, $m );
```

```text
3.77483540433579
```

- **Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

### `mueller_s11`

- **In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

- **Call:** `Math::RiceMath::Mie::mueller_s11( $x, $m, $mu )`, after `use Math::RiceMath::Mie qw(mueller_s11);`. The single-precision twin is `mueller_s11_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless S11 intensity element.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(mueller_s11);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $mu = 0.5;
printf "%.15g\n", mueller_s11( $x, $m, $mu );
```

```text
8.84763463295937
```

- **Method:** Averages the two squared amplitude moduli.

### `mueller_s12`

- **In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

- **Call:** `Math::RiceMath::Mie::mueller_s12( $x, $m, $mu )`, after `use Math::RiceMath::Mie qw(mueller_s12);`. The single-precision twin is `mueller_s12_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless S12 element, with the S2 intensity minus the S1 intensity convention.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(mueller_s12);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $mu = 0.5;
printf "%.15g\n", mueller_s12( $x, $m, $mu );
```

```text
1.02015078351924
```

- **Method:** Takes half the difference of the squared amplitude moduli.

### `mueller_s33`

- **In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

- **Call:** `Math::RiceMath::Mie::mueller_s33( $x, $m, $mu )`, after `use Math::RiceMath::Mie qw(mueller_s33);`. The single-precision twin is `mueller_s33_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless S33 element.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(mueller_s33);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $mu = 0.5;
printf "%.15g\n", mueller_s33( $x, $m, $mu );
```

```text
8.44118051195391
```

- **Method:** Takes the real part of S2 times the conjugate of S1.

### `mueller_s34`

- **In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

- **Call:** `Math::RiceMath::Mie::mueller_s34( $x, $m, $mu )`, after `use Math::RiceMath::Mie qw(mueller_s34);`. The single-precision twin is `mueller_s34_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless S34 element, for time factor `exp(-i omega t)` and positive imaginary index for absorption.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(mueller_s34);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $mu = 0.5;
printf "%.15g\n", mueller_s34( $x, $m, $mu );
```

```text
2.44671259894512
```

- **Method:** Takes the imaginary part of S2 times the conjugate of S1.

### `phase_function`

- **In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

- **Call:** `Math::RiceMath::Mie::phase_function( $x, $m, $mu )`, after `use Math::RiceMath::Mie qw(phase_function);`. The single-precision twin is `phase_function_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Phase function in sr^-1, with integral 1 over all directions for unpolarized incident light.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(phase_function);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $mu = 0.5;
printf "%.15g\n", phase_function( $x, $m, $mu );
```

```text
0.0243390744974515
```

- **Method:** Divides angular intensity by the total scattering normalization.

### `linear_polarization`

- **In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

- **Call:** `Math::RiceMath::Mie::linear_polarization( $x, $m, $mu )`, after `use Math::RiceMath::Mie qw(linear_polarization);`. The single-precision twin is `linear_polarization_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |
| `work` | integer (optional) | none | number of elements to reserve; the default is the size the function needs | a positive count; leave it out unless you need it |

- **Result:** a number. Dimensionless degree of linear polarization; positive values prefer the direction perpendicular to the scattering plane.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(linear_polarization);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
my $mu = 0.5;
printf "%.15g\n", linear_polarization( $x, $m, $mu );
```

```text
-0.1153020921229
```

- **Method:** Divides the difference of the S1 and S2 intensities by their sum.

### `henyey_greenstein_phase`

- **In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

- **Call:** `Math::RiceMath::Mie::henyey_greenstein_phase( $g, $mu )`, after `use Math::RiceMath::Mie qw(henyey_greenstein_phase);`. The single-precision twin is `henyey_greenstein_phase_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number | none | dimensionless forward bias | finite and strictly between -1 and 1 |
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |

- **Result:** a number. Phase function in sr^-1, with integral 1 over all directions.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(henyey_greenstein_phase);
my $g = 0.7;
my $mu = 0.5;
printf "%.15g\n", henyey_greenstein_phase( $g, $mu );
```

```text
0.0577989135639767
```

- **Method:** Evaluates the Henyey-Greenstein expression.

### `henyey_greenstein_sample`

- **In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

- **Call:** `Math::RiceMath::Mie::henyey_greenstein_sample( $g, $u )`, after `use Math::RiceMath::Mie qw(henyey_greenstein_sample);`. The single-precision twin is `henyey_greenstein_sample_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | number | none | dimensionless forward bias | finite and strictly between -1 and 1 |
| `u` | number | none | dimensionless uniform sample | finite, from 0 to 1, inclusive |

- **Result:** a number. Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(henyey_greenstein_sample);
my $g = 0.7;
my $u = 0.25;
printf "%.15g\n", henyey_greenstein_sample( $g, $u );
```

```text
0.624556213017751
```

- **Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### `rayleigh_phase`

- **In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

- **Call:** `Math::RiceMath::Mie::rayleigh_phase( $mu )`, after `use Math::RiceMath::Mie qw(rayleigh_phase);`. The single-precision twin is `rayleigh_phase_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | number | none | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive |

- **Result:** a number. Phase function in sr^-1, with integral 1 over all directions.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(rayleigh_phase);
my $mu = 0.5;
printf "%.15g\n", rayleigh_phase( $mu );
```

```text
0.0746038795743259
```

- **Method:** Evaluates the Rayleigh angular expression.

### `rayleigh_phase_sample`

- **In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

- **Call:** `Math::RiceMath::Mie::rayleigh_phase_sample( $u )`, after `use Math::RiceMath::Mie qw(rayleigh_phase_sample);`. The single-precision twin is `rayleigh_phase_sample_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | dimensionless uniform sample | finite, from 0 to 1, inclusive |

- **Result:** a number. Dimensionless scattering-angle cosine; sample a separate uniform azimuth to obtain a full direction.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(rayleigh_phase_sample);
my $u = 0.25;
printf "%.15g\n", rayleigh_phase_sample( $u );
```

```text
-0.596071637983322
```

- **Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

### `rayleigh_q_sca`

- **In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

- **Call:** `Math::RiceMath::Mie::rayleigh_q_sca( $x, $m )`, after `use Math::RiceMath::Mie qw(rayleigh_q_sca);`. The single-precision twin is `rayleigh_q_sca_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a number. Dimensionless scattering efficiency. Small-size validity is not checked. No work slice is needed.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(rayleigh_q_sca);
my $x = 0.1;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", rayleigh_q_sca( $x, $m );
```

```text
1.1109314348633e-05
```

- **Method:** Uses the Rayleigh dipole expression.

### `rayleigh_q_abs`

- **In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

- **Call:** `Math::RiceMath::Mie::rayleigh_q_abs( $x, $m )`, after `use Math::RiceMath::Mie qw(rayleigh_q_abs);`. The single-precision twin is `rayleigh_q_abs_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a number. Dimensionless absorption efficiency. Small-size validity is not checked. No work slice is needed.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(rayleigh_q_abs);
my $x = 0.1;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", rayleigh_q_abs( $x, $m );
```

```text
0.00224716554070203
```

- **Method:** Uses the imaginary part of the Rayleigh dipole response.

### `rayleigh_q_ext`

- **In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

- **Call:** `Math::RiceMath::Mie::rayleigh_q_ext( $x, $m )`, after `use Math::RiceMath::Mie qw(rayleigh_q_ext);`. The single-precision twin is `rayleigh_q_ext_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a number. Dimensionless extinction efficiency. Small-size validity is not checked. No work slice is needed.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(rayleigh_q_ext);
my $x = 0.1;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", rayleigh_q_ext( $x, $m );
```

```text
0.00225827485505067
```

- **Method:** Adds the Rayleigh scattering and absorption expressions.

### `rayleigh_q_back`

- **In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

- **Call:** `Math::RiceMath::Mie::rayleigh_q_back( $x, $m )`, after `use Math::RiceMath::Mie qw(rayleigh_q_back);`. The single-precision twin is `rayleigh_q_back_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a number. Dimensionless backscattering efficiency with the same convention as q_back. Small-size validity is not checked. No work slice is needed.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(rayleigh_q_back);
my $x = 0.1;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", rayleigh_q_back( $x, $m );
```

```text
1.66639715229496e-05
```

- **Method:** Uses the backward Rayleigh dipole expression.

### `rayleigh_q_ext_second_order`

- **In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

- **Call:** `Math::RiceMath::Mie::rayleigh_q_ext_second_order( $x, $m )`, after `use Math::RiceMath::Mie qw(rayleigh_q_ext_second_order);`. The single-precision twin is `rayleigh_q_ext_second_order_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a number. Dimensionless corrected extinction efficiency. Small-size validity is not checked. No work slice is needed.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(rayleigh_q_ext_second_order);
my $x = 0.1;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", rayleigh_q_ext_second_order( $x, $m );
```

```text
0.00226672060788491
```

- **Method:** Applies the second-order Rayleigh extinction expression.

### `anomalous_diffraction_q_ext`

- **In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

- **Call:** `Math::RiceMath::Mie::anomalous_diffraction_q_ext( $x, $m )`, after `use Math::RiceMath::Mie qw(anomalous_diffraction_q_ext);`. The single-precision twin is `anomalous_diffraction_q_ext_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a number. Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(anomalous_diffraction_q_ext);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", anomalous_diffraction_q_ext( $x, $m );
```

```text
3.02479597354535
```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### `anomalous_diffraction_q_abs`

- **In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

- **Call:** `Math::RiceMath::Mie::anomalous_diffraction_q_abs( $x, $m )`, after `use Math::RiceMath::Mie qw(anomalous_diffraction_q_abs);`. The single-precision twin is `anomalous_diffraction_q_abs_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `m` | number, `[re, im]` or `{re, im}` | none | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |

- **Result:** a number. Dimensionless efficiency. The approximation needs x much greater than 1 and an index close to 1; these conditions are not checked.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(anomalous_diffraction_q_abs);
my $x = 5.71198664289053;
my $m = { re => 1.33, im => 0.01 };
printf "%.15g\n", anomalous_diffraction_q_abs( $x, $m );
```

```text
0.140027664763725
```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### `size_parameter`

- **In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

- **Call:** `Math::RiceMath::Mie::size_parameter( $radius, $wavelength, $n_medium )`, after `use Math::RiceMath::Mie qw(size_parameter);`. The single-precision twin is `size_parameter_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | number | length | particle radius in your chosen length unit | finite and greater than 0 |
| `wavelength` | number | length | vacuum wavelength in the same length unit as radius | finite and greater than 0 |
| `n_medium` | number | none | dimensionless real index of the surrounding medium | finite and greater than 0 |

- **Result:** a number. Dimensionless size parameter; the result is not restricted to the Mie input range.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(size_parameter);
my $radius = 0.5;
my $wavelength = 0.55;
my $n_medium = 1.0;
printf "%.15g\n", size_parameter( $radius, $wavelength, $n_medium );
```

```text
5.71198664289053
```

- **Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### `relative_index`

- **In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

- **Call:** `Math::RiceMath::Mie::relative_index( $m_particle, $n_medium )`, after `use Math::RiceMath::Mie qw(relative_index);`. The single-precision twin is `relative_index_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m_particle` | number, `[re, im]` or `{re, im}` | none | dimensionless particle complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000 |
| `n_medium` | number | none | dimensionless real index of the surrounding medium | finite and greater than 0 |

- **Result:** a hash ref `{re, im}` with two numbers. Dimensionless complex relative index; its modulus is not capped, so check its range before a Mie call.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(relative_index);
my $m_particle = { re => 1.33, im => 0.01 };
my $n_medium = 1.0;
my $r = relative_index( $m_particle, $n_medium );
printf "%.15g %.15g\n", $r->{re}, $r->{im};
```

```text
1.33 0.01
```

- **Method:** Divides each particle-index part by the real medium index.

### `cross_section`

- **In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

- **Call:** `Math::RiceMath::Mie::cross_section( $q, $radius )`, after `use Math::RiceMath::Mie qw(cross_section);`. The single-precision twin is `cross_section_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | none | dimensionless efficiency | finite and at least 0 |
| `radius` | number | length | particle radius in your chosen length unit | finite and greater than 0 |

- **Result:** a number. Effective area in your length unit squared.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(cross_section);
my $q = 3.9;
my $radius = 0.5;
printf "%.15g\n", cross_section( $q, $radius );
```

```text
3.06305283725005
```

- **Method:** Multiplies efficiency by the circular outline area.

### `radius_from_size_parameter`

- **In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

- **Call:** `Math::RiceMath::Mie::radius_from_size_parameter( $x, $wavelength, $n_medium )`, after `use Math::RiceMath::Mie qw(radius_from_size_parameter);`. The single-precision twin is `radius_from_size_parameter_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `wavelength` | number | length | vacuum wavelength in the same length unit as radius | finite and greater than 0 |
| `n_medium` | number | none | dimensionless real index of the surrounding medium | finite and greater than 0 |

- **Result:** a number. Radius in the wavelength length unit; no Mie size-range check is applied.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(radius_from_size_parameter);
my $x = 5.71198664289053;
my $wavelength = 0.55;
my $n_medium = 1.0;
printf "%.15g\n", radius_from_size_parameter( $x, $wavelength, $n_medium );
```

```text
0.5
```

- **Method:** Inverts the size-parameter definition for radius.

### `wavelength_from_size_parameter`

- **In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

- **Call:** `Math::RiceMath::Mie::wavelength_from_size_parameter( $x, $radius, $n_medium )`, after `use Math::RiceMath::Mie qw(wavelength_from_size_parameter);`. The single-precision twin is `wavelength_from_size_parameter_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | dimensionless size parameter | finite and greater than 0; no upper input limit |
| `radius` | number | length | particle radius in your chosen length unit | finite and greater than 0 |
| `n_medium` | number | none | dimensionless real index of the surrounding medium | finite and greater than 0 |

- **Result:** a number. Vacuum wavelength in the radius length unit; no Mie size-range check is applied.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(wavelength_from_size_parameter);
my $x = 5.71198664289053;
my $radius = 0.5;
my $n_medium = 1.0;
printf "%.15g\n", wavelength_from_size_parameter( $x, $radius, $n_medium );
```

```text
0.55
```

- **Method:** Inverts the size-parameter definition for wavelength.

### `efficiency_from_cross_section`

- **In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

- **Call:** `Math::RiceMath::Mie::efficiency_from_cross_section( $c, $radius )`, after `use Math::RiceMath::Mie qw(efficiency_from_cross_section);`. The single-precision twin is `efficiency_from_cross_section_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | number | length squared | cross section in the radius length unit squared | finite and at least 0 |
| `radius` | number | length | particle radius in your chosen length unit | finite and greater than 0 |

- **Result:** a number. Dimensionless efficiency.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(efficiency_from_cross_section);
my $c = 3.0;
my $radius = 0.5;
printf "%.15g\n", efficiency_from_cross_section( $c, $radius );
```

```text
3.81971863420549
```

- **Method:** Divides cross section by the circular outline area.

### `mass_extinction_coefficient`

- **In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

- **Call:** `Math::RiceMath::Mie::mass_extinction_coefficient( $q_ext, $radius, $density )`, after `use Math::RiceMath::Mie qw(mass_extinction_coefficient);`. The single-precision twin is `mass_extinction_coefficient_f32`: it rounds the inputs to 32 bits, computes in 32 bits and returns the result as a normal Perl number.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q_ext` | number | none | dimensionless extinction efficiency | finite and at least 0 |
| `radius` | number | length | particle radius in your chosen length unit | finite and greater than 0 |
| `density` | number | mass per length cubed | particle material mass per volume in units consistent with radius | finite and greater than 0 |

- **Result:** a number. Area per mass; metres and kg/m^3 give m^2/kg.
- **Errors:** the call dies with an exception object. An input breaks a limit above, or an intermediate value or result is not finite. Catch it with `eval`, then test the class with `->isa('Math::RiceMath::Mie::Error::InvalidInput')` or `->isa('Math::RiceMath::Mie::Error::NoValue')`. For an invalid input, read `field` and `reason`, then correct that argument. For no value, use less extreme inputs.
- **Example:**

```perl
use Math::RiceMath::Mie qw(mass_extinction_coefficient);
my $q_ext = 3.9;
my $radius = 0.5;
my $density = 1000.0;
printf "%.15g\n", mass_extinction_coefficient( $q_ext, $radius, $density );
```

```text
0.00585
```

- **Method:** Divides three times extinction efficiency by four times density and radius.

## Errors

A failed call dies with an object of a subclass of `Math::RiceMath::Mie::Error`. The subclasses are `InvalidInput`, `NoValue`, `NullPointer`, `Panic` and `UnknownError`. Test the kind with `->isa`.

The object has these methods:

- `status`: the full code from the C library.
- `kind` and `kind_name`: the kind as a number and as a word.
- `field` and `reason`: the argument that is wrong and why.
- `position`: the position, or `undef`.
- `expected`, `found`, `index`, `expected_value` and `found_value`: details that the C library gives for some faults. Each is `undef` when the library gives no value.

Printed as text, the object reads `kind_name: field: reason`. Catch it like this:

```perl
my $ok = eval { q_ext( 2e4, 1.33 ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Mie::Error::InvalidInput') ) {
    print "bad input: ", $@->field, "\n";
}
```

## Number types

- Real inputs and results are Perl numbers (double precision). A function with the suffix `_f32` rounds its inputs to single precision, computes in single precision and returns the result as a Perl number.
- A complex number is a hash ref `{re, im}`. As an input you can also give an array ref `[re, im]` or a real number.
- Counts are Perl integers.
- `coefficients` and `internal_coefficients` return `{count, a, b}` or `{count, c, d}`, with lists of `{re, im}`.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

## Accuracy

Every result comes from the C library, which runs the Rust code. The Perl module has no formulas of its own, so a Perl result has the same bits as the Rust result for the same inputs. The tests replay the reference rows and compare the bits.

The Rust validation report covers 46 entries (functions in `f64` and `f32`) and 16,075 rows. The references come from mpmath, scipy and numpy. The largest error is 3.597 in units of `eps * scale` (machine epsilon times the reference scale). The bound applies to the tested rows only. It is no promise for all inputs.

The batch functions are available in the Rust library only.

## Measured inputs and uncertainty

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

A plain call is unchanged. Numbers go in, a number comes out, with the same errors and the same result bits:

```perl
use Math::RiceMath::Mie qw(size_parameter);
my $x = size_parameter( 0.5, 0.55, 1.33 );
print "$x\n";
```

```text
7.59694223504441
```

To pass a measured input, give a record `{ value => ..., std_dev => ... }` in place of a number, in the same argument position and under the same function name. The standard deviation is in the unit of the input. Plain numbers in the same call count as exact. The library looks at records only after it finds an argument that is not a number, so a plain call does no extra work.

```perl
use Math::RiceMath::Mie qw(size_parameter);
my $r = size_parameter( { value => 0.5, std_dev => 0.01 }, 0.55, 1.33 );
printf "%.15g +- %.15g\n", $r->{value}, $r->{std_dev};
```

```text
7.59694223504441 +- 0.151938844700888
```

Side by side:

| Plain call | Measured call |
|---|---|
| `size_parameter( 0.5, 0.55, 1.33 )` returns a number | `size_parameter( { value => 0.5, std_dev => 0.01 }, 0.55, 1.33 )` returns a hash with `value`, `std_dev` and `gradient` |

**Independence.** Every record is an independent input, and every plain number is exact. The `std_dev` of the result is the square root of the sum of the squares of each gradient times its standard deviation. It holds no correlation term.

The result hash has `value` (the plain result), `std_dev`, `gradient` (the partial derivative for each input, in argument order, with a complex `m` counting as `m_re` then `m_im`) and `unavailable`. `relative_index` returns `re` and `im`, each with those three keys. A `std_dev` that is negative, infinite or NaN dies with `Math::RiceMath::Mie::Error::BadStdDev` and the field `std_dev`. A RiceMath Uncertain object dies with `InvalidInput`, because its correlations would be lost: pass records instead.

If a valid input is within two standard deviations of a limit or of a seam, the call returns the full result and `carp` writes `near_limit: <input>`. If a seam is too close for a safe result, the affected output is `undef`, and its reason is in `unavailable`; the other outputs stay normal. If no output is left, the call dies with `Math::RiceMath::Mie::Error::Unavailable`.

**Correlated inputs.** Use the gradient with your own covariance matrix `C` (the full matrix, with variances on the diagonal): the variance of the result is `g' C g`.

```perl
use Math::RiceMath::Mie qw(size_parameter);
my $r = size_parameter( { value => 0.5, std_dev => 0.01 }, { value => 0.55, std_dev => 0.005 }, 1.33 );
my @c = ( [ 1e-4, 1e-5, 0 ], [ 1e-5, 2.5e-5, 0 ], [ 0, 0, 0 ] );    # full covariance matrix
my @g = @{ $r->{gradient} };
my $var = 0;
for my $i ( 0 .. 2 ) { for my $j ( 0 .. 2 ) { $var += $g[$i] * $c[$i][$j] * $g[$j]; } }
my $std_dev = sqrt $var;
printf "%.15g\n", $std_dev;
```

```text
0.153810851791849
```

These calls cover every function with an uncertainty form: `size_parameter`, `relative_index`, `cross_section`, `radius_from_size_parameter`, `wavelength_from_size_parameter`, `efficiency_from_cross_section`, `mass_extinction_coefficient`, `rayleigh_q_sca`, `rayleigh_q_abs`, `rayleigh_q_ext`, `rayleigh_q_back`, `rayleigh_q_ext_second_order`, `anomalous_diffraction_q_ext`, `anomalous_diffraction_q_abs`, `rayleigh_phase`, `henyey_greenstein_phase`, `henyey_greenstein_sample` and `rayleigh_phase_sample`. The `_f32` forms give the single-precision value and take the standard deviation and gradient from the double-precision calculation.

## Release notes

- **Released:** the Perl module `Math::RiceMath::Mie` v0.1.2 has all numerical functions in double and single precision. Install it with `cpanm Math::RiceMath::Mie`, or build it from a checkout, as the Install section shows.
- For the Rust, Python and JavaScript releases, see the full [CHANGELOG.md](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-mie/issues).

## Technical notes

The binding is pure Perl over the C library through `FFI::Platypus` 2.x. See [the C document](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) for the C functions. The C names are `rm_mie_<function>` and `rm_mie_<function>_f32`.

`tools/gate.sh` runs these Perl steps:

- `perl -c` on every file, and `podchecker` on every `.pm` file;
- `perlcritic` at severity 3 with `perl/.perlcriticrc`;
- `perltidy` with `perl/.perltidyrc`, which must show no change;
- `prove -I perl/lib -r perl/t`, which runs every test, including `20-docs.t` (the example and this document), `22-pages.t` (every example of this page) and `21-dist.t` (`perl Makefile.PL`, `make distcheck` and `make dist` in a temporary copy outside the tree).

A critic exception is a line comment with a policy and a reason:

```perl
no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven symbols.
```

The example script is [perl/examples/example.pl](https://github.com/ricemath/ricemath-mie/blob/main/perl/examples/example.pl). It models the same water droplet as [the C example](https://github.com/ricemath/ricemath-mie/blob/main/capi/examples/example.c) and [the Python example](https://github.com/ricemath/ricemath-mie/blob/main/docs/python.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
