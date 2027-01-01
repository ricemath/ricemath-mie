SVERIF independent recheck, 2027-01-01. Assigned base: 8aba91c95fcab7c7d7331b96d8eb615ed8834f4d.
Repair snapshot inspected: 3e369f183cb8ea457b97cdc8183074f2c078621d.
Grade B: F3 remains open. A passing test proves only the scope described in its evidence.
The table retains the historical 44-function numerical assessment; this task rechecks its findings,
not a new audit of every subsequently added API. Existing yes entries without an E-number retain
historical evidence. No production code, fixture, tolerance or provenance claim was repaired here.

| Statement | Result | Evidence |
|---|---|---|
| D1.1 | yes | src/lib.rs re-exports; existing per-module replays instantiate the original 23 APIs for both types. |
| D1.2 | yes | src/error.rs public constants and non_exhaustive enum; src/float.rs sealed Float. |
| D1.3 | yes | E6: 19 specs, 48 functions, 84 implemented, all consistent. The historical numerical assessment covers the original 44 APIs; this recheck does not expand that scope. |
| D1.4 | yes | E6 and src/lib.rs: historical extension APIs are public through their modules; the check includes current implemented specs. |
| D1.5 | yes | No todo!/unimplemented! in production sources; the sole panic! is inside capi unit-test code. |
| D1.6 | yes | All 18 specs are implemented (check_specs.py). |
| D1.7 | yes | src/lib.rs and spec/size_distribution.yaml; no unqualified coated-sphere/Debye/T-matrix API. |
| D1.8 | yes | Closed: PLAN.md Later list no longer defers the implemented extensions; README.md states implemented extensions and limits. |
| D1.9 | SKIPPED | F3 limit: upstream not available. E7 finds no installed miepython; no approved MIEV0 inventory was supplied offline. No upstream inventory is claimed. |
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
| D2.12 | SKIPPED | F3 limit: upstream not available (E7). Repository mpmath/scipy routes do not substitute for an independent Mie package. |
| D2.13 | yes | Core condition scales include input rounding; extension inputs are rounded before oracle evaluation; common::eps::<f32>() sets the bound. |
| D2.14 | yes | E1 fresh_f64/fresh_f32 and extension_reference_coverage pass. E8 reproduces 676 supplementary references and scales per precision, including endpoints and small-size cases. Calibration discrepancies are retained under D7.2. |
| D3.1 | yes | series_domain_boundaries checks both x ends and just-outside rejection across 23 series APIs. |
| D3.2 | yes | series_domain_boundaries checks modulus 1000, zero index and an index just above 1000. |
| D3.3 | yes | Same domain matrix rejects each negative index part. |
| D3.4 | yes | angle_domain_boundaries checks both endpoints and one-ulp rejection for all eight angle APIs. |
| D3.5 | yes | fresh_f32/fresh_f64 invalids! checks NaN in each scalar input position of all 44 functions. |
| D3.6 | yes | Same 44-function, both-precision matrix checks positive and negative infinity in each position. |
| D3.7 | yes | Existing fixture invalid-x rows via existing module replays; extremes_and_dirty_work. |
| D3.8 | yes | E1: subnormal_coefficients_are_finite_or_error and subnormal_index_never_returns_nonfinite_ok pass without ignore. |
| D3.9 | yes | Same matrix checks MAX inputs never produce nonfinite successful output. |
| D3.10 | yes | extremes_and_dirty_work checks one-short work; existing per-function tests check tails. |
| D3.11 | yes | tests/coefficients.rs covers a/b lengths and unchanged tails. |
| D3.12 | yes | extremes_and_dirty_work: bad x and m and empty slice report x first; existing angle tests check mu order. |
| D3.13 | yes | tests/sverif.rs continuity_at_regime_switches: q_ext, q_sca, q_abs change below 1e-6 relative between x and x(1+1e-9) at x = MIN_SIZE_PARAMETER, 0.137, 0.999 to 1.001, 1.999 to 2.001, 7.3, 33.3, 99.99 to 100.01, 999.9 to 1000.1 (m = 1.473+0.073i); measured at most 2.4e-9. The bound is the 1e-6 of D4.16. |
| D3.14 | yes | Recheck 5: tests/sverif.rs index_and_size_corners_are_finite_or_no_value. For x in {2^-20, 1, 100} and m in {1000, 1000i, 1000(1+i)/sqrt(2), 1.5+999i}, q_ext, q_sca, q_abs, q_back and asymmetry give a finite value or NoValue; q_ext at x = 1e4 with m = 1000 and m = 1000i is finite or NoValue; m = 1000.001i gives InvalidInput m. The test asserts its own time under 5 s (about 1.2 s for each x = 1e4, abs(m) = 1000 call in the test profile). |
| D3.15 | yes | Owner answer (option 1): the measured criterion is accepted. Near m = i*sqrt(2), which solves m^2+2 = 0, all five Rayleigh functions give a finite value or NoValue; at x = 0.1 the f64 value is a finite 1.2e28. tests/sverif.rs rayleigh_near_pole_is_finite_or_no_value. |
| D3.16 | yes | E1 public_no_value_paths reaches scalar/component overflow and undefined quotients, with public_error_matrix_by_reason and fresh invalid-input checks. NoValue uses a common non-finite-result reason. The u32 term guard is unreachable in the stated domain: n_max at x=10000 is below 10200, far below u32::MAX. This does not claim every bounded API can overflow. |
| D3.17 | yes | extremes_and_dirty_work: size_parameter(f32::MAX,1,1) returns NoValue. |
| D3.18 | yes | extremes_and_dirty_work includes x=1e4 absorbing index; gate no_std builds; no alloc in src. |
| D4.1 | yes | tests/sverif.rs fifty_fresh_physical_properties checks fifty new passive-sphere tuples. |
| D4.2 | yes | tests/efficiency.rs nonabsorbing properties and original oracle rows. |
| D4.3 | yes | ten_fresh_phase_integrals: Simpson quadrature on ten fresh cases, error below 1e-6. |
| D4.4 | yes | E1 ten_fresh_phase_integrals checks the C8 constant: integral over mu of (abs(S1)^2+abs(S2)^2) = x^2*Q_sca, at ten points within relative 1e-6. This assesses the corrected constant, not the historical factor 2 preserved in dod.md. |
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
| D5.3 | yes | E3: C99 smoke and ASan/UBSan each pass 912 assertions. Required pointer positions of the historical 44-function surface are checked in both widths; optional detail pointers may be null. clang-tidy exits 0 under the existing configuration. |
| D5.4 | yes | Gate C replay compares native/core bits; Rust route O replay independently checks correctness. |
| D5.5 | yes | E4: 70 wrapper checks include InvalidInput and NoValue status/kind checks for both widths. Four overflow-capable wrappers exercise NoValue; bounded APIs need not admit overflowing outputs. This is not a per-function exhaustive NoValue claim. |
| D5.6 | yes | Gate wasm/tests/replay.mjs checks both precisions against native bits. |
| D5.7 | yes | E5 TestPureGoExtensionSurface compiles all 21 historical extensions in both widths plus the 23 replayed numerical operations. Its pure-Go result does not close cgo gaps (D5.9). |
| D5.8 | yes | Gate go/replay_test.go checks oracle bounds for the present pure-Go surface. |
| D5.9 | SKIPPED | F3 limit: E5 passes TestFixtureAgreement for 23 cgo operations and TestUnknownOperation for real status 5. The 21 absent cgo extensions are listed in followups.md and go/cgo/doc.go. No end-to-end panic/status-4 case was induced. |
| D5.10 | yes | python/tests/test_package.py, test_basic.py, test_series.py check exports and errors for ctypes surface. |
| D5.11 | yes | Gate python/tests/test_replay.py checks all 16075 native fixture records, both precisions. |
| D5.12 | yes | E2 ten_fresh_core_bits, E4 fresh wasm/Python checks and E5 TestFreshAgreement check ten fresh f64 q_ext tuples. C/wasm/Python match core bits; pure Go/cgo agree within four ULP and oracle bounds. This is evidence for q_ext, not all APIs. |
| D5.13 | yes | Present: C, wasm/JS, pure Go, Go cgo, Python ctypes; pyo3 and SIMD absent and excluded. |
| D6.1 | yes | E1 doc_contract_states_precision_and_runs_examples passes for 84 function docs; E1 doctests: 93 pass. This closes the historical F2 documentation gap. |
| D6.2 | yes | E1: 93 runnable doctests pass, 0 failures. |
| D6.3 | yes | E1 doc_contract_states_precision_and_runs_examples checks a Precision section stating the f32 rule before the runnable example. |
| D6.4 | yes | Spec citation entries preserve read:none and missing locators; no external source added or claimed read. |
| D6.5 | yes | src/coefficients.rs module conventions and src/lib.rs size/index definitions. |
| D6.6 | yes | Recheck 5: the grep command of docs/sverif/dod.md line 89 (with -I) over src docs capi go wasm python gives one hit only: that line 89, which is the text of the check command itself. |
| D6.7 | yes | Closed by F2: PLAN.md Later list names only coated sphere, Debye, T-matrix, units, other packages and platforms. |
| D7.1 | yes | E6: 5 files match the protected fixture MANIFEST. This recheck edits no fixture or original oracle generator. |
| D7.2 | SKIPPED | F3 calibration limit: E1 enforces saved per-point bounds and prior absolute ceilings, but E8 does not reproduce two f64 internal_coefficients k factors. All 1352 supplementary reference values and scales match exactly; route-X rounding also differs. See the measured differences below. |
| D7.3 | yes | E1: 24 tests pass, 0 ignored. No ignored test was enabled in this recheck. |
| D7.4 | yes | Expected values come from mpmath/scipy independently of Rust; binding-vs-core replay is transport evidence only. |
| D7.5 | yes | Five isolated rayleigh_q_sca/abs/ext/back/ext_second_order body replacements: 5 mutants tested, 5 caught by tests/sverif.rs; no survivors in this spot check. |
| D7.6 | SKIPPED | Execution limit: the session explicitly forbids the whole gate. E1-E8 are focused evidence only. The historical GATE GREEN result is not a result for this head; factory validation must confirm exit 0 and terminal GATE GREEN. |

