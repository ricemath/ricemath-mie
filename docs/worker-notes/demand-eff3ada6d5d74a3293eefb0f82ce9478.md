Repair retained Clippy failures in the C error-kind mutation tests.
Preserve exported API assertions and mutation coverage; change only authorized tests and task notes.
Run focused tests, mutation-tool availability checks, and tools/gate.sh.
The retained failures are two unchecked slices in check_detail; replaced both with checked get calls while preserving content and nul-padding assertions.
Focused regression tests pass (3 tests, 0.00 seconds); focused Clippy passes with warnings denied. Rerunning mutation coverage with two workers to preserve the repository CPU limit.
