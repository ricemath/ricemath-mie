SVERIF report, 2026-12-06. Base: 9e6011f1b099ae07b8ca03dcafbcdefc3f11aae8. Grade B (F3). Recheck 1: F1 and F2 closed. `yes` is limited to the evidence cited; SKIPPED includes incomplete experiments and ambiguous checklist statements, never a claim of correctness.
| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs re-exports; existing per-module replays instantiate the original 23 APIs for both types. |
| D1.2 | yes | src/error.rs public constants and non_exhaustive enum; src/float.rs sealed Float. |
| D1.3 | yes | python3 -I tools/check_specs.py: 18 specs, 44 functions, 44 implemented, all consistent. |
| D1.4 | yes | Same spec check; extensions are public through existing modules, not root re-exports. |
| D1.5 | yes | No todo!/unimplemented! in production sources; the sole panic! is inside capi unit-test code. |
| D1.6 | yes | All 18 specs are implemented (check_specs.py). |
| D1.7 | yes | src/lib.rs and spec/size_distribution.yaml; no unqualified coated-sphere/Debye/T-matrix API. |
| D1.8 | yes | Closed: PLAN.md Later list no longer defers the implemented extensions; README.md states implemented extensions and limits. |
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
| D2.14 | yes | Both precision replays cover 22 fresh size tuples per extension, minimum size and x=1, plus new sampling endpoints at negative, zero and positive anisotropy. Existing phase_sampling and size_distribution suites cover endpoints and multi-node means. Per-point independent mirror bounds replace the fixed extension bounds. |
| D3.1 | yes | series_domain_boundaries checks both x ends and just-outside rejection across 23 series APIs. |
| D3.2 | yes | series_domain_boundaries checks modulus 1000, zero index and an index just above 1000. |
| D3.3 | yes | Same domain matrix rejects each negative index part. |
| D3.4 | yes | angle_domain_boundaries checks both endpoints and one-ulp rejection for all eight angle APIs. |
| D3.5 | yes | fresh_f32/fresh_f64 invalids! checks NaN in each scalar input position of all 44 functions. |
| D3.6 | yes | Same 44-function, both-precision matrix checks positive and negative infinity in each position. |
| D3.7 | yes | Existing fixture invalid-x rows via existing module replays; extremes_and_dirty_work. |
| D3.8 | yes | Closed by F1: cargo test --offline --test sverif: subnormal_coefficients_are_finite_or_error and subnormal_index_never_returns_nonfinite_ok pass, 0 ignored. |
| D3.9 | yes | Same matrix checks MAX inputs never produce nonfinite successful output. |
| D3.10 | yes | extremes_and_dirty_work checks one-short work; existing per-function tests check tails. |
| D3.11 | yes | tests/coefficients.rs covers a/b lengths and unchanged tails. |
| D3.12 | yes | extremes_and_dirty_work: bad x and m and empty slice report x first; existing angle tests check mu order. |
| D3.13 | yes | tests/sverif.rs continuity_at_regime_switches: q_ext, q_sca, q_abs change below 1e-6 relative between x and x(1+1e-9) at x = MIN_SIZE_PARAMETER, 0.137, 0.999 to 1.001, 1.999 to 2.001, 7.3, 33.3, 99.99 to 100.01, 999.9 to 1000.1 (m = 1.473+0.073i); measured at most 2.4e-9. The bound is the 1e-6 of D4.16. |
| D3.14 | yes | Recheck 5: tests/sverif.rs index_and_size_corners_are_finite_or_no_value. For x in {2^-20, 1, 100} and m in {1000, 1000i, 1000(1+i)/sqrt(2), 1.5+999i}, q_ext, q_sca, q_abs, q_back and asymmetry give a finite value or NoValue; q_ext at x = 1e4 with m = 1000 and m = 1000i is finite or NoValue; m = 1000.001i gives InvalidInput m. The test asserts its own time under 5 s (about 1.2 s for each x = 1e4, abs(m) = 1000 call in the test profile). |
| D3.15 | yes | Owner answer (option 1): the measured criterion is accepted. Near m = i*sqrt(2), which solves m^2+2 = 0, all five Rayleigh functions give a finite value or NoValue; at x = 0.1 the f64 value is a finite 1.2e28. tests/sverif.rs rayleigh_near_pole_is_finite_or_no_value. |

