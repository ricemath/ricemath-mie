Port the seven physical and five Rayleigh functions into Go, preserving Rust checks and arithmetic.
Write table-driven fixture and property tests first, including public API coverage.
Change only the four assigned Go files plus this required worker note.
Run focused Go tests and the project gate; record any limits here.
Read the Rust implementations and tests; CodeGraph has no source symbols, so direct source reads are needed. Writing failing Go tests now.
Both test files now cover 499 fixture rows per precision, physical properties, Rayleigh limits, ordered errors and all 44 public Rust functions. Running the expected failing build before implementation.
Implemented all twelve functions, with shared Rayleigh factor checks and Rust operation order. Formatting and focused validation follow.
The preimplementation test failed on undefined functions as required. The four Go files total 561 lines; focused race tests are running after formatting.
Focused replay found a missing-argument marker in the two-argument physical fixture rows. The helper now treats that unused field as optional; the full gate is running.
All numerical and property checks pass. Physical fixture files actually contain 80 rows each, not the packet count of 79; corrected only the test count, preserving every fixture row.
Rayleigh replays and all property tests pass. Gosec flagged variable source paths in API coverage; switched to a bounded os.Root, matching the existing fixture reader.
Focused race tests pass, including all 44 API mappings. Added explicit rounding before Rayleigh sums to preserve Rust arithmetic on targets that can fuse products and sums.
Lint caught that os.Root.ReadFile requires Go 1.25 while the module targets 1.24. Replaced it with Root.Open and io.ReadAll; no lint suppression or module change.
The full gate has passed Rust, no_std, C, and WebAssembly checks, including exact-bit fixture replay. Waiting for Python and Go stages; source and fixtures remain unchanged.
Go lint reports zero issues. The gate stopped because staticcheck tried to write its cache outside the writable sandbox; rerunning with caches under /tmp. The dependency comparison includes an inherited AGENTS.md change; this row did not edit it.
Final arithmetic review matches the Rust formulas and input order. The replay total is 500 rows per precision (300 main, 80 physical, 120 Rayleigh); all requested Rust property tests are represented.
The second gate passed Python tests (86), Go build and vet, and Go formatting. It is running static analysis with writable caches; git diff --check is clean.
Go static analysis reports zero issues; the complete Go race suite and benchmark pass. The final gate stage is cross-building all six requested targets.
Completed: all 12 Go functions, 1,000 fixture replays across both precisions, all requested property tests, and the 44-function coverage check. The full gate exited 0 with GATE GREEN, including race tests and six cross-build targets. Only the four assigned Go files and this required note were authored; no tests were omitted.
