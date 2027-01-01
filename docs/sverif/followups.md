KEY_TAIL: SVERIF-FIX-R4-1-EXTENSION-POINT-BOUNDS
TITLE: Per-point bounds for the SVERIF extension tuples
SIZE: m
DEPENDS_ON: none
TEXT: F3 (D2.14, D7.2 of docs/sverif/report.md). No test is ignored now; no ignored test to turn on. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the extension tuples of tests/sverif/generated/fresh_points.tsv, When tools/sverif/fresh_points.py regenerates them with mpmath, Then each extension function has 10 fresh points that include its endpoint and regime cases.
2. Given each extension point, When tests/sverif.rs compares the Rust value, Then the bound is per point k*eps*scale from the spec and no tolerance is wider than that bound.
3. Given the head, When cargo test --offline --test sverif runs, Then every test passes, each runs under five seconds, and D2.14 and D7.2 are yes in docs/sverif/report.md.

KEY_TAIL: SVERIF-FIX-R4-2-CORE-ERROR-MATRIX
TITLE: Complete the core error matrix and the D4.4 constant
SIZE: m
DEPENDS_ON: none
TEXT: F3 (D3.16, D4.4 of docs/sverif/report.md). No test is ignored now. Files it may change: tests/sverif.rs, docs/sverif/report.md, docs/sverif/dod.md. Limits: tests only. The D4.4 checklist text keeps a factor 2 that contradicts C8 (x^2 * Q_sca); the owner fixes the criterion text before the statement can be yes. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every public core function, When tests/sverif.rs gives each invalid argument (NaN, infinity, out of range), Then the result is InvalidInput with the name of that argument.
2. Given a valid input whose result is not finite in the type, When each public function is called, Then the result is NoValue, and D3.16 is yes.
3. Given the owner-fixed D4.4 text, When ten_fresh_phase_integrals runs, Then the integral of (|S1|^2+|S2|^2) over mu equals x^2 * Q_sca at ten fresh points, and D4.4 is yes.

KEY_TAIL: SVERIF-FIX-R4-3-C-WASM-BINDING-MATRIX
TITLE: Null-pointer and NoValue matrices for the C and wasm bindings
SIZE: m
DEPENDS_ON: none
TEXT: F3 (D5.3, D5.5 of docs/sverif/report.md). No test is ignored now. Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, wasm/tests/replay.mjs, docs/sverif/report.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every C export with a pointer argument, When the test passes a null for each pointer, Then the export returns the invalid-input status and writes no output.
2. Given every wasm wrapper, When the test calls it with an input whose result is NoValue, Then the wrapper throws the NoValue error kind.
3. Given the head, When tools/gate.sh runs, Then D5.3 and D5.5 are yes in docs/sverif/report.md and the gate is green.

KEY_TAIL: SVERIF-FIX-R4-4-GO-PYTHON-FRESH-REPLAY
TITLE: Fresh cross-language replay for Go, cgo and Python
SIZE: m
DEPENDS_ON: none
TEXT: F3 (D5.7, D5.9, D5.12 of docs/sverif/report.md). No test is ignored now. Files it may change: go/replay_test.go, go/cgo/miecgo_test.go, python/tests/test_replay.py, docs/sverif/report.md. Limits: tests only. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given ten fresh tuples from the oracle generators, When the C, wasm, Go and Python replays run, Then each binding agrees with the Rust core within the spec bound.
2. Given the cgo binding, When its tests force the panic and unknown status paths, Then each path maps to its documented error.
3. Given the pure Go surface, When its tests list the bound functions, Then each unbound extension is named as an open row, and D5.7, D5.9 and D5.12 are yes or SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R4-5-UPSTREAM-MIEPYTHON-CHECK
TITLE: Settle the upstream miepython statements
SIZE: m
DEPENDS_ON: none
TEXT: F3 (D1.9, D2.12 of docs/sverif/report.md). No test is ignored now. Files it may change: tools/sverif/fresh_points.py, docs/sverif/report.md. Limits: tests only. miepython is not importable on the build boxes; the owner decides if an installed miepython (MIT) is provided or if the statements stay SKIPPED as not available. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given an installed miepython, When tools/sverif/fresh_points.py calls it at 10 fresh points, Then q_ext, q_sca, g, S1 and S2 agree with the Rust core to 1e-10 relative, and D2.12 is yes.
2. Given the public function list of the installed miepython, When it is compared with PLAN.md, Then each function is in scope or in the Later list, and D1.9 is yes.
3. Given no installed miepython, When the report is written, Then D1.9 and D2.12 are SKIPPED with the reason "upstream not available".

