# Release notes

## Unreleased

<!-- parts -->
- Gate: when `gprbuild` is not installed, the Ada build and the Ada AUnit tests fail with an error that names `gprbuild` and says to install it, in place of a skipped step. gnatformat, gnatcheck and gnatprove still skip when they are missing.
- R: `r/src/Makevars` links the static library `libricemath_mie_capi.a` (then `-ldl -lpthread -lm`) in place of the shared library with an rpath, so the installed package loads after the build folder is gone. The README no longer asks for `LD_LIBRARY_PATH`. `r/tests/testthat/test-readme-examples.R` runs the R examples of `r/README.md` in order.
- Pages: Kotlin, PHP, Swift and Visual Basic have a page that says the package is in preparation, and the Languages line links to it.

- C library: the shared library no longer names a folder of the build machine. On Linux it has the name `libricemath_mie_capi.so`, and on macOS its install name is `@rpath/libricemath_mie_capi.dylib`, so a program that is linked with it starts on another machine that has the library in the same place.

- Perl: `perl/LICENSE` has the full text of the Apache License, Version 2.0 (`LICENSE-APACHE`) in place of the pointer to it, and `perl/t/23-licence.t` checks that the file has both licence texts.

- Release: the source package job in `wheels.yml` no longer copies `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/`; `tools/python/build_sdist.sh` moves the copies out while `maturin sdist` runs and puts them back on exit. The gate checks that each file is in the archive once and that no workflow runs `maturin sdist` directly.

