# Changelog

## Unreleased

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_mie.h`, every function in f64 and f32, an optional caller error detail struct, not published).
- `Complex<T>` is `#[repr(C)]` (the C struct `rm_mie_complex`).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/mie`, private, not published); every fixture row replays under Node with the bits of the native build.
- Python package `python/ricemath_mie` (ctypes over the C library, standard library only, not published); every fixture row replays with the bits of the Rust core.

## 0.1.0 (not yet published)

Release 0.1 is ready for the owner. Nothing is on crates.io. The crate keeps `publish = false`.

Functions of release 0.1:

- `terms`: the number of terms `n_max` of the Mie series.
- `work_len`: the length `2 n_max` of the work slice.
- `coefficients`: the Mie coefficients `a_n` and `b_n` of a homogeneous sphere.
- `q_ext`, `q_sca`, `q_abs`: the extinction, scattering and absorption efficiencies.
- `asymmetry`: the asymmetry parameter `g`.
- `q_pr`: the radiation pressure efficiency.
- `q_back`: the backscattering efficiency.
- `amplitude_s1`, `amplitude_s2`: the amplitude functions `S1` and `S2`.
- `mueller_s11`, `mueller_s12`, `mueller_s33`, `mueller_s34`: the Mueller matrix elements.
- `phase_function`: the phase function.
- `linear_polarization`: the degree of linear polarization.
- `rayleigh_q_sca`, `rayleigh_q_abs`, `rayleigh_q_ext`: the Rayleigh (small-sphere) efficiencies.
- `size_parameter`, `relative_index`, `cross_section`: helpers from physical quantities.

Validation report: `docs/validation-report.json` records the largest route O error of each of those
functions for `f64` and `f32`. `examples/validation_report.rs` writes the report, and `tools/gate.sh`
compares the committed file with a fresh run.

Also in this release:

- Repository seeded from the ricemath-cosmo and ricemath-fluid-compressible seeds (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), the `Complex` type (Smith's division), `Error`
  with the input checks and the limits `MIN_SIZE_PARAMETER`, `MAX_SIZE_PARAMETER`, `MAX_INDEX_MODULUS`,
  and the crate-internal downward recurrence of the logarithmic derivative (no allocation).
- Oracle fixtures for every function (mpmath at 50 digits, an independent mpmath route, and scipy or
  numpy), with fixture and spec checks in the gate.
