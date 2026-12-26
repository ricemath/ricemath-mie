# ricemath-mie, for MATLAB and Octave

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

This binding is in this repository only. It is in no package registry, not in MATLAB File Exchange and not in Octave Forge. Build it from a checkout. The release facts of the other languages are in their own pages.

- **Supported versions:** Octave 8 or later. MATLAB with the separate complex API (`-R2017b`, release R2017b or later). The MATLAB build is an owner step: the test run has no MATLAB licence.
- **Supported platforms:** the build commands below are for Linux. The package holds native code for the Octave version and platform where it was built. Build it again on another host.
- **You need:** Rust, Python 3, and Octave with `mkoctfile` (or MATLAB with a C compiler for `mex`).
- **Import line:** Octave: `pkg load ricemath-mie`. Both: call with the full name, for example `ricemath.mie.q_ext(x, m)`.


From the repository root, with Rust, Python 3, Octave and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-mie-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src \
  -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_mie_capi.a \
  -ldl -lpthread -lm -o target/matlab/ricemath_mie_mex.mex
```

These are the Linux build commands used by the gate. In Octave, from the same root:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'), fullfile(root, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target', 'matlab', 'ricemath_mie_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-mie');
```

`build_pkg(out_dir, mex_file)` returns `ricemath-mie-<version>.tar.gz` under `out_dir`. The output parent must exist, and the output directory
must be outside the checkout. The builder stages the MATLAB sources, generated namespace, prebuilt gateway, DESCRIPTION, INDEX (from
`tools/matlab/gen_mex.py --list`), and both licences there. It removes its staging directory on return, including on error. It does not compile
or write into the tree. Python 3 is needed to generate INDEX. Package installation requires only Octave and the matching binary. To use the
installed package alone, remove the three checkout binding paths before loading, or start a fresh Octave and run `pkg load ricemath-mie`. Use
`pkg uninstall -local ricemath-mie` to remove the local installation.




Build the C static library first. On Linux, from the repository root in MATLAB:

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_mie_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_mie_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

The gateway uses the separate complex API (`-R2017b`). The MATLAB `mex` build and `checkcode` are owner steps (D54), not run by the gate: no
MATLAB licence is available. The Octave tarball is not a MATLAB installer; use MATLAB's own compiled MEX file.



**What differs between MATLAB and Octave:**

- Octave installs a package (`pkg install -local`). MATLAB uses `addpath` on the checkout folders and the compiled MEX file.
- The gateway uses the separate complex API (`-R2017b`) in both. The Octave package is not a MATLAB installer.
- The tests run in Octave only. The MATLAB `mex` build and `checkcode` are owner steps.

## Quick start

Run from the repository root after the `addpath` setup above: `eval(fileread('matlab/examples/example.m'))`. This complete program gets five results and, at the end, shows one returned error.

```matlab
% Mie scattering of a water droplet; lengths are in micrometres.
% Copyright (c) 2026 Kevin J. Rice
x = ricemath.mie.size_parameter(0.5, 0.55, 1);
fprintf('size_parameter = %.12g\n', x);
q = ricemath.mie.q_ext(x, 1.33);
fprintf('q_ext = %.12g\n', q);
s = ricemath.mie.amplitude_s1(x, 1.33, 0);
fprintf('amplitude_s1(0) = %.12g %.12g\n', real(s), imag(s));
p = ricemath.mie.phase_function(x, 1.33, 0);
fprintf('phase_function(0) = %.12g\n', p);
r = ricemath.mie.rayleigh_q_sca(single(0.01), single(1.33));
fprintf('rayleigh_q_sca(single) = %.12g\n', r);
[value, err] = ricemath.mie.q_ext(0, 1.33);
assert(isempty(value));
fprintf('error = %.12g %s %s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
size_parameter = 5.71198664289
q_ext = 3.92639210421
amplitude_s1(0) = 1.86242499786 0.123167894487
phase_function(0) = 0.00750128811449
rayleigh_q_sca(single) = 1.10988862545e-09
error = 257 invalid_input x
```

This program catches a thrown error and prints its identifier:

```matlab
try
  ricemath.mie.q_ext(0, 1.33);
catch err
  fprintf('%s\n', err.identifier);
end
```

Printed result:

```text
ricemath:mie:invalid_input
```

## Functions

All calls are in the package `ricemath.mie`. Click a name to go to its section.