D3.15 uses the owner-accepted measured near-pole criterion already in dod.md.
D4.4 uses C8's corrected x^2*Q_sca constant; the historical checklist factor 2 is
preserved by the owner decision. The former note saying this awaits mpmath is removed:
mpmath imports successfully and ten_fresh_phase_integrals passes.

F1 — closed — Evidence: E1 subnormal_coefficients_are_finite_or_error and subnormal_index_never_returns_nonfinite_ok pass without ignore. No non-finite successful result is observed by these regressions.
F2 — closed — Evidence: E1 doc_contract_states_precision_and_runs_examples passes, and all 93 doctests pass. PLAN.md distinguishes implemented extensions from the Later list.
F3 — B — open: upstream availability (D1.9/D2.12), cgo surface/panic coverage (D5.9), supplementary calibration reproducibility (D7.2), and pending factory gate execution (D7.6). These limits prevent grade A; no lower-grade numerical failure was observed by this recheck.
F3.1 — closed — Evidence: E1 fresh_f64/fresh_f32 and extension_reference_coverage verify the supplementary formula references, endpoints, and existing row bounds (D2.14). E8 independently regenerates their oracle values; calibration reproducibility remains open under D7.2.
F3.2 — closed — Evidence: E1 public_no_value_paths, public_error_matrix_by_reason and ten_fresh_phase_integrals prove the scoped error paths and corrected normalization (D3.16/D4.4).
F3.3 — closed — Evidence: E3 smoke, sanitizer and clang-tidy checks verify the repaired C matrix; E4 verifies wasm error mapping for the reachable tested cases (D5.3/D5.5).
F3.4 — closed — Evidence: E5 TestPureGoExtensionSurface proves the historical pure-Go surface and E2/E4/E5 prove fresh q_ext cross-language agreement (D5.7/D5.12). cgo completeness stays open under D5.9.

