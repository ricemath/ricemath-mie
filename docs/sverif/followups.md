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
