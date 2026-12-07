SVERIF report, 2026-12-06. Base: 9e6011f1b099ae07b8ca03dcafbcdefc3f11aae8. Grade C (F1). `yes` is limited to the evidence cited; SKIPPED includes incomplete experiments and ambiguous checklist statements, never a claim of correctness.
| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs re-exports; existing per-module replays instantiate the original 23 APIs for both types. |
| D1.2 | yes | src/error.rs public constants and non_exhaustive enum; src/float.rs sealed Float. |
| D1.3 | yes | python3 -I tools/check_specs.py: 18 specs, 44 functions, 44 implemented, all consistent. |
| D1.4 | yes | Same spec check; extensions are public through existing modules, not root re-exports. |
| D1.5 | yes | No todo!/unimplemented! in production sources; the sole panic! is inside capi unit-test code. |
| D1.6 | yes | All 18 specs are implemented (check_specs.py). |
| D1.7 | yes | src/lib.rs and spec/size_distribution.yaml; no unqualified coated-sphere/Debye/T-matrix API. |
| D1.8 | yes | F2 records PLAN Later entries superseded by implemented specs. |
| D1.9 | SKIPPED | F3: Upstream miepython/MIEV0 unavailable; no network permitted and provenance update outside scope. |
| D1.10 | yes | tests/sverif.rs generic dispatch: fresh_f32 and fresh_f64 cover all 44 numerical functions. |
| D2.1 | yes | Fresh replay has twenty initial absorbing cases plus fresh real-index 1.113 and 2.173 cases. |
| D2.2 | yes | Fresh replay includes x=2000, m=0.23+3.13i, and twenty other cases. |
| D2.3 | yes | fresh_f32/fresh_f64: route O for asymmetry and q_pr; existing tests/asymmetry.rs identities. |
| D2.4 | yes | fresh_f32/fresh_f64: twenty cases, six angles including -1,0,1. |
| D2.5 | yes | Same fresh replay: all four Mueller elements. |
| D2.6 | yes | Same fresh replay: phase_function and linear_polarization. |
| D2.7 | yes | Generator all_values/coef_orders selects nine candidate orders (deduplicated and capped by n_max). |
| D2.8 | yes | Fresh terms/work_len rows from formulas.n_max; integer-valued references. |
| D2.9 | yes | Twenty fresh Rayleigh tuples per precision, independent formulas and condition scales. |
| D2.10 | yes | Twenty independent fresh physical-helper tuples per function, both precisions. |
| D2.11 | yes | Core fresh table route X uses scipy spherical Bessel functions; same common-helper bound plus |X-O|. |
| D2.12 | SKIPPED | F3: miepython unavailable; no upstream code imported. |
| D2.13 | yes | Core condition scales include input rounding; extension inputs are rounded before oracle evaluation; common::eps::<f32>() sets the bound. |
| D2.14 | SKIPPED | F3: Twenty extension tuples each; their endpoint/regime coverage and per-point tolerance calibration remain incomplete. |
| D3.1 | yes | series_domain_boundaries checks both x ends and just-outside rejection across 23 series APIs. |
| D3.2 | yes | series_domain_boundaries checks modulus 1000, zero index and an index just above 1000. |
| D3.3 | yes | Same domain matrix rejects each negative index part. |
| D3.4 | yes | angle_domain_boundaries checks both endpoints and one-ulp rejection for all eight angle APIs. |
| D3.5 | yes | fresh_f32/fresh_f64 invalids! checks NaN in each scalar input position of all 44 functions. |
| D3.6 | yes | Same 44-function, both-precision matrix checks positive and negative infinity in each position. |
| D3.7 | yes | Existing fixture invalid-x rows via existing module replays; extremes_and_dirty_work. |
| D3.8 | no | F1: public coefficients returns Ok with NaN at a valid subnormal m. |
| D3.9 | yes | Same matrix checks MAX inputs never produce nonfinite successful output. |
| D3.10 | yes | extremes_and_dirty_work checks one-short work; existing per-function tests check tails. |
| D3.11 | yes | tests/coefficients.rs covers a/b lengths and unchanged tails. |
| D3.12 | yes | extremes_and_dirty_work: bad x and m and empty slice report x first; existing angle tests check mu order. |
| D3.13 | SKIPPED | F3: Stated no-jump-at-roundoff bound ignores physical derivatives; needs a condition-aware criterion. |
| D3.14 | SKIPPED | F3: Full simultaneous x/index limits were not independently timed/evaluated. |
| D3.15 | SKIPPED | F3: Criterion incorrectly denies the purely imaginary pole; float sqrt(2) is not an exact pole; needs precise test input. |
| D3.16 | SKIPPED | F3: Both variants are reached (fixture InvalidInput and f32 overflow NoValue), but a complete reason-by-reason public-call matrix was not established. | F3 partial: tests/sverif.rs public_error_matrix_by_reason checks InvalidInput names x, m, mu for q_ext, q_sca, q_abs, amplitude_s1; the full per-function matrix stays open.
| D3.17 | yes | extremes_and_dirty_work: size_parameter(f32::MAX,1,1) returns NoValue. |
| D3.18 | yes | extremes_and_dirty_work includes x=1e4 absorbing index; gate no_std builds; no alloc in src. |
| D4.1 | yes | tests/sverif.rs fifty_fresh_physical_properties checks fifty new passive-sphere tuples. |
| D4.2 | yes | tests/efficiency.rs nonabsorbing properties and original oracle rows. |
| D4.3 | yes | ten_fresh_phase_integrals: Simpson quadrature on ten fresh cases, error below 1e-6. |
| D4.4 | SKIPPED | F3: From C8, integral (|S1|²+|S2|²) dmu=x²*q_sca; ten_fresh_phase_integrals checks this constant; checklist factor 2 needs correction before certification. |
| D4.5 | yes | tests/cross_identities.rs angular_identities_from_amplitudes_and_mueller, twenty-plus tuples. |
| D4.6 | yes | fifty_fresh_physical_properties checks S11²=S12²+S33²+S34² at fifty new tuples. |
| D4.7 | yes | Same cross-identity test, plus tests/phase.rs polarization range. |
| D4.8 | yes | tests/edge_amplitudes.rs optical theorem; fresh edge amplitudes and q_ext_optical_theorem. |
| D4.9 | yes | tests/cross_identities.rs q_back=4*pi*q_sca*phase(-1); edge-amplitude tests check S1=-S2. |
| D4.10 | SKIPPED | F3: The requested 1e-3*x² bound is not a general Rayleigh asymptotic bound; needs a justified coefficient. |
| D4.11 | SKIPPED | F3: Three-decade slope experiment not established. |
| D4.12 | SKIPPED | F3: The stated two-point absorbing large-x limit not separately established. |
| D4.13 | yes | Existing tests/coefficients.rs, efficiency.rs and backscatter.rs no-contrast cases. |
| D4.14 | yes | Fifty fresh g bounds and q_pr identities; existing asymmetry tests cover the small-x limit. |
| D4.15 | SKIPPED | F3: Conjugation law is not specified precisely enough to assert an observable result. |
| D4.16 | SKIPPED | F3: Resonant derivatives preclude a universal relative-continuity bound; needs specified inputs/conditioning. |
| D4.17 | yes | tests/physical_more.rs inverse helper round trips. |
| D4.18 | yes | tests/physical.rs relative-index round trip. |
| D4.19 | yes | tests/phase_sampling.rs integral, endpoint and monotonicity tests. |
| D4.20 | yes | tests/size_distribution.rs single-node identities; fresh mean_q_* oracle rows. |
| D4.21 | yes | Both precision oracle replays and original per-module f32/f64 properties. |
| D4.22 | yes | extremes_and_dirty_work compares output bits after NaN/inf scratch contamination. |
| D5.1 | yes | capi/include/ricemath_mie.h exports rm_mie_* and _f32 for all 44 numerical APIs (prefix is rm_mie_). |
| D5.2 | yes | capi/tests/mutants_1_error_kind.rs exhausts low byte and high-bit masking; header detail flags. |
| D5.3 | SKIPPED | F3: Null tests cover representative pointers; complete per-export/pointer null matrix not established. |
| D5.4 | yes | Gate C replay compares native/core bits; Rust route O replay independently checks correctness. |
| D5.5 | SKIPPED | F3: All 44 names and wrappers exist (wasm type check); replay covers 23 plus selected extension wrappers, but no NoValue throw test was found. |
| D5.6 | yes | Gate wasm/tests/replay.mjs checks both precisions against native bits. |
| D5.7 | SKIPPED | F3: Pure Go surface is present; unbound extensions may be open rows and are not defects in this early audit. |
| D5.8 | yes | Gate go/replay_test.go checks oracle bounds for the present pure-Go surface. |
| D5.9 | SKIPPED | F3: cgo replay has 23 functions; synthesized panic/unknown status paths and extension coverage not exhaustive. |
| D5.10 | yes | python/tests/test_package.py, test_basic.py, test_series.py check exports and errors for ctypes surface. |
| D5.11 | yes | Gate python/tests/test_replay.py checks all 16075 native fixture records, both precisions. |
| D5.12 | SKIPPED | F3: Existing fixtures compare binding results; ten fresh cross-language tuples were not run. |
| D5.13 | yes | Present: C, wasm/JS, pure Go, Go cgo, Python ctypes; pyo3 and SIMD absent and excluded. |
| D6.1 | no | F2: section lint passes (51 public functions), but docs do not state the f32 computation rule for every function. |
| D6.2 | no | F2: e.g. mean_q_sca/mean_q_abs examples are prose without runnable Rust blocks. |
| D6.3 | no | F2: q_ext usage says f32 is accepted with lower accuracy; does not specify caller-type arithmetic. |
| D6.4 | yes | Spec citation entries preserve read:none and missing locators; no external source added or claimed read. |
| D6.5 | yes | src/coefficients.rs module conventions and src/lib.rs size/index definitions. |
| D6.6 | SKIPPED | F3: Production sources checked; exhaustive documents/bindings path scan not certified. |
| D6.7 | no | F2: PLAN Later list still defers implemented internal coefficients, inverse CDF and quadrature. |
| D7.1 | yes | python3 -I tools/check_fixtures.py: protected MANIFEST matches; generators unchanged. |
| D7.2 | SKIPPED | F3: Core fresh bounds are mirror-derived; supplementary extension bounds need per-point mirror calibration. |
| D7.3 | yes | The sole new ignore has the F1 reason and intentionally fails; existing tests have no unexplained ignore. |
| D7.4 | yes | Expected values come from mpmath/scipy independently of Rust; binding-vs-core replay is transport evidence only. |
| D7.5 | yes | Five isolated rayleigh_q_sca/abs/ext/back/ext_second_order body replacements: 5 mutants tested, 5 caught by tests/sverif.rs; no survivors in this spot check. |
| D7.6 | SKIPPED | F3: Gate exits 1 at the final XLL Wine harness: wineserver cannot create its socket directory in the read-only session runtime area; no GATE GREEN was obtained. Task-local XDG_RUNTIME_DIR did not redirect this Wine build. |
F1 — C — D3.8. At x=1, m=f64::from_bits(1)+0i, coefficients returns Ok(12), a1=b1=NaN. At 60 digits formulas.coefficients_o gives a1=0.0453512865871591523019900670441+0.208073418273571193498784114750i and b1=0.000296026744465681548458479290587+0.0172028809398961602688738240173i. A finite answer or documented NoValue is required. Ignored test subnormal_coefficients_are_finite_or_error proves it.
Ignored command: `cargo test --offline --test sverif -- --ignored`: exit 101; `subnormal_coefficients_are_finite_or_error ... FAILED`; `result Ok(12), a1 Complex { re: NaN, im: NaN }, b1 Complex { re: NaN, im: NaN }`; `0 passed; 1 failed` (0.00 s).
F2 — B — D1.8, D6.1–3, D6.7. Documentation and release scope need reconciliation; section lint is structural evidence only. No source locator was invented.
F3 — B — All SKIPPED entries above, including incomplete edge/property/binding experiments. Five-formula mutation command: cargo mutants --no-config --baseline skip --copy-target false -f src/rayleigh.rs -F "replace rayleigh_q_.*with Ok" -j 1 --jobserver-tasks 2 --timeout 60 --cargo-test-arg=--test=sverif: 5 caught, 0 survivors. cargo public-api is absent: used src/lib.rs pub use lines and check_specs instead. cargo llvm-cov exists, but LLVM component setup failed (read-only cache); no coverage result. Upstream miepython/MIEV0 absent; no download attempted under the session network prohibition. Oracle packages mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 were located in local cache and used through a target-only venv. Binding replay scope: C and wasm transport tests and Python/cgo replays use the original 23-function fixtures. Extension C smoke tests exist; the original fixture stream omits forward_amplitude, back_amplitude, q_ext_optical_theorem, lidar_ratio, internal_coefficients, rayleigh_q_back, rayleigh_q_ext_second_order, radius_from_size_parameter, wavelength_from_size_parameter, efficiency_from_cross_section, mass_extinction_coefficient, henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample, single_scattering_albedo, mean_q_ext, mean_q_sca, mean_q_abs, anomalous_diffraction_q_ext, anomalous_diffraction_q_abs. Wasm additionally compares forward/back amplitudes, optical-theorem extinction, lidar, albedo, three means, two anomalous-diffraction APIs and internal coefficients against its own raw exports; those comparisons are transport checks. Pure Go has additional internal coefficients but its general fixture replay remains the original surface. InvalidInput is replayed broadly; NoValue is checked by C error-kind tests; Python/wasm/cgo replay streams contain InvalidInput but no exhaustive NoValue matrix. PANIC/UNKNOWN_ERROR are ABI mappings, not core Error variants. Open extension binding work is excluded from grade C findings. Focused verification: 4,405 independent rows, all 44 APIs per precision; 11 passing scenarios and one intentionally failing ignored regression. Independent routes use repository oracle modules only; no upstream implementation was read. Existing cross-identity/physical/phase-sampling/internal-coefficient tests were run. Protected files remain unchanged. The prescribed in-checkout TMPDIR caused Octave package staging to reject its output; the final gate resolves the same task-local target temporary link to its canonical per-run location outside the checkout and tries XDG_RUNTIME_DIR in a task-local directory; this did not redirect Wine socket creation, so the final gate remains blocked. Supplemental extension tolerances are provisional and are not claimed to certify D7.2.
Post-check validation: fresh_points.py passes Pyright (0 errors), Vulture, Ruff and the repository lint check. Using the local oracle venv, all 1,200 regenerated extension rows match the checked-in TSV exactly. Focused SVERIF tests: 11 passed, one ignored; the ignored F1 test fails as documented. The prescribed task-local TMPDIR/cache gate rerun reaches the final XLL Wine harness, then exits 1 because wineserver cannot create its socket directory in the read-only runtime filesystem; GATE GREEN remains unavailable.
SVERIF: C 2026-12-06 9e6011f1b099ae07b8ca03dcafbcdefc3f11aae8