Focused evidence, rerun in this recheck:

| Evidence | Reproducible command | Observed result |
|---|---|---|
| E1 | `nice -n 10 cargo test --offline --locked -j 2 --test sverif` | 24 passed, 0 failed, 0 ignored. Includes the terminal-grade contract. |
| E1 docs | `nice -n 10 cargo test --offline --locked -j 2 --doc` | 93 passed, 0 failed. |
| E2 | `nice -n 10 cargo test --offline --locked -j 2 -p ricemath-mie-capi --test replay` | 5 passed, including ten_fresh_core_bits. |
| E3 | C compile, smoke, sanitizer and lint commands below | 912 assertions per smoke run; clang-tidy exit 0. |
| E4 | Native/wasm build and replay commands below | 16075 equal-bit fixture rows (8230 f64, 7845 f32), 70 wrapper checks, including ten fresh wasm/core and Python/C/core comparisons. |
| E5 | `cd go && nice -n 10 go test -tags ricemath_capi ./cgo -count=1 -v` | PASS: TestFixtureAgreement, TestConcurrentCalls, TestFreshAgreement, TestUnknownOperation, TestPureGoExtensionSurface. |
| E6 | `python3 -I tools/check_fixtures.py`; `python3 -I tools/check_specs.py` | 5 fixture files match; 19 specs, 48 functions, 84 implemented, all consistent. |
| E7 | `python3 -I -c 'import mpmath, numpy, scipy, importlib.util; print(mpmath.__version__, numpy.__version__, scipy.__version__); print(importlib.util.find_spec("miepython"))'` | 1.3.0 2.3.5 1.16.3; None. No fallback interpreter needed. |
| E8 | `nice -n 10 python3 -I tools/sverif/recheck_extensions.py` | 676 reference rows and scales match exactly per precision. f64 changed columns: k (2), X real (7); f32: X real (9). |

