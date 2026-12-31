Implement the shared language lint runner and move independent lint checks out of gate steps.
Add isolated temporary-repository tests for selection, findings, and missing tools.
Run focused tests, packaged-crate checks, and the complete language lint command; leave the full gate to factory.
Repository has no lint runner; CodeGraph has zero indexed files, so inspect gate commands directly. No changes to the task plan.
Regression tests failed as expected before lint.sh existed. Added the runner and moved independent checks; gate.d is absent, so added the command before GATE GREEN.
First focused run exposed a Python-dependent grep wrapper in the test PATH; use /usr/bin utilities. All-language lint passed C and Wasm and continues.
Three regression tests pass. Clippy found one std/core import issue, now fixed. Language lint has passed through Perl without source findings.
Excel selected the system ESLint instead of the gate-installed JavaScript tools; corrected PATH precedence to match the gate. Packaged-crate validation next.
Packaged-crate tests pass with repository tools absent. Focused lint, gate-scope, Ada gate tests and Clippy pass; running regression binary with empty HOME and system-only PATH.
Empty-HOME/system-PATH regression run passed all three tests. First full lint finished with only the corrected ESLint PATH failure; second timed run is in progress.
Preserved C# semantic formatting by moving its exact commands too; restore only offline framework metadata before no-restore formatting, with no native-library build.
C# full format checks pass after offline restore. Parts, repository basics, user-text checks and ARM64 gate regression tests pass. Waiting for timed lint completion before final validation.
A timed lint process overlapped an edit and hit the changed script tail. Syntax checks and focused tests pass on the final file; rerunning all languages without editing the runner.
Final validation in progress; script and gate syntax are valid. No library sources, fixtures, dependencies or task plan changed.
- 2026-12-31T12:39:36Z launcher: no commit for 60 s; 580 s elapsed. Files changed so far: CHANGELOG.d/lint-script.md, docs/worker-notes/demand-6c87a26daf0d41ac9c0f6ef858e57fb5.md, php/gate.sh, tests/lint_script.rs, tools/gate.sh, tools/lint.sh.
Final immutable-script lint run has passed C, Wasm, Go, Ada, R, Java, C#, Fortran, COBOL and Perl; remaining languages still running. Final empty-HOME regression run and whitespace checks pass.
Final all-language lint completed: exit 0, elapsed 154.2 seconds.
COMPLETE: final tools/lint.sh --all passed all 17 languages in 154.2 seconds. Three regression tests pass normally, with empty HOME/system PATH, and from the packaged crate; focused Clippy, Ada gate, gate-scope, ARM64 regression, basics, user-text and lint-standard checks pass. Full gate intentionally reserved for factory under session instructions.
