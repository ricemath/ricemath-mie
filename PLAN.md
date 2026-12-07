# PLAN: ricemath-mie

Status 2026-12-01: all rows of release 0.1 are done; the owner publishes. Nothing is on crates.io yet
(`publish = false`). A row key is written here by its tail (the service adds the project prefix `MIE-`).
Plan source: the owner's `ricemathplan` directory (domains/wave-acoustics-optics.md row WAVE-4;
08-owner-decisions.md; 14-citations-and-validation.md).

## Scope of release 0.1

Mie scattering of a plane wave by a homogeneous sphere, for `f32` and `f64`:

- The Mie coefficients `a_n`, `b_n` with stable recurrences, the number of terms by a stated rule, and the
  work rule (seed).
- The extinction, scattering, absorption and backscattering efficiencies, the asymmetry parameter `g` and the
  radiation pressure efficiency.
- The amplitude functions `S1`, `S2` at a scattering angle, the elements `S11`, `S12`, `S33`, `S34` of the
  Mueller matrix, the phase function (normalized to 1 over the sphere) and the degree of linear polarization.
- The small-sphere (Rayleigh, dipole) closed forms of the efficiencies.
- Helpers from physical quantities: the size parameter, the relative index, a cross section from an
  efficiency.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation (the caller gives the work slices); no unsafe
code; `publish = false` until the owner publishes; no dependency on another ricemath crate (a private git
dependency cannot be fetched by the offline gate); dependency `libm` only, no dev-dependency.

Adjustments to the recommended scope and to the plan row (2026-11-30):

1. The coated sphere is not in 0.1. Its coefficients need their own stable ratio forms (the plain formulas
   overflow for an absorbing shell), their own oracle and their own hard cases; no source of a stable form was
   read. It is the first row of a later release.
2. The plan row says "uses NUM-1 Bessel". The crate writes its own Riccati-Bessel recurrences (`src/bessel.rs`,
   `src/coefficients.rs`): a dependency on another ricemath crate is not allowed now, and the Mie series needs
   only the recurrences, not general Bessel functions.
3. The number of terms is `n_max = floor(x + 8 x^(1/3) + 3)`, not Wiscombe's `x + 4 x^(1/3) + 2` (design point
   C6): with Wiscombe's constants the generator measured a truncation error up to `3e-7` of `q_back` at
   `x = 2000` and `6e-11` of `q_ext` of a metal sphere, far above the rounding error of `f64`.
4. The size parameter has a stated range `[2^-20, 1e4]` and the index modulus a limit of 1000. Below `2^-20`
   the small-sphere functions of the module `rayleigh` apply; above `1e4` the fixtures have no rows.
5. The amplitude functions are two functions (`amplitude_s1`, `amplitude_s2`), and each Mueller element is one
   function, so that each public function has its own fixture rows. A crate-internal `amplitudes` gives both
   in one pass to the later rows.
6. No independent Mie package is a validation route: miepython (MIT) and Wiscombe's MIEV0 are not installed
   where the fixtures were made, and nothing was downloaded. Route S of the generator (another algorithm for
   the same quantities in mpmath) takes that place; route X uses the spherical Bessel functions of scipy.

Implemented after the first plan (specs `status: implemented`): the internal field coefficients `c_n`, `d_n`
(`coefficients::internal_coefficients`, one pass, caller slices); the inverse of the cumulative phase function for
the Henyey-Greenstein and Rayleigh phase functions (`henyey_greenstein_sample`, `rayleigh_phase_sample`; closed
form, one uniform number in, `mu` out; no inverse for the Mie phase function); size-distribution means over
caller-given quadrature nodes and weights (`mean_q_ext`, `mean_q_sca`, `mean_q_abs`; no node generation, no
integration error estimate). Precision rule: every operation runs in the type of the input (`f32` or `f64`),
except the term count, which is computed in `f64`.