E3 commands, using the existing gate configuration:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-mie-capi
mkdir -p target/sverif
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_mie_capi.a -ldl -lpthread -lm -o target/sverif/smoke
target/sverif/smoke
nice -n 10 gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all -I capi/include capi/tests/smoke.c target/release/libricemath_mie_capi.a -ldl -lpthread -lm -o target/sverif/smoke-asan
target/sverif/smoke-asan
nice -n 10 clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet capi/tests/smoke.c -- -std=c99 -Icapi/include
```

E4 commands (the native C library from E3 is also used by the Python comparison):

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-mie-wasm
mkdir -p target/wasm
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-mie-wasm --example fixture_results > target/wasm/fixture_results.tsv
nice -n 10 node wasm/tests/replay.mjs target/wasm32-unknown-unknown/release/ricemath_mie_wasm.wasm < target/wasm/fixture_results.tsv
```

E8 measures k=32 saved versus 16 regenerated for internal c_2 at x=21.137,
and k=16 saved versus 32 regenerated for internal d_2 at x=0.093,
both with m=1.473+0.073i in f64. No oracle value or scale changes.
The saved bounds pass both precision Rust replays, so this is not an observed
Rust accuracy failure. The report does not claim exact generator reproduction
or close the calibration limit. No generated file was rewritten.

Upstream not available is an offline availability limit. No prohibited source
was read or used. mpmath/scipy are independent of Rust but do not establish an
upstream package inventory. cgo status 5 is exercised; status 4 and the 21 absent
cgo extensions are explicitly unverified. Followups.md lists the remaining work.

The stronger report contract failed against the pre-update report because the
verdict was not its last line. It now checks the actual last line, the lowest
open-finding grade, and evidence labels on closed findings. Rustfmt, focused
clippy with warnings denied and the repository lint checker also pass.
The mw-test wrapper selected no Rust files and supplied an unsupported
--collect-only argument to cargo; native project commands supplied the evidence.
The full gate is reserved for factory merge tests and was not run here.

SVERIF: B 2027-01-01 8aba91c95fcab7c7d7331b96d8eb615ed8834f4d