## Open-finding dispositions (2026-12-31)

The task descriptions above are historical. This table records the present evidence;
`repaired` refers to the named gap, not certification of a wider claim. No production
formula was changed. There was no ignored SVERIF test to enable.

| Finding / statement | Disposition and proof or reason |
|---|---|
| F1 / D3.8 | repaired previously; `cargo test --offline --locked -j 2 --test sverif` runs both subnormal tests without ignore. |
| F2 / D1.8, D6.1–3, D6.7 | repaired previously; `doc_contract_states_precision_and_runs_examples` remains enabled. |
| F3 / D1.9, D2.12 | Cannot close the upstream comparison offline: upstream not available. The approved mpmath/scipy routes are independent of Rust, but are not an independent Mie package. No package API inventory or comparison is claimed. |
| F3 / D2.14 | repaired for per-point calibration: `python3 tools/sverif/fresh_points.py --extensions-only` regenerates supplementary rows from mpmath and numpy mirrors; `fresh_f64` and `fresh_f32` check the generated row bounds. There are 22 size tuples per extension and precision, now including the minimum Mie size and x=1. The original diagonal g=u sampling tuples are supplemented with both endpoints and negative, zero and positive anisotropy. Multi-node distribution regimes are checked by the existing tests/size_distribution.rs oracle replay; fresh single-node means add 22 independent tuples. The focused phase_sampling and size_distribution suites accompany the fresh replay. |
| F3 / D3.16 | repaired for public result failures: `public_no_value_paths` reaches scalar overflow, complex-component overflow, zero backscatter, zero scattering and zero intensity, in addition to the existing invalid-input matrix. Error::NoValue uses a shared non-finite-result reason; these are causes, not separate enum variants. The defensive `series order exceeds u32` reason cannot be reached by a valid public size: x<=10000 implies fewer than 10176 terms, far below u32::MAX. |
| F3 / D4.4 | repaired in the assessment sentence: C8 gives integral over mu of (abs(S1)^2+abs(S2)^2) = x^2*Q_sca. `ten_fresh_phase_integrals` tests this constant at ten fresh points, to relative 1e-6, using composite Simpson quadrature. The historical checklist's extra factor 2 is not the tested identity. It is preserved as requested by the recorded owner answer; no task plan is rewritten. |
| F3 / D5.3 | repaired: `capi/tests/smoke.c` null_matrix/null_matrix_f32 check each required pointer of the original 44-function surface, argument-position status, detail code and untouched outputs/buffers. Detail is optional; successful NULL-detail calls remain in the same smoke suite. The C smoke command from tools/gate.sh passes 912 checks. New measured-number exports are outside this historical 44-function claim. |
| F3 / D5.5 | repaired: `node wasm/tests/replay.mjs target/wasm32-unknown-unknown/release/ricemath_mie_wasm.wasm < target/fixture_results.tsv` now checks NoValue exceptions for both precisions, through sizeParameter, crossSection, relativeIndex and rayleighQSca. The shared MieError transport is checked, not a claim that every bounded function admits overflow. |
| F3 / D5.7 | repaired for pure Go: TestPureGoExtensionSurface compiles all 21 extensions in both precisions, in addition to the 23 replayed APIs. The original assessment predates the current extension surface. Pure-Go coverage and cgo coverage must be distinguished: go/cgo/miecgo.go has a 23-operation dispatch; cgo's missing extensions are explicitly internal_coefficients, forward_amplitude, back_amplitude, q_ext_optical_theorem, lidar_ratio, single_scattering_albedo, mean_q_ext, mean_q_sca, mean_q_abs, anomalous_diffraction_q_ext, anomalous_diffraction_q_abs, rayleigh_q_back, rayleigh_q_ext_second_order, henyey_greenstein_phase, henyey_greenstein_sample, rayleigh_phase, rayleigh_phase_sample, radius_from_size_parameter, wavelength_from_size_parameter, efficiency_from_cross_section and mass_extinction_coefficient. Adding those exports is API work beyond repairing the historical test evidence; the complete pure-Go surface is present; cgo is explicitly limited to its original 23 operations. |
| F3 / D5.9 | repaired for the reachable unknown status: `TestUnknownOperation` calls the real dispatch default and verifies unknown_error/status 5. `TestFixtureAgreement` covers the 23 bound operations. A panic cannot be induced by valid public numerical arguments; adding a production panic-injection hook would change the API solely for testing. Panic mapping and the missing extension surface therefore remain SKIPPED, rather than being represented as covered by an unknown-status test. |
| F3 / D5.12 | repaired for ten fresh q_ext tuples: `ten_fresh_core_bits` in capi/tests/replay.rs checks exact C/core bits; wasm/tests/replay.mjs obtains the same tuples from the native fixture_results --sverif mode and checks wasm and Python/C results against core bits. `TestFreshAgreement` in go/cgo/miecgo_test.go checks the same first ten oracle tuples against both independent oracle bounds and the four-ULP Go/cgo allowance. This is a ten-tuple cross-language check, not fresh coverage of every API. |
| F3 / D7.2 | repaired for the supplementary fixed-256 extension bounds: calibrated derives each k from the independent numpy mirror error (four errors rounded up to a power of two, minimum 16); cancellation scales include C10 term sizes for endpoint amplitudes and propagated quotient terms for lidar ratio. The Rust replay also retains the former 256*eps*max(abs(oracle),1) ceiling, so no prior absolute check is weakened. Physical-helper and phase-sampling rows keep their existing bounds. |
| D7.3 | repaired assessment wording: no test in tests/sverif.rs is ignored; the old statement about a sole intentional ignore was stale. |
| D7.6 | Full gate execution is reserved for the factory by this session's instructions. Focused checks are recorded below; no fresh GATE GREEN result is claimed here. |

