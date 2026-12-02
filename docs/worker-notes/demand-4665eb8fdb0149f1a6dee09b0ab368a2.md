Port the four Mueller and six phase functions into the existing Go API.
Write fixture replay and Rust property-test ports before implementation.
Preserve Rust validation order and floating-point operation order.
Run focused Go tests, race tests, and the declared project gate; leave commits to the launcher.
- 2026-12-02T20:54:36Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-4665eb8fdb0149f1a6dee09b0ab368a2.md.
Named Rust sources reviewed; CodeGraph contains no indexed code. Added table-driven replay, error-order, matrix, normalization, and sampling tests first.
Tests failed on the base with missing function errors, as required. Implemented all ten functions, preserving explicit product rounding and validation order; focused replay run started.
All 4194 f64 and 4117 f32 Mie replay rows pass. Both sampling files actually contain 224 rows (including four errors), not the packet stated 223; all values pass and the row-count assertion now covers all 224 without fixture edits.
Focused replay values all pass; Go lint reports zero issues. Race tests and full gate are running. Reviewed explicit product rounding in the analytic phase formulas.
Focused race tests pass in 5.032 seconds. Diff against the dependency head contains exactly four Go files plus the required worker notes; all Rust test ports retained. Full gate has passed fixture, spec, doc, Rust lint, C lint, JavaScript lint, Python lint, and shell checks.
Full gate passed Rust workspace tests, no_std tests, validation-report comparison, rustdoc, microcontroller builds, and C smoke/examples. WebAssembly checks now running; no source changes needed.
WebAssembly replay passed 16075 fixture rows with equal bits, types and examples passed, Python lint passed. Gate is finishing Python tests before Go lint/race/cross-build checks.
Gate reached Go lint after all earlier checks passed, including 86 Python tests. Staticcheck failed writing its default read-only cache; rerunning the unchanged gate with writable temporary cache environment variables.
Gate rerun with temporary staticcheck and lint caches passed earlier checks again; no implementation changes since the rounding review. Waiting for the remaining gate stages.
Temporary cache paths resolved the gate environment failure. Go staticcheck/lint passed with zero issues; full Go race suite passed in 7.752 seconds. Cross-builds are the final remaining gate stage.
Final: tools/gate.sh exited 0 with last line GATE GREEN, including all cross-builds. All ten functions and every requested Rust property-test port are present. Fixtures unchanged; sampling replay covers the actual 224 rows per precision. Four Go files plus required notes changed; launcher handles commits.
