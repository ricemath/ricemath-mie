# MATLAB and Octave

## Status

The `ricemath.mie` functions in `matlab/` wrap the C library through one MEX gateway.
They are not published, including on MATLAB File Exchange. The Octave package contains
native code for the Octave ABI and platform on which the gateway was built; rebuild it
for another host. Octave 8 or later is required. No MATLAB licence is available to the gate.

## Build with Octave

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

`build_pkg(out_dir, mex_file)` returns `ricemath-mie-<version>.tar.gz` under `out_dir`.
The output parent must exist, and the output directory must be outside the checkout.
The builder stages the MATLAB sources, generated namespace, prebuilt gateway, DESCRIPTION,
INDEX (from `tools/matlab/gen_mex.py --list`), and both licences there. It removes its
staging directory on return, including on error. It does not compile or write into the tree.
Python 3 is needed to generate INDEX. Package installation requires only Octave and the
matching binary. To use the installed package alone, remove the three checkout binding
paths before loading, or start a fresh Octave and run `pkg load ricemath-mie`.
Use `pkg uninstall -local ricemath-mie` to remove the local installation.

## Build with MATLAB

Build the C static library first. On Linux, from the repository root in MATLAB:

```matlab
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_mie_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_mie_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

The gateway uses the separate complex API (`-R2017b`). The MATLAB `mex` build and
`checkcode` are owner steps (D54), not run by the gate: no MATLAB licence is available.
The Octave tarball is not a MATLAB installer; use MATLAB's own compiled MEX file.

## API

All calls below are in `ricemath.mie`. Each numeric function has two C exports:
`rm_mie_<name>` for double and `rm_mie_<name>_f32` for single. The table uses `[ _f32 ]`
as notation for that optional suffix (without spaces). The gateway allocates C work
buffers and output arrays; MATLAB callers do not pass pointers, lengths, `out`, or `detail`.
The table lists the returned values; numeric outputs are arrays, not structs.

`x` is the dimensionless size parameter, `m` the complex particle index relative to the
medium, and `mu = cos(theta)`. The convention is `exp(-i omega t)`, so absorbing indices
have positive imaginary parts. Radius and vacuum wavelength use the same length unit;
cross sections use its square. See [C input rules](c-api.md#input-rules) for domains.

Inputs must be double or single (not integer, logical or sparse). If any input is single,
all numeric inputs are converted to single and the `_f32` export is used; otherwise the
call uses double. Counts also return that floating type. Complex `m` uses ordinary MATLAB
complex numbers, including real values with zero imaginary part. Scalar inputs broadcast
against arrays; nonscalar inputs must have exactly the same shape. Empty arrays preserve
shape. Coefficient calls require scalar `x, m` and return complex columns. Weighted means
take real vectors `xs, weights` and scalar `m`, and return a scalar; vectors are flattened.

Use `value = ricemath.mie.q_ext(x, m)` to throw on a C error, or
`[value, err] = ricemath.mie.q_ext(x, m)` to receive it. On success `err` is empty; on
error `value` is empty. For coefficients, use `[a, b]` or `[a, b, err]`; both columns
are empty on error. An array call returns the first error, without partial results.
Argument count, unsupported type, and shape errors always throw, even with an error output.
`version()` returns a character vector and has no error-output form.

Thrown identifiers are `ricemath:mie:invalid_input`, `ricemath:mie:no_value`,
`ricemath:mie:null_pointer`, `ricemath:mie:panic`, and `ricemath:mie:unknown_error`
(or `ricemath:mie:unknown` for an unknown C kind). Error structs contain `status`
(the C code), `kind`, `kind_name`, `field`, `reason`, `set`, and `message`.
Numeric detail fields `expected`, `found`, `index`, `expected_value`, and `found_value`
are present only when the corresponding `set` bits are set. C argument positions in
`status` include the C buffers that the gateway manages. There is no stored last error.

| C export (optional suffix) | MATLAB call | Arguments | Result |
|---|---|---|---|
| `rm_mie_amplitude_s1[_f32]` | `ricemath.mie.amplitude_s1(x, m, mu)` | `x, m, mu` | Complex: Perpendicular complex scattering amplitude at cosine mu. |
| `rm_mie_amplitude_s2[_f32]` | `ricemath.mie.amplitude_s2(x, m, mu)` | `x, m, mu` | Complex: Parallel complex scattering amplitude at cosine mu. |
| `rm_mie_anomalous_diffraction_q_abs[_f32]` | `ricemath.mie.anomalous_diffraction_q_abs(x, m)` | `x, m` | Real: Absorption efficiency in the anomalous diffraction approximation. |
| `rm_mie_anomalous_diffraction_q_ext[_f32]` | `ricemath.mie.anomalous_diffraction_q_ext(x, m)` | `x, m` | Real: Extinction efficiency in the anomalous diffraction approximation. |
| `rm_mie_asymmetry[_f32]` | `ricemath.mie.asymmetry(x, m)` | `x, m` | Real: Mean scattering cosine. |
| `rm_mie_back_amplitude[_f32]` | `ricemath.mie.back_amplitude(x, m)` | `x, m` | Complex: Backward complex scattering amplitude. |
| `rm_mie_coefficients[_f32]` | `ricemath.mie.coefficients(x, m)` | `x, m` | Complex columns `a, b`: Mie coefficients a_n, b_n; out gets n_max. |
| `rm_mie_cross_section[_f32]` | `ricemath.mie.cross_section(q, radius)` | `q, radius` | Real: Cross section from an efficiency and a radius. |
| `rm_mie_efficiency_from_cross_section[_f32]` | `ricemath.mie.efficiency_from_cross_section(c, radius)` | `c, radius` | Real: Efficiency from a cross section and a radius. |
| `rm_mie_forward_amplitude[_f32]` | `ricemath.mie.forward_amplitude(x, m)` | `x, m` | Complex: Forward complex scattering amplitude. |
| `rm_mie_henyey_greenstein_phase[_f32]` | `ricemath.mie.henyey_greenstein_phase(g, mu)` | `g, mu` | Real: Henyey-Greenstein phase function at cosine mu for asymmetry g. |
| `rm_mie_henyey_greenstein_sample[_f32]` | `ricemath.mie.henyey_greenstein_sample(g, u)` | `g, u` | Real: Henyey-Greenstein scattering cosine sampled from u for asymmetry g. |
| `rm_mie_internal_coefficients[_f32]` | `ricemath.mie.internal_coefficients(x, m)` | `x, m` | Complex columns `c, d`: Internal field coefficients c_n, d_n; out gets n_max. |
| `rm_mie_lidar_ratio[_f32]` | `ricemath.mie.lidar_ratio(x, m)` | `x, m` | Real: Lidar ratio, extinction over backscatter. |
| `rm_mie_linear_polarization[_f32]` | `ricemath.mie.linear_polarization(x, m, mu)` | `x, m, mu` | Real: Degree of linear polarization, positive perpendicular to the scattering plane. |
| `rm_mie_mass_extinction_coefficient[_f32]` | `ricemath.mie.mass_extinction_coefficient(q_ext, radius, density)` | `q_ext, radius, density` | Real: Mass extinction coefficient from efficiency, radius and density. |
| `rm_mie_mean_q_abs[_f32]` | `ricemath.mie.mean_q_abs(xs, weights, m)` | `xs, weights, m` | Real: Weighted mean absorption efficiency over the sizes xs. |
| `rm_mie_mean_q_ext[_f32]` | `ricemath.mie.mean_q_ext(xs, weights, m)` | `xs, weights, m` | Real: Weighted mean extinction efficiency over the sizes xs. |
| `rm_mie_mean_q_sca[_f32]` | `ricemath.mie.mean_q_sca(xs, weights, m)` | `xs, weights, m` | Real: Weighted mean scattering efficiency over the sizes xs. |
| `rm_mie_mueller_s11[_f32]` | `ricemath.mie.mueller_s11(x, m, mu)` | `x, m, mu` | Real: Mueller intensity element S11 at cosine mu. |
| `rm_mie_mueller_s12[_f32]` | `ricemath.mie.mueller_s12(x, m, mu)` | `x, m, mu` | Real: Mueller element S12 at cosine mu. |
| `rm_mie_mueller_s33[_f32]` | `ricemath.mie.mueller_s33(x, m, mu)` | `x, m, mu` | Real: Mueller element S33 at cosine mu. |
| `rm_mie_mueller_s34[_f32]` | `ricemath.mie.mueller_s34(x, m, mu)` | `x, m, mu` | Real: Mueller element S34 at cosine mu. |
| `rm_mie_phase_function[_f32]` | `ricemath.mie.phase_function(x, m, mu)` | `x, m, mu` | Real: Phase function at cosine mu, with integral 1 over the sphere. |
| `rm_mie_q_abs[_f32]` | `ricemath.mie.q_abs(x, m)` | `x, m` | Real: Absorption efficiency. |
| `rm_mie_q_back[_f32]` | `ricemath.mie.q_back(x, m)` | `x, m` | Real: Backscattering efficiency. |
| `rm_mie_q_ext[_f32]` | `ricemath.mie.q_ext(x, m)` | `x, m` | Real: Extinction efficiency. |
| `rm_mie_q_ext_optical_theorem[_f32]` | `ricemath.mie.q_ext_optical_theorem(x, m)` | `x, m` | Real: Extinction efficiency from the optical theorem. |
| `rm_mie_q_pr[_f32]` | `ricemath.mie.q_pr(x, m)` | `x, m` | Real: Radiation pressure efficiency. |
| `rm_mie_q_sca[_f32]` | `ricemath.mie.q_sca(x, m)` | `x, m` | Real: Scattering efficiency. |
| `rm_mie_radius_from_size_parameter[_f32]` | `ricemath.mie.radius_from_size_parameter(x, wavelength, n_medium)` | `x, wavelength, n_medium` | Real: Radius from size parameter, wavelength and medium index. |
| `rm_mie_rayleigh_phase[_f32]` | `ricemath.mie.rayleigh_phase(mu)` | `mu` | Real: Rayleigh phase function at cosine mu. |
| `rm_mie_rayleigh_phase_sample[_f32]` | `ricemath.mie.rayleigh_phase_sample(u)` | `u` | Real: Rayleigh scattering cosine sampled from u. |
| `rm_mie_rayleigh_q_abs[_f32]` | `ricemath.mie.rayleigh_q_abs(x, m)` | `x, m` | Real: Rayleigh absorption efficiency. |
| `rm_mie_rayleigh_q_back[_f32]` | `ricemath.mie.rayleigh_q_back(x, m)` | `x, m` | Real: Rayleigh backscattering efficiency. |
| `rm_mie_rayleigh_q_ext[_f32]` | `ricemath.mie.rayleigh_q_ext(x, m)` | `x, m` | Real: Rayleigh extinction efficiency. |
| `rm_mie_rayleigh_q_ext_second_order[_f32]` | `ricemath.mie.rayleigh_q_ext_second_order(x, m)` | `x, m` | Real: Rayleigh extinction efficiency with the second-order term. |
| `rm_mie_rayleigh_q_sca[_f32]` | `ricemath.mie.rayleigh_q_sca(x, m)` | `x, m` | Real: Rayleigh scattering efficiency. |
| `rm_mie_relative_index[_f32]` | `ricemath.mie.relative_index(m, n_medium)` | `m, n_medium` | Complex: Relative refractive index of a particle in a medium. |
| `rm_mie_single_scattering_albedo[_f32]` | `ricemath.mie.single_scattering_albedo(x, m)` | `x, m` | Real: Single scattering albedo. |
| `rm_mie_size_parameter[_f32]` | `ricemath.mie.size_parameter(radius, wavelength, n_medium)` | `radius, wavelength, n_medium` | Real: Size parameter from radius, wavelength and medium index. |
| `rm_mie_terms[_f32]` | `ricemath.mie.terms(x)` | `x` | Real: Number of terms of the series for size parameter x. |
| `rm_mie_version` | `ricemath.mie.version()` | None | Character vector: Version of the library, as a character vector. |
| `rm_mie_wavelength_from_size_parameter[_f32]` | `ricemath.mie.wavelength_from_size_parameter(x, radius, n_medium)` | `x, radius, n_medium` | Real: Wavelength from size parameter, radius and medium index. |
| `rm_mie_work_len[_f32]` | `ricemath.mie.work_len(x)` | `x` | Real: Length of the work buffer for size parameter x. |

The C helpers `rm_mie_error_kind` and `rm_mie_error_kind_name` are reflected in error
structs rather than exposed as separate MATLAB calls. `version` has no `_f32` twin.

## Bits

The gateway performs no scattering formulas. Each output element has the bits of the
corresponding C/Rust computation in its selected precision. The Rust core routes
transcendental functions through `libm`. Complex real and imaginary components are
copied separately. Single input conversion happens before the core call; it can change
which inputs pass a boundary check. The replay compares both components and every
coefficient, along with C status codes and error details, against direct Rust results.
Formatted example output uses `%.12g`; it does not display all stored bits.

## Lint and tests

`tools/gate.sh` checks generated wrappers with `python3 -I tools/matlab/gen_mex.py --check`,
runs `mh_style`, `mh_lint`, and `mh_metric --ci` over `matlab/`, and lints the C gateway
with GCC warnings and its analyzer, plus clang-tidy and cppcheck when installed.
The generated namespace is written by the generator; do not edit it by hand.
Lint exceptions must give a reason and use only
`% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`.

The gate builds the gateway and emits direct Rust fixture results, then runs:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-mie-wasm \
  --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_MIE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui \
  --no-window-system --norc --quiet --eval \
  "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` runs every `test_*.m` with Octave's `%!test` blocks.
They check shapes, precision, errors, all fixture rows, and generated API coverage.
`test_docs.m` checks the script and its output below, reports a changed output line,
and checks that the table covers every `--list` function. `test_pkg.m` builds under a
temporary directory and installs, loads, calls, and uninstalls in a fresh Octave process
with temporary package prefixes and list files. `onCleanup` removes its temporary files.
No checkout binding path is passed to that process. Tests run in under one minute.

## Example

Run from the repository root after the `addpath` setup above:
`eval(fileread('matlab/examples/example.m'))`. Five typical calls cover physical helpers,
efficiency, amplitude, phase, and Rayleigh modules; the last call shows a returned error.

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
