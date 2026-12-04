Repair retained Clippy failures in the C error-kind mutation tests.
Preserve exported API assertions and mutation coverage; change only authorized tests and task notes.
Run focused tests, mutation-tool availability checks, and tools/gate.sh.
The retained failures are two unchecked slices in check_detail; replaced both with checked get calls while preserving content and nul-padding assertions.
Focused regression tests pass (3 tests, 0.00 seconds); focused Clippy passes with warnings denied. Rerunning mutation coverage with two workers to preserve the repository CPU limit.
- 2026-12-04T11:55:14Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: capi/tests/mutants_1_error_kind.rs, docs/worker-notes/demand-eff3ada6d5d74a3293eefb0f82ce9478.md.
Formatting passes; mutation baseline passes. Mutation sweep is still running; no additional source changes are needed before the full gate.
Mutation rerun finished: 53 tested in 72 seconds, 45 caught, 7 unviable, 1 known copy_text timeout, 0 missed. The timeout mutation can loop without a bound; production code remains unchanged. Starting the full gate.
Full-gate formatting and workspace Clippy now pass, including the previously failing integration test; the gate has reached workspace tests.
Workspace tests, no_std builds, C smoke checks, WebAssembly replay, and Python binding checks pass. The full gate is continuing through language binding checks.
The gate stopped at Go staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target, without changing project configuration.
The gate rerun uses writable caches; monitoring its final checks. Production source and dependencies remain unchanged.
Go staticcheck and golangci-lint pass with writable caches; waiting for the remaining binding tests and final gate status.
Go cross builds and Perl tests pass (548 Perl assertions); MATLAB lint passes and Octave checks are running.
Complete: tools/gate.sh exits 0 and ends GATE GREEN with writable cache environment overrides. Focused tests and Clippy pass; mutation rerun has zero missed mutants. Only the regression test, mutation report, and required worker notes changed.
