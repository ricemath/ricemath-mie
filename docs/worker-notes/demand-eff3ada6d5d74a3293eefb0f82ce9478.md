Repair retained Clippy failures in the C error-kind mutation tests.
Preserve exported API assertions and mutation coverage; change only authorized tests and task notes.
Run focused tests, mutation-tool availability checks, and tools/gate.sh.
The retained failures are two unchecked slices in check_detail; replaced both with checked get calls while preserving content and nul-padding assertions.
Focused regression tests pass (3 tests, 0.00 seconds); focused Clippy passes with warnings denied. Rerunning mutation coverage with two workers to preserve the repository CPU limit.
- 2026-12-04T11:55:14Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: capi/tests/mutants_1_error_kind.rs, docs/worker-notes/demand-eff3ada6d5d74a3293eefb0f82ce9478.md.