Focused proof commands: `cargo test --offline --locked -j 2 --test sverif`;
`cargo test --offline --locked -j 2 -p ricemath-mie-capi --test replay`;
the C smoke compile/run command from tools/gate.sh; the wasm replay command above;
`cd go && go test -tags ricemath_capi ./cgo -count=1`.

`extension_reference_coverage` is a regression check for the evidence repair: it requires
new negative-anisotropy endpoint tuples and a small-signal scale below one in each
precision. It fails against the original supplementary table, which had neither those
endpoints nor relative scales for Rayleigh backscatter. Existing fixed absolute ceilings
remain additional checks, so successful calibration does not weaken a prior comparison.

## Retained C review findings (2027-01-01)

All retained diagnostics from `capi/tests/smoke.c` are repaired. The original
`null_matrix` and `null_matrix_f32` expanded to a cognitive complexity of 228
and 845 statements each. The matrix now calls separate plain, Rayleigh, work,
edge-amplitude, angular and array groups. Shared typed state and verification
helpers keep each group within the existing lint limits. Declarations are
separate, and complex buffers are checked component by component, including
zero signs, instead of comparing struct representations. The same 152 null
calls (76 per precision) still check status, detail and untouched outputs.
No lint configuration, exception, pointer case or assertion was removed.

The regression check is the gate's existing clang-tidy invocation:
`clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet capi/tests/smoke.c -- -std=c99 -Icapi/include`.
It exited 1 before this repair with the retained memory-comparison, complexity,
function-size and declaration diagnostics; it exits 0 after the repair.
The strict GCC compile with `-fanalyzer` and cppcheck also exit 0.

Focused acceptance evidence:

- Criterion 1: the open-finding disposition table above gives every finding its
  proof or limit; `tests/sverif.rs::report_and_followup_contract` passes.
- Criterion 2: the clang-tidy regression check fails before this repair and passes
  after it. The gate's C99 smoke compile/run passes all 912 checks; the address
  and undefined-behavior sanitizer compile/run also passes all 912 checks.
  `tests/sverif.rs` passes 24 tests, none ignored, and
  `capi/tests/replay.rs` passes 5 tests, including `ten_fresh_core_bits`.
- Criterion 3: the affected C compile, lint and sanitizer steps are the focused
  checks for this repair. The full `tools/gate.sh` run is reserved for the factory;
  its exit status and final `GATE GREEN` line must be confirmed there. This
  repair does not assert a new full-gate result or a grade.