- Licences: `NOTICE` ends with the licence texts of each crate that a compiled package contains (`tools/third_party_notices.py --write`; the gate runs `--check`). The wheel carries `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`, each equal to the root file. `libm` is MIT only.
- CI: every `cross test` step of the job `emulated` in `release-ci.yml` gets `CROSS_CONFIG` (the job `env`), so the native runner of `.github/cross.toml` is used for s390x and powerpc64le. The gate checks this with `tools/check_cross_settings.py`. The QEMU handler step already runs before the first `cross test`. This run did not start the workflow (no network); the platform run is the proof.
- Tests: the README examples test skips with a printed `skipped:` line when `rustc -vV` names another processor or system than this program (the gate turns a skip into a failure), finds the library in the profile folder above the test program before `CARGO_TARGET_DIR`, and fails with the searched folders instead of unwrapping. No result changed.
- Tests: the gate and the platform runs (`release-ci.yml`) run the tests of the crate package in an empty folder with only build tools on the PATH; 17 tests that read repository files or start python3 stay out of the package (`Cargo.toml` `include`) and run in the repository.
- Tests: the wasm test `names_and_version` compares the text of the C string `kind_name(100)` with `CStr::from_ptr`, not its address (two equal C strings do not always share an address). No result changed.
- Gate: the Ada coding rules check (gnatcheck) runs when its folder `$HOME/.local/opt/gnatcheck/gate-bin` exists, and any finding or unknown rule makes the gate red. A missing AUnit is an error when gprbuild is found. The rules file uses the four rules in the exact form, with the complexity limit at 20.
- Rust API change (for release 0.2.0): `ricemath_mie::uncertain::Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` are now the shared types of `ricemath_core::measured` (dependency alias `num_core`, the checked copy in `vendor/generated/num-core/` until version 0.1.3 is published), exported again at the same paths, with `Fraction`. `Measured::new` now gives the shared `num_core::measured::UncertainError`; `UncertainError` of this library has `From` for it with the same texts. `WarningKind` has one more variant, `OutsideCalibration`. Results, warnings, error texts and the C, wasm and Python interfaces are unchanged.
- CI: the gate workflow runs on pushes to `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches no longer start it on each push, and a newer run cancels an older one except for tags and release branches.

- C#: the 18 uncertainty-scope methods have an overload with the same name that takes `Measured(value, stdDev)` inputs and returns a `MeasuredResult` (`Value`, `StdDev`, `Gradient`, `Warnings`, `IsAvailable`); methods with the ending `Propagate` take spans and a correlation matrix. `MieErrorKind` has `BadStdDev`, `BadCorrelation` and `Unavailable`. Plain calls are unchanged.
- Docs: new guide page `docs/guide/numbers-with-an-uncertainty.md` explains numbers with an uncertainty; the README and each language page link to it, and `docs/pages/functions.md` has a table of the 18 functions that have an uncertain form. Plain calls are unchanged.
- Ada: `mean_q_ext`, `mean_q_abs` (`Ricemath_Mie.Efficiency.Mean_Q_Ext`, `Mean_Q_Abs`) and `anomalous_diffraction_q_ext`, `anomalous_diffraction_q_abs` (`Ricemath_Mie.Anomalous_Diffraction.Q_Ext`, `Q_Abs`) were already in Ada; the Ada page no longer lists them as missing, and `tests/ada_coverage.rs` maps their names.
- Excel XLL: 18 new functions with the ending `_U` (`MIE.SIZE_PARAMETER_U`, `MIE.RAYLEIGH_Q_EXT_U` and 16 more) give value, std_dev and note from inputs with a standard deviation; the harness checks them against the C functions and the page lists them.
- Excel: the add-in and the XLL have 18 functions with the suffix `_U` (for example `MIE.SIZE_PARAMETER_U`). They take the inputs of the plain function, then one standard deviation for each input, and return a row of value, std_dev and note. The plain functions do not change.
- MATLAB: the 18 uncertainty-scope functions accept scalar `struct('value', ..., 'std_dev', ...)` inputs and return `value`, `std_dev`, `gradient` and `unavailable`; the warning id is `ricemath:mie:near_limit`; plain calls are unchanged.
- Ada: `Ricemath_Mie.Physical` adds `Size_Parameter`, `Efficiency_From_Cross_Section` and `Mass_Extinction_Coefficient`; `tests/ada_coverage.rs` compares the Rust function list with the Ada list and names a reason for each function that Ada does not have yet.
- Python: `wheels.yml` builds a source package (no built C library inside) and wheels for free-threaded CPython 3.14t as `extra-` artifacts; they are not published.
- C release: archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 (Linux and Windows); the normal archives stay baseline.
- Ada: `Ricemath_Mie.Physical` (`Relative_Index`, `Cross_Section`, `Radius_From_Size_Parameter`, `Wavelength_From_Size_Parameter`) and `Ricemath_Mie.Sampling` (`Henyey_Greenstein_Phase`, `Henyey_Greenstein_Sample`, `Rayleigh_Phase`, `Rayleigh_Phase_Sample`) are new; the Ada uncertainty forms of these eight are not offered yet.
- Ada: `Cross_Section`, `Efficiency_From_Cross_Section` (new plain call), `Henyey_Greenstein_Phase` and `Henyey_Greenstein_Sample` have `Measured` overloads. `tools/ada_uncertainty_coverage.py` lists the C uncertainty functions that have no Ada form (`--check` is not in the gate yet).
- Ada: new package `Ricemath_Mie.Anomalous_Diffraction` with `Q_Ext` and `Q_Abs` (plain calls and `Measured` overloads, with optional correlation). `tools/ada_uncertainty_coverage.py` now lists no missing function.
- Perl: the 18 uncertainty-scope functions accept `{ value => ..., std_dev => ... }` records and return `value`, `std_dev` and `gradient`; plain calls are unchanged.

Add COBOL -U entries in `cobol/copy/RMUNCERT.cpy` for every in-scope function: measured inputs in plain order, arrays by reference to the C `_propagate` functions, gradients, per-output note fields and the note text call. Add `cobol/example/uncertain.cob`, `cobol/test/uncertainty.cob` (replays `tests/data/uncertain_reference.tsv`) and `cobol/README.md`. The plain calls do not change.

Add Fortran measured generic interfaces in the module `ricemath_mie_uncertain`: same-name generics for the
in-scope functions that take `mie_measured` inputs in plain order and an optional correlation matrix, call the
C `_propagate` functions, and return value, standard deviation, full gradient and a per-output note, with
`mie_note_text`. The plain calls do not change.

Add Go replay tests of the uncertainty reference table and an Uncertainty section in docs/go.md. Plain Go calls are unchanged.

Add Ada uncertainty overloads of the five `Rayleigh` functions: `Measured` inputs (`Value`, `Std_Dev`),
results with the full gradient and a per-output `Note`, an optional correlation matrix, and `Image`
(package `Ricemath_Mie.Uncertain`). The plain Ada calls are unchanged.

Add C measured calls `rm_mie_<name>_u` and `rm_mie_<name>_f32_u` for every in-scope function of
docs/uncertainty-scope.md, declared in the optional header `ricemath_mie_uncertain.h`. Real inputs
become `rm_measured`, results `rm_measured_out` (value, std_dev, note); read the note also after
status 0. The plain header and the plain calls are unchanged.

Pin plain Rust and C signatures and scalar result bits in both precisions.
Add dependency-free scalar timings and a source-based uncertainty scope survey
with 50-digit seam calculations. The plain library API and implementation are unchanged.

Add Rust `_u` and `_propagate` forms for the helpers of `physical` (cross section, radius and
wavelength from the size parameter, efficiency from a cross section, mass extinction coefficient)
and for the five Rayleigh efficiencies. The value keeps the bits of the plain result.

These interfaces are available in this repository for builds from a checkout:

- The C interface provides static and shared libraries, a generated header, and single and double precision functions. Each call can fill a caller-owned error detail structure.
- `Complex<T>` has a C-compatible layout with the real part first.
- The Go port uses the Go standard library. Build it from a checkout as described in [the Go guide](docs/go.md); `go get` is not available yet.
- Perl, MATLAB and Octave, and both Excel interfaces can be built from a checkout. See the [Perl](docs/perl.md), [MATLAB and Octave](docs/matlab.md), [Excel Office add-in](docs/excel.md), and [Excel XLL add-in](docs/excel-xll.md) guides.

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `rayleigh_q_sca_batch`, `rayleigh_q_abs_batch` and `rayleigh_q_ext_batch` for Rayleigh scattering, absorption and extinction. `batch_kernel` gives the name of the kernel.
  Each lane keeps the scalar result bits and errors. Wrong lengths give the error `BatchError` and leave all outputs unchanged.
- No change to the other functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-24
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## Python 0.1.2 (2026-12-14)

Add Rust batch functions for Rayleigh scattering, absorption, and extinction.
Each lane keeps the scalar result bits and errors. Wrong lengths leave all outputs unchanged.

Add the cargo feature `simd` (off by default): AVX2 kernels of the batch functions with a run-time
check of the processor. Results keep the bits of the scalar functions.
Without the feature the crate has no unsafe code.

Add ARM64 NEON batch kernels for two f64 lanes or four f32 lanes.
The gate requires the ARM64 cross tools and tests scalar bit equality under QEMU.

## Rust 0.1.1 (2026-12-08)

The `ricemath-mie` package is available from crates.io at version 0.1.1.
It provides the sphere-scattering functions described below for `f32` and `f64`.

## Rust 0.1.0 (2026-12-08)

The first Rust release calculates how a sphere redirects and absorbs light.

- Find beam loss, scattering, absorption, and backward return with `q_ext`, `q_sca`, `q_abs`, and `q_back`.
- Find the mean direction of scattered light with `asymmetry`.
- Estimate the push from light with `q_pr`.
- Find wave strength and timing at a chosen direction with `amplitude_s1` and `amplitude_s2`.
- Calculate intensity and polarization with `mueller_s11`, `mueller_s12`, `mueller_s33`, `mueller_s34`, `phase_function`, and `linear_polarization`.
- Use `rayleigh_q_sca`, `rayleigh_q_abs`, and `rayleigh_q_ext` for small-sphere estimates.
- Convert measured quantities with `size_parameter`, `relative_index`, and `cross_section`.
- Get the separate wave contributions with `coefficients`. Size output and temporary memory with `terms` and `work_len`.

The library supports single and double precision through `Float`.
`Complex` holds the real and imaginary parts of an index or amplitude.
Functions report invalid inputs through `Error`.
Callers supply memory for temporary values, so the library needs no memory allocation.
Build without the default `std` feature to use the library in a `no_std` program.

## Python 0.1.1 (2026-12-11)

Install `pyrmathmie` from PyPI to use the sphere-scattering calculations from Python.
The Python interface calls the C library and returns the same result bits as the Rust core.

## JavaScript 0.1.1 (2026-12-11)

Install `@ricemath/mie` from npm to use the calculations from JavaScript or TypeScript.
The JavaScript wrapper calls the WebAssembly module.
It supports single and double precision.