| Function | Call | Result |
|---|---|---|
| [terms](#terms) | `ricemath.mie.terms(x)` | Real: Number of terms of the series for size parameter x. |
| [work_len](#work_len) | `ricemath.mie.work_len(x)` | Real: Length of the work buffer for size parameter x. |
| [coefficients](#coefficients) | `ricemath.mie.coefficients(x, m)` | Complex columns `a, b`: Mie coefficients a_n, b_n. |
| [internal_coefficients](#internal_coefficients) | `ricemath.mie.internal_coefficients(x, m)` | Complex columns `c, d`: Internal field coefficients c_n, d_n. |
| [q_ext](#q_ext) | `ricemath.mie.q_ext(x, m)` | Real: Extinction efficiency. |
| [q_sca](#q_sca) | `ricemath.mie.q_sca(x, m)` | Real: Scattering efficiency. |
| [q_abs](#q_abs) | `ricemath.mie.q_abs(x, m)` | Real: Absorption efficiency. |
| [q_back](#q_back) | `ricemath.mie.q_back(x, m)` | Real: Backscattering efficiency. |
| [q_pr](#q_pr) | `ricemath.mie.q_pr(x, m)` | Real: Radiation pressure efficiency. |
| [asymmetry](#asymmetry) | `ricemath.mie.asymmetry(x, m)` | Real: Mean scattering cosine. |
| [lidar_ratio](#lidar_ratio) | `ricemath.mie.lidar_ratio(x, m)` | Real: Lidar ratio, extinction over backscatter. |
| [single_scattering_albedo](#single_scattering_albedo) | `ricemath.mie.single_scattering_albedo(x, m)` | Real: Single scattering albedo. |
| [mean_q_ext](#mean_q_ext) | `ricemath.mie.mean_q_ext(xs, weights, m)` | Real: Weighted mean extinction efficiency over the sizes xs. |
| [mean_q_sca](#mean_q_sca) | `ricemath.mie.mean_q_sca(xs, weights, m)` | Real: Weighted mean scattering efficiency over the sizes xs. |
| [mean_q_abs](#mean_q_abs) | `ricemath.mie.mean_q_abs(xs, weights, m)` | Real: Weighted mean absorption efficiency over the sizes xs. |
| [amplitude_s1](#amplitude_s1) | `ricemath.mie.amplitude_s1(x, m, mu)` | Complex: Perpendicular complex scattering amplitude at cosine mu. |
| [amplitude_s2](#amplitude_s2) | `ricemath.mie.amplitude_s2(x, m, mu)` | Complex: Parallel complex scattering amplitude at cosine mu. |
| [forward_amplitude](#forward_amplitude) | `ricemath.mie.forward_amplitude(x, m)` | Complex: Forward complex scattering amplitude. |
| [back_amplitude](#back_amplitude) | `ricemath.mie.back_amplitude(x, m)` | Complex: Backward complex scattering amplitude. |
| [q_ext_optical_theorem](#q_ext_optical_theorem) | `ricemath.mie.q_ext_optical_theorem(x, m)` | Real: Extinction efficiency from the optical theorem. |
| [mueller_s11](#mueller_s11) | `ricemath.mie.mueller_s11(x, m, mu)` | Real: Mueller intensity element S11 at cosine mu. |
| [mueller_s12](#mueller_s12) | `ricemath.mie.mueller_s12(x, m, mu)` | Real: Mueller element S12 at cosine mu. |
| [mueller_s33](#mueller_s33) | `ricemath.mie.mueller_s33(x, m, mu)` | Real: Mueller element S33 at cosine mu. |
| [mueller_s34](#mueller_s34) | `ricemath.mie.mueller_s34(x, m, mu)` | Real: Mueller element S34 at cosine mu. |
| [phase_function](#phase_function) | `ricemath.mie.phase_function(x, m, mu)` | Real: Phase function at cosine mu, with integral 1 over the sphere. |
| [linear_polarization](#linear_polarization) | `ricemath.mie.linear_polarization(x, m, mu)` | Real: Degree of linear polarization, positive perpendicular to the scattering plane. |
| [henyey_greenstein_phase](#henyey_greenstein_phase) | `ricemath.mie.henyey_greenstein_phase(g, mu)` | Real: Henyey-Greenstein phase function at cosine mu for asymmetry g. |
| [henyey_greenstein_sample](#henyey_greenstein_sample) | `ricemath.mie.henyey_greenstein_sample(g, u)` | Real: Henyey-Greenstein scattering cosine sampled from u for asymmetry g. |
| [rayleigh_phase](#rayleigh_phase) | `ricemath.mie.rayleigh_phase(mu)` | Real: Rayleigh phase function at cosine mu. |
| [rayleigh_phase_sample](#rayleigh_phase_sample) | `ricemath.mie.rayleigh_phase_sample(u)` | Real: Rayleigh scattering cosine sampled from u. |
| [rayleigh_q_sca](#rayleigh_q_sca) | `ricemath.mie.rayleigh_q_sca(x, m)` | Real: Rayleigh scattering efficiency. |
| [rayleigh_q_abs](#rayleigh_q_abs) | `ricemath.mie.rayleigh_q_abs(x, m)` | Real: Rayleigh absorption efficiency. |
| [rayleigh_q_ext](#rayleigh_q_ext) | `ricemath.mie.rayleigh_q_ext(x, m)` | Real: Rayleigh extinction efficiency. |
| [rayleigh_q_back](#rayleigh_q_back) | `ricemath.mie.rayleigh_q_back(x, m)` | Real: Rayleigh backscattering efficiency. |
| [rayleigh_q_ext_second_order](#rayleigh_q_ext_second_order) | `ricemath.mie.rayleigh_q_ext_second_order(x, m)` | Real: Rayleigh extinction efficiency with the second-order term. |
| [anomalous_diffraction_q_ext](#anomalous_diffraction_q_ext) | `ricemath.mie.anomalous_diffraction_q_ext(x, m)` | Real: Extinction efficiency in the anomalous diffraction approximation. |
| [anomalous_diffraction_q_abs](#anomalous_diffraction_q_abs) | `ricemath.mie.anomalous_diffraction_q_abs(x, m)` | Real: Absorption efficiency in the anomalous diffraction approximation. |
| [size_parameter](#size_parameter) | `ricemath.mie.size_parameter(radius, wavelength, n_medium)` | Real: Size parameter from radius, wavelength and medium index. |
| [relative_index](#relative_index) | `ricemath.mie.relative_index(m, n_medium)` | Complex: Relative refractive index of a particle in a medium. |
| [cross_section](#cross_section) | `ricemath.mie.cross_section(q, radius)` | Real: Cross section from an efficiency and a radius. |
| [radius_from_size_parameter](#radius_from_size_parameter) | `ricemath.mie.radius_from_size_parameter(x, wavelength, n_medium)` | Real: Radius from size parameter, wavelength and medium index. |
| [wavelength_from_size_parameter](#wavelength_from_size_parameter) | `ricemath.mie.wavelength_from_size_parameter(x, radius, n_medium)` | Real: Wavelength from size parameter, radius and medium index. |
| [efficiency_from_cross_section](#efficiency_from_cross_section) | `ricemath.mie.efficiency_from_cross_section(c, radius)` | Real: Efficiency from a cross section and a radius. |
| [mass_extinction_coefficient](#mass_extinction_coefficient) | `ricemath.mie.mass_extinction_coefficient(q_ext, radius, density)` | Real: Mass extinction coefficient from efficiency, radius and density. |
| [version](#version) | `ricemath.mie.version()` | Character vector: version of the library. |

### `terms`

- **In plain words:** Tells you how many wave contributions the calculation needs. Use it to size the two output slices for coefficients.

- **Call:** `ricemath.mie.terms(x)`; with an error output: `[value, err] = ricemath.mie.terms(x)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: count. Number of terms of the series for size parameter x. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): The size parameter breaks its limit above. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.terms(2);
fprintf('%.12g\n', v);
```

Printed result:

```text
15
```

- **Method:** Rounds down `x + 8 cbrt(x) + 3`, calculated in `f64`.

### `work_len`

- **In plain words:** Tells you how much temporary memory a full scattering calculation needs. Use it before you create a work slice.

- **Call:** `ricemath.mie.work_len(x)`; with an error output: `[value, err] = ricemath.mie.work_len(x)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: count. Length of the work buffer for size parameter x. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): The size parameter breaks its limit above. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.work_len(2);
fprintf('%.12g\n', v);
```

Printed result:

```text
30
```

- **Method:** Doubles the term count.

### `coefficients`

- **In plain words:** Gives the separate wave contributions outside the particle. Use them when you need to build your own scattering calculation.

- **Call:** `ricemath.mie.coefficients(x, m)`; with an error output: `[value, err] = ricemath.mie.coefficients(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Two complex column vectors `a` and `b` (double, or single when an input is single), dimensionless. Element 1 is order n = 1. `numel(a)` is the term count from `terms(x)`. On error with an error output, both are empty.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
[a, b] = ricemath.mie.coefficients(2, 1.5 + 0.1i);
fprintf('%d terms\n', numel(a));
fprintf('a(1) = %.12g %.12g\n', real(a(1)), imag(a(1)));
fprintf('b(1) = %.12g %.12g\n', real(b(1)), imag(b(1)));
```

Printed result:

```text
15 terms
a(1) = 0.44794643515 -0.386651918603
b(1) = 0.562108295152 -0.255046160371
```

- **Method:** Uses downward and upward recurrences for the Mie coefficients.

### `internal_coefficients`

- **In plain words:** Gives the separate wave contributions inside the particle. Use them to study the light within the material.

- **Call:** `ricemath.mie.internal_coefficients(x, m)`; with an error output: `[value, err] = ricemath.mie.internal_coefficients(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Two complex column vectors `c` and `d` (double, or single when an input is single), dimensionless. Element 1 is order n = 1. `numel(c)` is the term count from `terms(x)`. On error with an error output, both are empty.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. A large imaginary part of the internal size can cause overflow. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
[c, d] = ricemath.mie.internal_coefficients(2, 1.5 + 0.1i);
fprintf('%d terms\n', numel(c));
fprintf('c(1) = %.12g %.12g\n', real(c(1)), imag(c(1)));
fprintf('d(1) = %.12g %.12g\n', real(d(1)), imag(d(1)));
```

Printed result:

```text
15 terms
c(1) = 0.702043697067 0.95813560673
d(1) = 0.688816895529 0.644680898384
```

- **Method:** Uses logarithmic-derivative recurrences and internal-field ratios.

### `q_ext`

- **In plain words:** Tells you how much light the particle removes from the original beam. Use it to estimate the loss of light through a cloud of particles.

- **Call:** `ricemath.mie.q_ext(x, m)`; with an error output: `[value, err] = ricemath.mie.q_ext(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Extinction efficiency. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.q_ext(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.94147843371
```

- **Method:** Sums the real parts of the Mie coefficients.

### `q_sca`

- **In plain words:** Tells you how much light the particle sends into other directions. Use it to separate redirected light from light taken in by the particle.

- **Call:** `ricemath.mie.q_sca(x, m)`; with an error output: `[value, err] = ricemath.mie.q_sca(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Scattering efficiency. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.q_sca(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.28616797365
```

- **Method:** Sums squared moduli of the Mie coefficients.

### `q_abs`

- **In plain words:** Tells you how much light energy the particle takes in. Use it to estimate heating by light.

- **Call:** `ricemath.mie.q_abs(x, m)`; with an error output: `[value, err] = ricemath.mie.q_abs(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Absorption efficiency. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.q_abs(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.655310460055
```

- **Method:** Subtracts the scattering sum from the extinction sum.

### `q_back`

- **In plain words:** Tells you how strongly the particle returns light toward its source. Use it for a sensor that receives light from the direction it sends it.

- **Call:** `ricemath.mie.q_back(x, m)`; with an error output: `[value, err] = ricemath.mie.q_back(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Backscattering efficiency. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.q_back(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.127921396076
```

- **Method:** Sums alternating Mie coefficient differences and takes the squared modulus.

### `q_pr`

- **In plain words:** Tells you how strongly light pushes the particle along the incoming beam. Use it to estimate force from light.

- **Call:** `ricemath.mie.q_pr(x, m)`; with an error output: `[value, err] = ricemath.mie.q_pr(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Radiation pressure efficiency. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.q_pr(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.0963592913
```

- **Method:** Combines extinction with the direction-weighted scattering sum.

### `asymmetry`

- **In plain words:** Tells you whether scattered light mostly goes forward or backward. Use it when a model needs one number for the direction bias.

- **Call:** `ricemath.mie.asymmetry(x, m)`; with an error output: `[value, err] = ricemath.mie.asymmetry(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Mean scattering cosine. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the mean undefined. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.asymmetry(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.657083024707
```

- **Method:** Divides the direction-weighted scattering sum by the scattering sum.

### `lidar_ratio`

- **In plain words:** Tells you how beam loss compares with the light returned to its source. Use it to interpret a laser return from particles.

- **Call:** `ricemath.mie.lidar_ratio(x, m)`; with an error output: `[value, err] = ricemath.mie.lidar_ratio(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: sr. Lidar ratio, extinction over backscatter. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Zero backward return makes the ratio undefined. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.lidar_ratio(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
190.721320171
```

- **Method:** Divides extinction by backscattering and multiplies by four pi.

### `single_scattering_albedo`

- **In plain words:** Tells you what share of the removed light is redirected rather than taken in. Use it to distinguish reflective particles from absorbing particles.

- **Call:** `ricemath.mie.single_scattering_albedo(x, m)`; with an error output: `[value, err] = ricemath.mie.single_scattering_albedo(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Single scattering albedo. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Zero extinction or an index equal to the medium makes the ratio undefined. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.single_scattering_albedo(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.662468328941
```

- **Method:** Divides the scattering sum by the extinction sum.

### `mean_q_ext`

- **In plain words:** Tells you the mean efficiency for light removed from the beam by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** `ricemath.mie.mean_q_ext(xs, weights, m)`; with an error output: `[value, err] = ricemath.mie.mean_q_ext(xs, weights, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | real vector, double or single | dimensionless | nonempty dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `weights` | real vector, double or single | any one common unit | vector with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `m` | complex or real scalar, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Weighted mean extinction efficiency over the sizes xs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.mean_q_ext([1 2 3], [1 2 1], 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
2.4006767867
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `mean_q_sca`

- **In plain words:** Tells you the mean efficiency for light redirected by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** `ricemath.mie.mean_q_sca(xs, weights, m)`; with an error output: `[value, err] = ricemath.mie.mean_q_sca(xs, weights, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | real vector, double or single | dimensionless | nonempty dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `weights` | real vector, double or single | any one common unit | vector with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `m` | complex or real scalar, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Weighted mean scattering efficiency over the sizes xs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.mean_q_sca([1 2 3], [1 2 1], 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.64660123211
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `mean_q_abs`

- **In plain words:** Tells you the mean efficiency for light taken in by particles of different sizes. Use it when you have chosen sizes and their weights.

- **Call:** `ricemath.mie.mean_q_abs(xs, weights, m)`; with an error output: `[value, err] = ricemath.mie.mean_q_abs(xs, weights, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `xs` | real vector, double or single | dimensionless | nonempty dimensionless size parameters | each must be finite and meet the `x` limit of [2^-20, 1e4]. |
| `weights` | real vector, double or single | any one common unit | vector with the same length as `xs` | finite nonnegative weights in any one common unit. |
| `m` | complex or real scalar, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Weighted mean absorption efficiency over the sizes xs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. All weights are zero. The function does not choose points or estimate integration error. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.mean_q_abs([1 2 3], [1 2 1], 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.754075554592
```

- **Method:** Sums efficiencies at the supplied quadrature points with area weights.

### `amplitude_s1`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized perpendicular to the scattering plane. Use it at the direction you want to observe.

- **Call:** `ricemath.mie.amplitude_s1(x, m, mu)`; with an error output: `[value, err] = ricemath.mie.amplitude_s1(x, m, mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Complex number, double (single when an input is single). Unit: dimensionless. Perpendicular complex scattering amplitude at cosine mu. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.amplitude_s1(2, 1.5 + 0.1i, 0.5);
fprintf('%.12g %.12g\n', real(v), imag(v));
```

Printed result:

```text
1.18469539046 -0.935820011868
```

- **Method:** Sums the angular Mie series with angular recurrences.

### `amplitude_s2`

- **In plain words:** Tells you the scattered wave strength and timing for light polarized parallel to the scattering plane. Use it at the direction you want to observe.

- **Call:** `ricemath.mie.amplitude_s2(x, m, mu)`; with an error output: `[value, err] = ricemath.mie.amplitude_s2(x, m, mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Complex number, double (single when an input is single). Unit: dimensionless. Parallel complex scattering amplitude at cosine mu. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.amplitude_s2(2, 1.5 + 0.1i, 0.5);
fprintf('%.12g %.12g\n', real(v), imag(v));
```

Printed result:

```text
1.06499266142 -0.405028371047
```

- **Method:** Sums the angular Mie series with angular recurrences.

### `forward_amplitude`

- **In plain words:** Tells you the wave strength and timing straight ahead. Use it when you only need the forward direction.

- **Call:** `ricemath.mie.forward_amplitude(x, m)`; with an error output: `[value, err] = ricemath.mie.forward_amplitude(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Complex number, double (single when an input is single). Unit: dimensionless. Forward complex scattering amplitude. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.forward_amplitude(2, 1.5 + 0.1i);
fprintf('%.12g %.12g\n', real(v), imag(v));
```

Printed result:

```text
1.94147843371 -1.86935357917
```

- **Method:** Sums coefficient pairs from highest order to lowest order.

### `back_amplitude`

- **In plain words:** Tells you the wave strength and timing straight back toward the source. Use it when you only need the return direction.

- **Call:** `ricemath.mie.back_amplitude(x, m)`; with an error output: `[value, err] = ricemath.mie.back_amplitude(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Complex number, double (single when an input is single). Unit: dimensionless. Backward complex scattering amplitude. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.back_amplitude(2, 1.5 + 0.1i);
fprintf('%.12g %.12g\n', real(v), imag(v));
```

Printed result:

```text
-0.347689356048 0.0838660107979
```

- **Method:** Sums alternating coefficient differences from highest order to lowest order.

### `q_ext_optical_theorem`

- **In plain words:** Tells you the beam loss from the wave that travels straight ahead. Use it to connect forward wave strength with total light removal.

- **Call:** `ricemath.mie.q_ext_optical_theorem(x, m)`; with an error output: `[value, err] = ricemath.mie.q_ext_optical_theorem(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Extinction efficiency from the optical theorem. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.q_ext_optical_theorem(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.94147843371
```

- **Method:** Uses the real forward amplitude through the optical theorem, the relation between forward amplitude and extinction.

### `mueller_s11`

- **In plain words:** Tells you the scattered intensity factor for light with no preferred polarization. Use it to compare brightness at different angles.

- **Call:** `ricemath.mie.mueller_s11(x, m, mu)`; with an error output: `[value, err] = ricemath.mie.mueller_s11(x, m, mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Mueller intensity element S11 at cosine mu. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.mueller_s11(2, 1.5 + 0.1i, 0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.78875980651
```

- **Method:** Averages the two squared amplitude moduli.

### `mueller_s12`

- **In plain words:** Tells you how two perpendicular linear polarizations differ in intensity. Use it as the S12 part of a polarization calculation.

- **Call:** `ricemath.mie.mueller_s12(x, m, mu)`; with an error output: `[value, err] = ricemath.mie.mueller_s12(x, m, mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Mueller element S12 at cosine mu. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.mueller_s12(2, 1.5 + 0.1i, 0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
-0.490502456283
```

- **Method:** Takes half the difference of the squared amplitude moduli.

### `mueller_s33`

- **In plain words:** Tells you how scattering keeps part of the relation between two polarization directions. Use it as the S33 part of a Mueller matrix.

- **Call:** `ricemath.mie.mueller_s33(x, m, mu)`; with an error output: `[value, err] = ricemath.mie.mueller_s33(x, m, mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Mueller element S33 at cosine mu. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.mueller_s33(2, 1.5 + 0.1i, 0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.64072555185
```

- **Method:** Takes the real part of S2 times the conjugate of S1.

### `mueller_s34`

- **In plain words:** Tells you how scattering transfers between tilted linear and circular polarization. Use it as the S34 part of a Mueller matrix.

- **Call:** `ricemath.mie.mueller_s34(x, m, mu)`; with an error output: `[value, err] = ricemath.mie.mueller_s34(x, m, mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Mueller element S34 at cosine mu. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.mueller_s34(2, 1.5 + 0.1i, 0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.516806200861
```

- **Method:** Takes the imaginary part of S2 times the conjugate of S1.

### `phase_function`

- **In plain words:** Tells you which directions scattered light is likely to take. Use it to compare directions without changing the total scattered power.

- **Call:** `ricemath.mie.phase_function(x, m, mu)`; with an error output: `[value, err] = ricemath.mie.phase_function(x, m, mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: sr^-1. Phase function at cosine mu, with integral 1 over the sphere. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Zero scattering makes the function undefined. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.phase_function(2, 1.5 + 0.1i, 0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.110673710993
```

- **Method:** Divides angular intensity by the total scattering normalization.

### `linear_polarization`

- **In plain words:** Tells you how strongly scattered light prefers one linear polarization direction. Use it for light that starts with no preferred polarization.

- **Call:** `ricemath.mie.linear_polarization(x, m, mu)`; with an error output: `[value, err] = ricemath.mie.linear_polarization(x, m, mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite, from `2^-20` to `1e4`, inclusive. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Degree of linear polarization, positive perpendicular to the scattering plane. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Zero intensity makes polarization undefined. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.linear_polarization(2, 1.5 + 0.1i, 0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.274213706334
```

- **Method:** Divides the difference of the S1 and S2 intensities by their sum.

### `henyey_greenstein_phase`

- **In plain words:** Gives a simple estimate of the chance of scattering in a direction. Use it when you know the forward bias but do not need the full sphere calculation.

- **Call:** `ricemath.mie.henyey_greenstein_phase(g, mu)`; with an error output: `[value, err] = ricemath.mie.henyey_greenstein_phase(g, mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | real scalar or array, double or single | dimensionless | dimensionless forward bias | finite and strictly between -1 and 1. |
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: sr^-1. Henyey-Greenstein phase function at cosine mu for asymmetry g. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.henyey_greenstein_phase(0.5, 0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.091888149237
```

- **Method:** Evaluates the Henyey-Greenstein expression.

### `henyey_greenstein_sample`

- **In plain words:** Chooses a scattering direction from a random number and a forward bias. Use it to follow light through many scattering events.

- **Call:** `ricemath.mie.henyey_greenstein_sample(g, u)`; with an error output: `[value, err] = ricemath.mie.henyey_greenstein_sample(g, u)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `g` | real scalar or array, double or single | dimensionless | dimensionless forward bias | finite and strictly between -1 and 1. |
| `u` | real scalar or array, double or single | dimensionless | dimensionless uniform sample | finite, from 0 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Henyey-Greenstein scattering cosine sampled from u for asymmetry g. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.henyey_greenstein_sample(0.5, 0.3);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.37109375
```

- **Method:** Inverts the cumulative Henyey-Greenstein distribution with a small-bias expansion when the bias modulus is below 0.001.

### `rayleigh_phase`

- **In plain words:** Gives the relative chance of each direction for scattering by a very small sphere. Use it for light that starts with no preferred polarization.

- **Call:** `ricemath.mie.rayleigh_phase(mu)`; with an error output: `[value, err] = ricemath.mie.rayleigh_phase(mu)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mu` | real scalar or array, double or single | dimensionless (cosine) | dimensionless cosine of the scattering angle | finite, from -1 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: sr^-1. Rayleigh phase function at cosine mu. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.rayleigh_phase(0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.0746038795743
```

- **Method:** Evaluates the Rayleigh angular expression.

### `rayleigh_phase_sample`

- **In plain words:** Chooses a scattering direction for a very small sphere from a random number. Use it to follow light through many small-particle scattering events.

- **Call:** `ricemath.mie.rayleigh_phase_sample(u)`; with an error output: `[value, err] = ricemath.mie.rayleigh_phase_sample(u)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | real scalar or array, double or single | dimensionless | dimensionless uniform sample | finite, from 0 to 1, inclusive. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Rayleigh scattering cosine sampled from u. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.rayleigh_phase_sample(0.3);
fprintf('%.12g\n', v);
```

Printed result:

```text
-0.493315540179
```

- **Method:** Solves the cubic inverse of the cumulative Rayleigh distribution.

### `rayleigh_q_sca`

- **In plain words:** Estimates how much light a very small sphere redirects. Use it when the sphere is much smaller than the wavelength.

- **Call:** `ricemath.mie.rayleigh_q_sca(x, m)`; with an error output: `[value, err] = ricemath.mie.rayleigh_q_sca(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Rayleigh scattering efficiency. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.rayleigh_q_sca(0.01, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
2.40223752278e-09
```

- **Method:** Uses the Rayleigh dipole expression.

### `rayleigh_q_abs`

- **In plain words:** Estimates how much light energy a very small sphere takes in. Use it to estimate heating in the small-sphere limit.

- **Call:** `ricemath.mie.rayleigh_q_abs(x, m)`; with an error output: `[value, err] = ricemath.mie.rayleigh_q_abs(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Rayleigh absorption efficiency. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.rayleigh_q_abs(0.01, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.00199251699174
```

- **Method:** Uses the imaginary part of the Rayleigh dipole response.

### `rayleigh_q_ext`

- **In plain words:** Estimates how much light a very small sphere removes from a beam. Use it when a small-sphere estimate is sufficient.

- **Call:** `ricemath.mie.rayleigh_q_ext(x, m)`; with an error output: `[value, err] = ricemath.mie.rayleigh_q_ext(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Rayleigh extinction efficiency. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.rayleigh_q_ext(0.01, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.00199251939398
```

- **Method:** Adds the Rayleigh scattering and absorption expressions.

### `rayleigh_q_back`

- **In plain words:** Estimates how much light a very small sphere returns toward its source. Use it for a simple return-signal calculation.

- **Call:** `ricemath.mie.rayleigh_q_back(x, m)`; with an error output: `[value, err] = ricemath.mie.rayleigh_q_back(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Rayleigh backscattering efficiency. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.rayleigh_q_back(0.01, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
3.60335628418e-09
```

- **Method:** Uses the backward Rayleigh dipole expression.

### `rayleigh_q_ext_second_order`

- **In plain words:** Estimates beam loss with a correction to the simplest small-sphere model. Use it when you need that extra small-size correction.

- **Call:** `ricemath.mie.rayleigh_q_ext_second_order(x, m)`; with an error output: `[value, err] = ricemath.mie.rayleigh_q_ext_second_order(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Rayleigh extinction efficiency with the second-order term. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. A zero denominator in the small-sphere response also gives no value. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.rayleigh_q_ext_second_order(0.01, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.00199263152839
```

- **Method:** Applies the second-order Rayleigh extinction expression.

### `anomalous_diffraction_q_ext`

- **In plain words:** Estimates how much light a large sphere removes from the beam. Use it when the particle index is close to the medium index.

- **Call:** `ricemath.mie.anomalous_diffraction_q_ext(x, m)`; with an error output: `[value, err] = ricemath.mie.anomalous_diffraction_q_ext(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Extinction efficiency in the anomalous diffraction approximation. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.anomalous_diffraction_q_ext(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.63030632913
```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### `anomalous_diffraction_q_abs`

- **In plain words:** Estimates how much light a large sphere takes in. Use it when the particle index is close to the medium index.

- **Call:** `ricemath.mie.anomalous_diffraction_q_abs(x, m)`; with an error output: `[value, err] = ricemath.mie.anomalous_diffraction_q_abs(x, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless relative complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Absorption efficiency in the anomalous diffraction approximation. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.anomalous_diffraction_q_abs(2, 1.5 + 0.1i);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.402475423159
```

- **Method:** Evaluates the anomalous diffraction expression with a series near zero.

### `size_parameter`

- **In plain words:** Compares the particle size with the light wavelength in its surroundings. Use it to turn measured lengths into the input for scattering functions.

- **Call:** `ricemath.mie.size_parameter(radius, wavelength, n_medium)`; with an error output: `[value, err] = ricemath.mie.size_parameter(radius, wavelength, n_medium)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | real scalar or array, double or single | length | particle radius in your chosen length unit | finite and greater than 0. |
| `wavelength` | real scalar or array, double or single | length (same unit as radius) | vacuum wavelength in the same length unit as radius | finite and greater than 0. |
| `n_medium` | real scalar or array, double or single | dimensionless | dimensionless real index of the surrounding medium | finite and greater than 0. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Size parameter from radius, wavelength and medium index. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.size_parameter(0.5, 0.55, 1);
fprintf('%.12g\n', v);
```

Printed result:

```text
5.71198664289
```

- **Method:** Multiplies radius by two pi and medium index, then divides by vacuum wavelength.

### `relative_index`

- **In plain words:** Compares the optical material of the particle with its surroundings. Use it before a scattering call when you have the particle and medium indices.

- **Call:** `ricemath.mie.relative_index(m, n_medium)`; with an error output: `[value, err] = ricemath.mie.relative_index(m, n_medium)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | complex or real scalar or array, double or single | dimensionless | dimensionless particle complex index | finite nonnegative parts, with modulus greater than 0 and at most 1000. |
| `n_medium` | real scalar or array, double or single | dimensionless | dimensionless real index of the surrounding medium | finite and greater than 0. |

- **Result:** Complex number, double (single when an input is single). Unit: dimensionless. Relative refractive index of a particle in a medium. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.relative_index(1.5 + 0.1i, 1);
fprintf('%.12g %.12g\n', real(v), imag(v));
```

Printed result:

```text
1.5 0.1
```

- **Method:** Divides each particle-index part by the real medium index.

### `cross_section`

- **In plain words:** Turns an efficiency into an effective area. Use it to calculate how strongly one particle affects the light beam.

- **Call:** `ricemath.mie.cross_section(q, radius)`; with an error output: `[value, err] = ricemath.mie.cross_section(q, radius)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | real scalar or array, double or single | dimensionless | dimensionless efficiency | finite and at least 0. |
| `radius` | real scalar or array, double or single | length | particle radius in your chosen length unit | finite and greater than 0. |

- **Result:** Real number, double (single when an input is single). Unit: length squared. Cross section from an efficiency and a radius. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.cross_section(2, 0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.57079632679
```

- **Method:** Multiplies efficiency by the circular outline area.

### `radius_from_size_parameter`

- **In plain words:** Tells you the particle radius for a chosen optical size. Use it when you know the wavelength and surrounding material.

- **Call:** `ricemath.mie.radius_from_size_parameter(x, wavelength, n_medium)`; with an error output: `[value, err] = ricemath.mie.radius_from_size_parameter(x, wavelength, n_medium)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `wavelength` | real scalar or array, double or single | length (same unit as radius) | vacuum wavelength in the same length unit as radius | finite and greater than 0. |
| `n_medium` | real scalar or array, double or single | dimensionless | dimensionless real index of the surrounding medium | finite and greater than 0. |

- **Result:** Real number, double (single when an input is single). Unit: length. Radius from size parameter, wavelength and medium index. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.radius_from_size_parameter(2, 0.55, 1);
fprintf('%.12g\n', v);
```

Printed result:

```text
0.175070437401
```

- **Method:** Inverts the size-parameter definition for radius.

### `wavelength_from_size_parameter`

- **In plain words:** Tells you which vacuum wavelength gives a chosen optical size. Use it to choose light for a particle of known radius.

- **Call:** `ricemath.mie.wavelength_from_size_parameter(x, radius, n_medium)`; with an error output: `[value, err] = ricemath.mie.wavelength_from_size_parameter(x, radius, n_medium)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | real scalar or array, double or single | dimensionless | dimensionless size parameter | finite and greater than 0; no upper input limit. |
| `radius` | real scalar or array, double or single | length | particle radius in your chosen length unit | finite and greater than 0. |
| `n_medium` | real scalar or array, double or single | dimensionless | dimensionless real index of the surrounding medium | finite and greater than 0. |

- **Result:** Real number, double (single when an input is single). Unit: length. Wavelength from size parameter, radius and medium index. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.wavelength_from_size_parameter(2, 0.5, 1);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.57079632679
```

- **Method:** Inverts the size-parameter definition for wavelength.

### `efficiency_from_cross_section`

- **In plain words:** Turns an effective area into an efficiency. Use it to compare results for particles with different radii.

- **Call:** `ricemath.mie.efficiency_from_cross_section(c, radius)`; with an error output: `[value, err] = ricemath.mie.efficiency_from_cross_section(c, radius)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | real scalar or array, double or single | length squared | cross section in the radius length unit squared | finite and at least 0. |
| `radius` | real scalar or array, double or single | length | particle radius in your chosen length unit | finite and greater than 0. |

- **Result:** Real number, double (single when an input is single). Unit: dimensionless. Efficiency from a cross section and a radius. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.efficiency_from_cross_section(3, 0.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
3.81971863421
```

- **Method:** Divides cross section by the circular outline area.

### `mass_extinction_coefficient`

- **In plain words:** Tells you the beam loss per unit mass of particles. Use it when your particle amount is given as a mass.

- **Call:** `ricemath.mie.mass_extinction_coefficient(q_ext, radius, density)`; with an error output: `[value, err] = ricemath.mie.mass_extinction_coefficient(q_ext, radius, density)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q_ext` | real scalar or array, double or single | dimensionless | dimensionless extinction efficiency | finite and at least 0. |
| `radius` | real scalar or array, double or single | length | particle radius in your chosen length unit | finite and greater than 0. |
| `density` | real scalar or array, double or single | mass per length cubed | particle material mass per volume in units consistent with radius | finite and greater than 0. |

- **Result:** Real number, double (single when an input is single). Unit: length squared per mass. Mass extinction coefficient from efficiency, radius and density. With array inputs the result has the shape of the inputs.
- **Errors:**

- `ricemath:mie:invalid_input` (thrown, or in `err.kind_name`): An input breaks a limit above, or an intermediate value or result is not finite. Correct the input that `err.field` names.
- `ricemath:mie:no_value`: a result is not finite. Use inputs that give a finite value.
- A wrong argument count, a wrong type or different array shapes always throw, even with an error output.

- **Example:**

```matlab
v = ricemath.mie.mass_extinction_coefficient(2, 0.5, 2.5);
fprintf('%.12g\n', v);
```

Printed result:

```text
1.2
```

- **Method:** Divides three times extinction efficiency by four times density and radius.

### `version`

- **In plain words:** Tells you which version of the library the gateway holds.

- **Call:** `ricemath.mie.version()`. It has no error output.
- **Inputs:** None.
- **Result:** Character vector, for example `0.1.2`. No unit.
- **Errors:** A call with an argument throws an argument-count error.
- **Example:**

```matlab
disp(ricemath.mie.version())
```

Printed result:

```text
0.1.2
```

- **Method:** Returns the version text of the C library.

Not in this language: Complex::new, Complex::real, Complex::conj, Complex::norm_sqr, Complex::abs, Complex::scale, Complex::is_finite, Float::from_f64, Float::to_f64, Float::abs, Float::min, Float::max, Float::sqrt, Float::cbrt, Float::sin, Float::cos, Float::hypot, Float::is_nan, Float::is_finite, size_parameter_u, size_parameter_propagate, relative_index_u, relative_index_propagate, rayleigh_phase_u, rayleigh_phase_propagate, henyey_greenstein_phase_u, henyey_greenstein_phase_propagate, henyey_greenstein_sample_u, henyey_greenstein_sample_propagate, rayleigh_phase_sample_u, rayleigh_phase_sample_propagate, anomalous_diffraction_q_ext_u, anomalous_diffraction_q_ext_propagate, anomalous_diffraction_q_abs_u, anomalous_diffraction_q_abs_propagate, cross_section_u, cross_section_propagate, radius_from_size_parameter_u, radius_from_size_parameter_propagate, wavelength_from_size_parameter_u, wavelength_from_size_parameter_propagate, efficiency_from_cross_section_u, efficiency_from_cross_section_propagate, mass_extinction_coefficient_u, mass_extinction_coefficient_propagate, rayleigh_q_sca_u, rayleigh_q_sca_propagate, rayleigh_q_abs_u, rayleigh_q_abs_propagate, rayleigh_q_ext_u, rayleigh_q_ext_propagate, rayleigh_q_back_u, rayleigh_q_back_propagate, rayleigh_q_ext_second_order_u, rayleigh_q_ext_second_order_propagate

## Errors

Use `value = ricemath.mie.q_ext(x, m)` to throw on an error, or `[value, err] = ricemath.mie.q_ext(x, m)` to receive it. On success `err` is empty. On error `value` is empty. For coefficients use `[a, b, err]`; both columns are empty on error. An array call returns the first error and no partial results.

- Thrown identifiers: `ricemath:mie:invalid_input`, `ricemath:mie:no_value`, `ricemath:mie:null_pointer`, `ricemath:mie:panic`, `ricemath:mie:unknown_error` (or `ricemath:mie:unknown` for an unknown C kind).
- To catch a thrown error, use `try ... catch err ... end` and read `err.identifier`.
- The error struct has `status` (the C code), `kind_name`, `field`, `reason`, `set` and `message`. The fields `expected`, `found`, `index`, `expected_value` and `found_value` are present only when the matching `set` bits are set.
- Argument count, unsupported type and shape errors always throw, even with an error output. There is no stored last error.

## Number types

- Inputs must be double or single. Integer, logical and sparse inputs give an error.
- If any input is single, all inputs are converted to single and the single-precision C function runs. Otherwise the call uses double. Counts also return that type. Single conversion happens before the core call, so it can change which inputs pass a limit check.
- A complex `m` is an ordinary MATLAB complex number. A real value is allowed (zero imaginary part). The sign convention is `exp(-i omega t)`, so an absorbing index has a positive imaginary part.
- A scalar input broadcasts against an array. Other inputs must have exactly the same shape. Empty arrays keep their shape.
- `coefficients` and `internal_coefficients` need scalar `x` and `m`. The mean functions take real vectors `xs` and `weights` (flattened) and a scalar `m`, and return a scalar.
- Radius and vacuum wavelength use the same length unit. Cross sections use its square.

## Accuracy

The binding adds no calculation. It passes numbers to the Rust core, so each result has the same bits as the Rust result. The test run compares every output element, real part and imaginary part, with direct Rust results.
The Rust core was compared with a 50-digit reference (mpmath) and with scipy and numpy. The comparison covered 23 functions in double and single precision and 16,075 test rows, 522 of them input-error rows.
The largest error is 3.6 times machine epsilon times a scale set by the test row (the value `eps * scale`). It is not a relative error. There is no guarantee of accuracy beyond the compared rows, and there was no comparison with another Mie package. Read [the validation report](https://github.com/ricemath/ricemath-mie/blob/main/docs/validation-report.json) for each function.

The batch functions are available in the Rust library only.

## Measured inputs and uncertainty

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

A plain call is unchanged. Numbers go in, a number comes out, with the same errors, the same class and the same result bits:

```matlab
x = ricemath.mie.size_parameter(0.5, 0.55, 1);    % 5.71198664289
```

To pass a measured input, give a scalar struct with the fields `value` and `std_dev` in place of a number, in the same argument position and under the same function name. The standard deviation is in the unit of the input. Plain numbers in the same call count as exact. The gateway looks at structs only after it finds an argument that is not a number, so a plain call does no extra work. A struct array is an error.

```matlab
r = ricemath.mie.size_parameter(struct('value', 0.5, 'std_dev', 0.01), 0.55, 1);
fprintf('%.12g +- %.12g\n', r.value, r.std_dev);    % 5.71198664289 +- 0.114239732858
```

Side by side:

| Plain call | Measured call |
|---|---|
| `ricemath.mie.size_parameter(0.5, 0.55, 1)` returns a number | `ricemath.mie.size_parameter(struct('value', 0.5, 'std_dev', 0.01), 0.55, 1)` returns a struct with `value`, `std_dev`, `gradient` and `unavailable` |

**Independence.** Every struct is an independent input, and every plain number is exact. The `std_dev` of the result is the square root of the sum of the squares of each gradient times its standard deviation. It holds no correlation term.

The result `value` is the plain result. `gradient` is a row with the partial derivative for each input in argument order; a complex `m` counts as `m_re` then `m_im`, and its `std_dev` may be a real number (used for both parts) or a complex number (real part for `m_re`, imaginary part for `m_im`). `relative_index` returns the structs `re` and `im`, each with `value`, `std_dev` and `gradient`, and one `unavailable`. A `std_dev` that is negative, infinite or NaN throws `ricemath:mie:bad_std_dev` and the message names `std_dev`. An invalid nominal value throws the same error as the plain call.

If a valid input is within two standard deviations of a limit or of a seam, the call returns the full result and `warning` raises `ricemath:mie:near_limit` with the text `near_limit: <input>`. If a seam is too close for a safe result, the affected output is NaN in `value`, `std_dev` and `gradient`, and its reason is in the struct `unavailable`; the other outputs stay normal. If no output is left, the call throws `ricemath:mie:unavailable`.

**Correlated inputs.** Use the gradient with your own covariance matrix `C` (the full covariance matrix, with variances on the diagonal): the variance of the result is `g' C g`.

```matlab
r = ricemath.mie.size_parameter(struct('value', 0.5, 'std_dev', 0.01), ...
                                struct('value', 0.55, 'std_dev', 0.005), 1);
C = [1e-4 1e-5 0; 1e-5 2.5e-5 0; 0 0 0];    % full covariance matrix
g = r.gradient(:);
std_dev = sqrt(g' * C * g);                  % 0.115647256986
```

**One limit.** MATLAB cannot tell a RiceMath `Uncertain` handle that is stored in a plain `double` from any other number. Pass `struct('value', ..., 'std_dev', ...)` records, not the handle, and apply your correlation matrix to the gradient.

These calls cover every function that has an uncertainty form: `size_parameter`, `relative_index`, `cross_section`, `radius_from_size_parameter`, `wavelength_from_size_parameter`, `efficiency_from_cross_section`, `mass_extinction_coefficient`, `rayleigh_q_sca`, `rayleigh_q_abs`, `rayleigh_q_ext`, `rayleigh_q_back`, `rayleigh_q_ext_second_order`, `anomalous_diffraction_q_ext`, `anomalous_diffraction_q_abs`, `rayleigh_phase`, `henyey_greenstein_phase`, `henyey_greenstein_sample` and `rayleigh_phase_sample`. Other functions throw `ricemath:mie:invalid_input` for a struct.

## Release notes

Newest first. This list holds only what a user of this language can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.md).

### Unreleased

- The MATLAB and Octave binding can be built from a checkout. See [the build steps](#install).
- The binding calls the C library, which has single and double precision functions and a complete error detail record.

### Release 0.1.1 (2026-12-08, Rust core)

The Rust core that this binding calls is at version 0.1.1 on crates.io. This binding is not in a package registry. Build it from a checkout.

## Help

Ask a question or report a problem on [the issues page](https://github.com/ricemath/ricemath-mie/issues).

## Technical notes

This part is for maintainers.

### Bits

The gateway performs no scattering formulas. Each output element has the bits of the corresponding C/Rust computation in its selected precision.
The Rust core routes transcendental functions through `libm`. Complex real and imaginary components are copied separately. Single input
conversion happens before the core call; it can change which inputs pass a boundary check. The replay compares both components and every
coefficient, along with C status codes and error details, against direct Rust results. Formatted example output uses `%.12g`; it does not display
all stored bits.

### Lint and tests

`tools/gate.sh` checks generated wrappers with `python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style`, `mh_lint`, and `mh_metric --ci`
over `matlab/`, and lints the C gateway with GCC warnings and its analyzer, plus clang-tidy and cppcheck when installed. The generated namespace
is written by the generator; do not edit it by hand. Lint exceptions must give a reason and use only `% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");`.

The gate builds the gateway and emits direct Rust fixture results, then runs:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-mie-wasm \
  --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_MIE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui \
  --no-window-system --norc --quiet --eval \
  "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` with Octave's `%!test` blocks. They check shapes, precision, errors, all fixture rows, and
generated API coverage. `test_docs.m` checks the script and its output below, reports a changed output line, and checks that the table covers
every `--list` function. `test_pkg.m` builds under a temporary directory and installs, loads, calls, and uninstalls in a fresh Octave process
with temporary package prefixes and list files. `onCleanup` removes its temporary files. No checkout binding path is passed to that process.
Tests run in under one minute.



### Lint and tests


`tools/gate.sh` checks generated wrappers with `python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style`, `mh_lint`, and `mh_metric --ci`
over `matlab/`, and lints the C gateway with GCC warnings and its analyzer, plus clang-tidy and cppcheck when installed. The generated namespace
is written by the generator; do not edit it by hand. Lint exceptions must give a reason and use only `% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");`.

The gate builds the gateway and emits direct Rust fixture results, then runs:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-mie-wasm \
  --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_MIE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui \
  --no-window-system --norc --quiet --eval \
  "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` with Octave's `%!test` blocks. They check shapes, precision, errors, all fixture rows, and
generated API coverage. `test_docs.m` checks the script and its output in Quick start, reports a changed output line, and checks that the index covers every `--list` function. `test_examples.m` runs each function example of this page and compares its printed result with the page. `test_pkg.m` builds under a temporary directory and installs, loads, calls, and uninstalls in a fresh Octave process
with temporary package prefixes and list files. `onCleanup` removes its temporary files. No checkout binding path is passed to that process.
Tests run in under one minute.



---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