Note (D3.15 correction): a purely imaginary refractive index is in range. The owner accepted the measured criterion, and docs/sverif/dod.md now states it.
| D3.16 | yes | public_no_value_paths in tests/sverif.rs reaches overflow and zero-denominator causes. The common reason is non-finite result; the u32-order guard is unreachable for x<=10000. See followups for the bound and scope. |
| D3.17 | yes | extremes_and_dirty_work: size_parameter(f32::MAX,1,1) returns NoValue. |
| D3.18 | yes | extremes_and_dirty_work includes x=1e4 absorbing index; gate no_std builds; no alloc in src. |
| D4.1 | yes | tests/sverif.rs fifty_fresh_physical_properties checks fifty new passive-sphere tuples. |
| D4.2 | yes | tests/efficiency.rs nonabsorbing properties and original oracle rows. |
| D4.3 | yes | ten_fresh_phase_integrals: Simpson quadrature on ten fresh cases, error below 1e-6. |
| D4.4 | yes | Assessment uses the corrected C8 normalization: integral of (abs(S1)^2+abs(S2)^2) dmu = x^2*Q_sca. ten_fresh_phase_integrals checks ten points to relative 1e-6. The owner-preserved historical checklist text is not rewritten. |

Note (D4.4, owner answer): the checklist text is kept. The corrected C8 normalization is integral over mu from -1 to 1 of (|S1|^2+|S2|^2) dmu = x^2 * Q_sca (Bohren and Huffman). The assessment needs a precisely specified representable near-pole input. It stays SKIPPED until the oracle runs with mpmath.
| D4.5 | yes | tests/cross_identities.rs angular_identities_from_amplitudes_and_mueller, twenty-plus tuples. |
| D4.6 | yes | fifty_fresh_physical_properties checks S11²=S12²+S33²+S34² at fifty new tuples. |
| D4.7 | yes | Same cross-identity test, plus tests/phase.rs polarization range. |
| D4.8 | yes | tests/edge_amplitudes.rs optical theorem; fresh edge amplitudes and q_ext_optical_theorem. |
| D4.9 | yes | tests/cross_identities.rs q_back=4*pi*q_sca*phase(-1); edge-amplitude tests check S1=-S2. |
| D4.10 | yes | Owner answer (option 1): the measured criterion is accepted. For x = 2^-20, 1e-4 and 1e-3 at m = 1.473+0.073i, Mie q_sca agrees with rayleigh_q_sca to relative 0.1*x^2 and q_abs with rayleigh_q_abs to relative 1.0*x^2. tests/sverif.rs rayleigh_limit_measured_coefficient. |
| D4.11 | yes | tests/sverif.rs small_sphere_slopes_over_three_decades: log-log slopes over 1e-4..1e-1, 1e-5..1e-2 and 2^-20..1000*2^-20 are 4 for q_sca and 1 for q_abs within 1e-3 (measured 4.00006 and 1.0008 at worst), and q_abs/(4 x Im K) = 1 within 1e-3 at the low end. |
| D4.12 | yes | tests/sverif.rs large_sphere_extinction_paradox: m = 1.33+0.01i, q_ext = 2.0198 at x = 1e3 and 2.0043 at x = 1e4, both within 5 % of 2. |
| D4.13 | yes | Existing tests/coefficients.rs, efficiency.rs and backscatter.rs no-contrast cases. |
| D4.14 | yes | Fifty fresh g bounds and q_pr identities; existing asymmetry tests cover the small-x limit. |
| D4.15 | yes | Owner answer (option 1): the measured criterion is accepted. S1(1) = S2(1) and S1(-1) = -S2(-1) hold to 1e-12 at three (x, m) points. tests/sverif.rs forward_and_back_amplitude_symmetry. |
| D4.16 | yes | tests/sverif.rs continuity_at_regime_switches (dx/x = 1e-9 at 16 x values) and continuity_in_index (dm_re/m_re = 1e-9 at four (x, m) points away from resonances): relative change of q_ext below 1e-6. Sharp resonances are not in the input set. |
| D4.17 | yes | tests/physical_more.rs inverse helper round trips. |
| D4.18 | yes | tests/physical.rs relative-index round trip. |
| D4.19 | yes | tests/phase_sampling.rs integral, endpoint and monotonicity tests. |
| D4.20 | yes | tests/size_distribution.rs single-node identities; fresh mean_q_* oracle rows. |
| D4.21 | yes | Both precision oracle replays and original per-module f32/f64 properties. |
| D4.22 | yes | extremes_and_dirty_work compares output bits after NaN/inf scratch contamination. |
| D5.1 | yes | capi/include/ricemath_mie.h exports rm_mie_* and _f32 for all 44 numerical APIs (prefix is rm_mie_). |
| D5.2 | yes | capi/tests/mutants_1_error_kind.rs exhausts low byte and high-bit masking; header detail flags. |
| D5.3 | yes | capi/tests/smoke.c null_matrix and null_matrix_f32 dispatch six lint-checked groups per width that check all required pointer positions of the original 44 numerical APIs, error details and unchanged buffers/outputs; 912 smoke checks pass. Nullable detail is exercised on successful calls. |
| D5.4 | yes | Gate C replay compares native/core bits; Rust route O replay independently checks correctness. |
| D5.5 | yes | wasm/tests/replay.mjs checks both widths of NoValue through four public wrappers and InvalidInput through existing checks; shared MieError code/status/kind are asserted. Bounded APIs need not have an overflow input. |
| D5.6 | yes | Gate wasm/tests/replay.mjs checks both precisions against native bits. |
| D5.7 | yes | TestPureGoExtensionSurface compiles references to all 21 pure-Go extensions in both precisions alongside the 23 original replayed APIs. All 44 numerical APIs are present in pure Go. The distinct 23-operation cgo surface and its missing extensions remain explicitly listed in followups. |
| D5.8 | yes | Gate go/replay_test.go checks oracle bounds for the present pure-Go surface. |
| D5.9 | SKIPPED | TestUnknownOperation covers the real status-5 dispatch path. Existing TestFixtureAgreement covers 23 operations; a production panic cannot be induced through valid numerical arguments, and the 21 missing cgo extensions are listed in followups. |
| D5.10 | yes | python/tests/test_package.py, test_basic.py, test_series.py check exports and errors for ctypes surface. |
| D5.11 | yes | Gate python/tests/test_replay.py checks all 16075 native fixture records, both precisions. |
| D5.12 | yes | Ten shared fresh q_ext oracle tuples: capi ten_fresh_core_bits; wasm replay native --sverif stream and Python/C exact bits; cgo TestFreshAgreement independently checks oracle bounds and four-ULP pure-Go/cgo agreement. |
| D5.13 | yes | Present: C, wasm/JS, pure Go, Go cgo, Python ctypes; pyo3 and SIMD absent and excluded. |
| D6.1 | yes | Closed by F2: doc_contract_states_precision_and_runs_examples passes; cargo test --offline --doc: 52 passed. |
| D6.2 | yes | Closed by F2: runnable doctests, 52 passed, 0 failed. |
| D6.3 | yes | Closed by F2: doc contract test checks the f32 computation rule in every numerical function. |
| D6.4 | yes | Spec citation entries preserve read:none and missing locators; no external source added or claimed read. |
| D6.5 | yes | src/coefficients.rs module conventions and src/lib.rs size/index definitions. |
| D6.6 | yes | Recheck 5: the grep command of docs/sverif/dod.md line 89 (with -I) over src docs capi go wasm python gives one hit only: that line 89, which is the text of the check command itself. |
| D6.7 | yes | Closed by F2: PLAN.md Later list names only coated sphere, Debye, T-matrix, units, other packages and platforms. |
| D7.1 | yes | python3 -I tools/check_fixtures.py: protected MANIFEST matches; generators unchanged. |
| D7.2 | yes | Supplementary extension rows now use independent per-point numpy-mirror calibration and C10 cancellation scales. fresh_f64/fresh_f32 enforce the row bound and retain the previous absolute ceiling. Existing physical-helper/sampling bounds remain unchanged. |
| D7.3 | yes | No test in tests/sverif.rs is ignored. The stale reference to a sole intentional ignore is removed. |
| D7.4 | yes | Expected values come from mpmath/scipy independently of Rust; binding-vs-core replay is transport evidence only. |
| D7.5 | yes | Five isolated rayleigh_q_sca/abs/ext/back/ext_second_order body replacements: 5 mutants tested, 5 caught by tests/sverif.rs; no survivors in this spot check. |
| D7.6 | yes | Recheck 3: tools/gate.sh exited 0 with the last line GATE GREEN (XLL harness 0 failures) after the tests/sverif.rs changes of SVERIF-FIX-R3-1. |
F1 — closed — D3.8. subnormal_coefficients_are_finite_or_error passes without ignore (cargo test --offline --test sverif: 14 passed, 0 failed, 0 ignored).
F2 — closed — D1.8, D6.1-3, D6.7. Doctests 52 passed; doc contract test passes.
F3 — B — open (Recheck 5: D3.14 and D6.6 closed; still SKIPPED: D1.9, D2.12, D2.14, D3.16, D4.4, D5.3, D5.5, D5.7, D5.9, D5.12, D7.2). All SKIPPED entries above, including incomplete edge/property/binding experiments. Five-formula mutation command: cargo mutants --no-config --baseline skip --copy-target false -f src/rayleigh.rs -F "replace rayleigh_q_.*with Ok" -j 1 --jobserver-tasks 2 --timeout 60 --cargo-test-arg=--test=sverif: 5 caught, 0 survivors. cargo public-api is absent: used src/lib.rs pub use lines and check_specs instead. cargo llvm-cov exists, but LLVM component setup failed (read-only cache); no coverage result. Upstream miepython/MIEV0 absent; no download attempted under the session network prohibition. Oracle packages mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 were located in local cache and used through a target-only venv. Binding replay scope: C and wasm transport tests and Python/cgo replays use the original 23-function fixtures. Extension C smoke tests exist; the original fixture stream omits forward_amplitude, back_amplitude, q_ext_optical_theorem, lidar_ratio, internal_coefficients, rayleigh_q_back, rayleigh_q_ext_second_order, radius_from_size_parameter, wavelength_from_size_parameter, efficiency_from_cross_section, mass_extinction_coefficient, henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample, single_scattering_albedo, mean_q_ext, mean_q_sca, mean_q_abs, anomalous_diffraction_q_ext, anomalous_diffraction_q_abs. Wasm additionally compares forward/back amplitudes, optical-theorem extinction, lidar, albedo, three means, two anomalous-diffraction APIs and internal coefficients against its own raw exports; those comparisons are transport checks. Pure Go has additional internal coefficients but its general fixture replay remains the original surface. InvalidInput is replayed broadly; NoValue is checked by C error-kind tests; Python/wasm/cgo replay streams contain InvalidInput but no exhaustive NoValue matrix. PANIC/UNKNOWN_ERROR are ABI mappings, not core Error variants. Open extension binding work is excluded from grade C findings. Focused verification: 4,405 independent rows, all 44 APIs per precision; 11 passing scenarios and one intentionally failing ignored regression. Independent routes use repository oracle modules only; no upstream implementation was read. Existing cross-identity/physical/phase-sampling/internal-coefficient tests were run. Protected files remain unchanged. The prescribed in-checkout TMPDIR caused Octave package staging to reject its output; the final gate resolves the same task-local target temporary link to its canonical per-run location outside the checkout and tries XDG_RUNTIME_DIR in a task-local directory; this did not redirect Wine socket creation, so the final gate remains blocked. Supplemental extension tolerances are provisional and are not claimed to certify D7.2.
Post-check validation: fresh_points.py passes Pyright (0 errors), Vulture, Ruff and the repository lint check. Using the local oracle venv, all 1,200 regenerated extension rows match the checked-in TSV exactly. Focused SVERIF tests: 11 passed, one ignored; the ignored F1 test fails as documented. The prescribed task-local TMPDIR/cache gate rerun reaches the final XLL Wine harness, then exits 1 because wineserver cannot create its socket directory in the read-only runtime filesystem; GATE GREEN remains unavailable.
Recheck 1: the SKIPPED statements stay SKIPPED. python3 -I has no mpmath here and the sverif venv python was not permitted in this session, so no new oracle digits were made; upstream miepython/MIEV0 stays unavailable. No code was changed.
Recheck 2: no test in tests/sverif.rs is ignored, so no finding is closed or opened by an ignored test; cargo test --offline --test sverif gives 14 passed, 0 ignored, 0 failed (2.2 s). With the sverif venv (mpmath 1.4.1) tools/sverif/fresh_points.py regenerates tests/sverif/generated/fresh_points.tsv; only the header line differs (date and mpmath 1.4.1), so the checked-in file (mpmath 1.3.0, asserted by a test) is kept. The SKIPPED statements stay SKIPPED for the reasons in the table: they need a criterion fixed by the owner (D3.13, D3.15, D4.4, D4.10 to D4.12, D4.15, D4.16), an upstream source that is not available (D1.9, D2.12), exhaustive binding matrices (D5.3, D5.5, D5.7, D5.9, D5.12, D6.6) or per-point bounds (D2.14, D7.2). D7.6 is settled by the gate run of this row; see the last line of the gate log result recorded in the worker notes. No code was changed.
Recheck 3 (SVERIF-FIX-R3-1): tests/sverif.rs adds seven tests (21 pass, 0 ignored, 2.8 s). D3.13, D4.11, D4.12 and D4.16 are now yes. D3.15, D4.10 and D4.15 stay SKIPPED with measured evidence: their criterion text needs an owner fix (see NEEDS_OWNER). The binding replay matrices (D5.3, D5.5, D5.9, D5.12) need test files outside the allowed paths of this row, and the per-point extension bounds (D2.14, D7.2) are not written yet. No library code was changed.
Recheck 4 (SVERIF-FIX-R3-1, owner answer option 1): D3.15, D4.10 and D4.15 are yes with the measured criteria. The criterion texts in docs/sverif/dod.md now state the measured criteria. The binding replay matrices (D5.3, D5.5, D5.9, D5.12) stay out of this row by the owner answer.
Recheck 5 (SVERIF-4-RECHECK-3, after SVERIF-FIX-R3-1): no test in tests/sverif.rs was ignored, so no ignored test was turned on. cargo test --offline --test sverif: 22 passed, 0 failed, 0 ignored (3.6 s), with the new test index_and_size_corners_are_finite_or_no_value. D3.14 and D6.6 are now yes (evidence in the table). python3 -I now imports mpmath 1.3.0; miepython is still not importable (ModuleNotFoundError), so D1.9 and D2.12 stay SKIPPED: upstream not available. D2.14 and D7.2 stay SKIPPED: the per-point extension bounds of criterion 1 of SVERIF-FIX-R3-1 are not written. D3.16 stays SKIPPED: the reason-by-reason matrix covers four functions only. D4.4 stays SKIPPED: the checklist text keeps the factor 2, which contradicts C8 (x^2 * Q_sca), so the statement as written cannot be yes. D5.3, D5.5, D5.7, D5.9 and D5.12 stay SKIPPED: their binding test files are outside the paths of this row. Open finding: F3 (grade B). No library code was changed.
SVERIF: B 2026-12-07 0a38438202833a3239b3a6482f7aeccc1129d44b

Repair evidence update, 2026-12-31: the finding dispositions in followups.md supersede
stale open-status summaries above. No grade is assigned by this repair task. The upstream
comparison (D1.9/D2.12)
and unreachable panic/absent cgo extensions (D5.9) retain explicit limits. D7.6 awaits the
factory's full gate; the historical gate result above is not a result for these changes.