Later, not in 0.1: the coated sphere; the Debye series; non-spherical particles (T-matrix); unit types; the Python
package (its own repository); calculator pages; other languages; a comparison with miepython values (when a
session with that package makes them); the platform matrix of the owner decision of 2026-11-28 (a row of its
own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `NAN`, `EPSILON`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations the functions need (`abs`, `min`, `max`, `sqrt`, `cbrt`, `sin`, `cos`, `hypot`, conversions `from_f64`, `to_f64`). All of them except `abs`, `min`, `max` go through `libm`. |
| C2 | Conventions. The time factor is `exp(-i omega t)`: the refractive index of the sphere relative to the medium is `m = m_re + i m_im` with `m_im >= 0` for an absorbing sphere. The size parameter is `x = 2 pi r n_medium / wavelength` (wavelength in vacuum). `psi_n(x) = x j_n(x)`, `chi_n(x) = -x y_n(x)`, `xi_n = psi_n - i chi_n`, `D_n(z) = psi_n'(z) / psi_n(z)`. An efficiency is a cross section over `pi r^2`. The scattering angle is given as `mu = cos(theta)` (1: forward). `S1` is the amplitude for the electric field at right angles to the scattering plane, `S2` parallel to it. The crate has no unit: the helpers of `physical` take lengths in one unit of the caller. |
| C3 | `Complex<T>` (public fields `re`, `im`): `new`, `real`, `conj`, `norm_sqr`, `abs` (`hypot`), `scale`, `is_finite`, `+`, `-`, `*`, `/` (Smith's algorithm), unary `-`. `tools/oracle/mirror.py` follows each operation in the same order. |
| C4 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` and `NoValue { reason }`. Input rules, checked first, in the order of the arguments (`x`, `m`, `mu`, then the slices): `x` finite in `[2^-20, 1e4]` (`MIN_SIZE_PARAMETER`, `MAX_SIZE_PARAMETER`); `m` with both parts finite and at least 0, `0 < |m| <= 1000` (`MAX_INDEX_MODULUS`); `mu` finite in `[-1, 1]`; a work slice at least `work_len(x) = 2 terms(x)` complex values (names `work`, or `a` and `b` for `coefficients`). The small-sphere functions take any finite `x > 0`. The helpers of `physical`: `radius`, `wavelength`, `n_medium` finite and greater than 0, `q` finite and at least 0. `NoValue`: a result that is not finite. Helpers: `crate::error::{check_x, check_m, check_mu, check_positive, check_non_negative, check_len, value, complex_value}`. |
| C5 | The work layout: `crate::coefficients::fill_work(x, m, work)` checks `x`, `m`, `work` and writes `a_n` to `work[n - 1]` and `b_n` to `work[n_max + n - 1]`; it returns `n_max`. Every function of the series calls it (or `crate::amplitude::amplitudes`, which calls it). |
| C6 | The Mie coefficients (`src/coefficients.rs`): `a_n = ((D_n(mx)/m + n/x) psi_n - psi_(n-1)) / ((D_n(mx)/m + n/x) xi_n - xi_(n-1))`, `b_n` the same with `m D_n(mx)`. `n_max = floor(x + 8 x^(1/3) + 3)` in `f64`: the terms after it change no function of the fixtures by more than about `1e-18` of its value (measured by the generator for `x <= 2000`; the rule has the form of Wiscombe's rule with larger constants). `D_n(mx)` by the downward recurrence `D_(n-1) = n/z - 1/(D_n + n/z)` from `D = 0` at `max(n_max, ceil(abs(mx))) + ceil(8 abs(mx)^(1/3)) + 16` (with `+16` only, the start error reached `1e20` eps at `x = 1e4` for a real index). `chi_n` by the upward recurrence (stable). `psi_n` by the upward recurrence up to `n = floor(x)` and above it by the ratio `psi_n = psi_(n-1) / (D_n(x) + n/x)` with `D_n(x)` from the same downward recurrence: the upward recurrence above `x` loses about `log10(chi_n / psi_n)` digits (at `x = 1e-6` all of them; `tests/replay_guard.rs` proves that the fixtures reject it). |
| C7 | The sums of the efficiencies, in one loop over `n = 1..=n_max` with `c = 2n + 1`: `s_ext = sum c Re(a_n + b_n)`, `s_sca = sum c (|a_n|^2 + |b_n|^2)`; `q_ext = 2 s_ext / x^2`, `q_sca = 2 s_sca / x^2`, `q_abs = 2 (s_ext - s_sca) / x^2`; `q_back = |sum c (-1)^n (a_n - b_n)|^2 / x^2`; `G = sum [n(n+2)/(n+1) Re(a_n a*_(n+1) + b_n b*_(n+1)) + c/(n(n+1)) Re(a_n b*_n)]` (the first part for `n < n_max`), `g = 2 G / s_sca`, `q_pr = 2 (s_ext - 2 G) / x^2`. Each stub doc gives the exact operations. |
| C8 | Angles: `pi_0 = 0`, `pi_1 = 1`, `pi_n = ((2n-1) mu pi_(n-1) - n pi_(n-2)) / (n-1)`, `tau_n = n mu pi_n - (n+1) pi_(n-1)`; `S1 = sum c/(n(n+1)) (a_n pi_n + b_n tau_n)`, `S2 = sum c/(n(n+1)) (a_n tau_n + b_n pi_n)`. Mueller elements: `S11 = (|S2|^2 + |S1|^2)/2`, `S12 = (|S2|^2 - |S1|^2)/2`, `S33 = Re(S2 S1*)`, `S34 = Im(S2 S1*)`. The phase function `(|S1|^2 + |S2|^2) / (4 pi s_sca)` has the integral 1 over the sphere; the degree of linear polarization is `-S12/S11`. |
| C9 | The small sphere: `K = (m^2 - 1)/(m^2 + 2)`, `rayleigh_q_sca = (8/3) x^4 abs(K)^2`, `rayleigh_q_abs = 4 x Im(K)`, `rayleigh_q_ext` their sum. The helpers: `size_parameter = 2 pi r n_medium / wavelength`, `relative_index = m / n_medium`, `cross_section = q pi r^2`. |
| C10 | Accuracy. Each fixture row holds its bound: `abs(y - o) <= k eps scale` (`eps = 2^-52` or `2^-23`; the modulus of the difference for a complex value). `scale = max(abs(o) + sum over the arguments of abs(a d o / d a), the size of the terms of the stated series)`: the first part is the condition (what a relative rounding of each argument does; at `x = 1e4` the coefficients change by `O(1)` when `x` changes by much less than 1, so this part is large there), the second part covers the cancellation in a sum (for example `q_abs` of a sphere that does not absorb, and `S1` in the back direction of a large sphere). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type) per function and case `(x, m)`, at least 16: every row of both files has `k = 16` (the largest mirror error is 3.6 units). Every grid value is an `f32` value, so both files hold the same inputs and oracle values; the `f32` file leaves out 385 rows whose value is outside the normal range of `f32`. |
| C11 | One public module per row (`efficiency`, `asymmetry`, `backscatter`, `amplitude`, `rayleigh`, `physical`, `mueller`, `phase`), declared in the seed. A stub holds only its doc (row, signatures, spec name, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the code is written from the Mie
series and the recurrences of the Riccati-Bessel functions. Each spec cites the textbook form of the series
(Bohren and Huffman 1983 as an example), Wiscombe (1980) and miepython (the sources that the plan names) with
`read: none` and no locator. No code of another Mie library was read or copied (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | mpmath at 50 digits: `psi_n(x)`, `chi_n(x)` and `psi_n(mx)` from `mpmath.besselj` and `mpmath.bessely` of half-integer order (every order when `n <= 300`, else the two top orders and the stable recurrences), the series summed to `x + 16 x^(1/3) + 30` terms (the generator checks that the tail is below `1e-40` of the term sizes) | `tools/oracle/formulas.py`, the `o_re`, `o_im` columns |
| S | Another algorithm in mpmath: `D_n(mx)` by the downward recurrence from far above, `psi_n(x)` and `chi_n(x)` by the upward recurrence with extra digits, the angular functions from `mpmath.legendre` (orders up to 300); the small sphere by `K = 1 - 3/(m^2 + 2)`. The generator stops when O and S differ by more than `1e-40` of the scale (largest difference: `1.6e-50`) | the generator only |
| X | `scipy.special.spherical_jn` and `spherical_yn` (complex argument for `D_n`) and the series in numpy `float64` with `n_max` terms; numpy for the small sphere and the helpers: a coarse check (a value farther than `1e-6` of the scale from `o` is dropped: 216 rows) | the `x_re`, `x_im` columns |
| P | Properties in the test files: `Re(a_n) = abs(a_n)^2` for a real index; the small-sphere limit of `a_1`; `m = 1` gives no scattering; `f32` agrees with `f64`; for the rows: the optical theorem, `q_abs = 0` for a real index, the limit `q_ext -> 2`, the Rayleigh limit, the normalization of the phase function, `S11^2 = S12^2 + S33^2 + S34^2` (each spec lists its properties) | `tests/` |

There is no independent Mie package route in this seed.

Hard cases in the fixtures (115 cases `(x, m)`, 9 coefficient orders and 6 angles each): `x = 1e-6` (all
orders above `x`: the upward recurrence fails), `x = 1e4` (10175 terms, the start of the downward recurrence
at 13 300 and more), `x` near `pi` and `10 pi`, an index near 1 (`1.01`), a metal (`0.2 + 3i`), a large
imaginary part (`10 + 10i`), a large real index (4) and an index below 1 (0.75); the forward and back
directions and `cos(1 degree)`; the small sphere at `m = i sqrt(2)` (near the pole of `K`); 113 input error
rows in each file.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from a float mirror of the stated method, not from the code of the row. If a row cannot meet
a tolerance with a correct method, the author does not change the fixture and writes in the commit message:
the function, the fixture rows (the arguments), the largest measured error in units of the fixture bound, and
the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, recurrences, `terms`, `work_len`, `coefficients`, oracle, fixtures, stubs, specs, gate | - |
| EXTINCTION-SCATTERING-ABSORPTION-EFFICIENCIES | `efficiency`: `q_ext`, `q_sca`, `q_abs`, crate-internal `sums` | - |
| ASYMMETRY-AND-RADIATION-PRESSURE | `asymmetry`: `asymmetry`, `q_pr` | - |
| BACKSCATTERING-EFFICIENCY | `backscatter`: `q_back` | - |
| AMPLITUDE-FUNCTIONS-S1-S2 | `amplitude`: `amplitude_s1`, `amplitude_s2`, crate-internal `amplitudes` | - |
| RAYLEIGH-SMALL-SPHERE-LIMIT | `rayleigh`: 3 functions | - |
| PHYSICAL-UNITS-HELPERS | `physical`: `size_parameter`, `relative_index`, `cross_section` | - |
| MUELLER-MATRIX-ELEMENTS | `mueller`: 4 functions | amplitude row |
| PHASE-FUNCTION-AND-POLARIZATION | `phase`: `phase_function`, `linear_polarization` | amplitude row, efficiency row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 23 functions in f64 and f32, `#[repr(C)]` `Complex`, error details, generated header, C test, fixture replay through C, input checks, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python package `python/ricemath_mie` (ctypes over the C library), fixture replay with equal bits, thread test, docs/python.md | WASM-1 to -4 |

Each function row edits only its own module file and spec file and creates its own test file, so the six rows
without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses the C library of the host for `sin`, `cos`, `hypot` and `cbrt`, the crate uses `libm`; the factor 4
  covers the difference (the seed function `coefficients` passes every row of both files).
- The truncation rule was measured for `x <= 2000` and at `x = 1e4` for one index; the efficiencies at
  `x = 1e4` have fixture rows for the index 1.33 only (the oracle of a complex index at that size takes too
  long for the generator).
- No comparison with miepython, MIEV0 or another Mie package (not installed, nothing downloaded).
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured. A function of the series costs `O(n_max + abs(m) x)` complex operations.
