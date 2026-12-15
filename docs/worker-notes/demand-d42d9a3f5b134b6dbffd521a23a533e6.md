Will update the crates.io release workflow to use the organization token in its publish step.
Will preserve existing workflow safeguards and add a negative check for token placement.
Will first demonstrate failing release-workflow coverage, then run the focused test and project gate offline.
Will limit edits to the release workflow, its test, and this required work record.
Updated the release-workflow assertions first and confirmed both new tests failed on OIDC; now changed only the requested workflow lines and will run the full Node suite and gate.
Corrected a job-boundary extraction error exposed by the positive test; all 89 Node prerequisite tests now pass, including both misplaced-token cases. The offline gate has passed workflow checks and reached Rust linting.
The offline gate passed prerequisite tests, pinned-action checks, fixture/spec checks, and Rust clippy; remaining language and build checks are running with the gate's CPU limits.
The gate continues through repository tests and builds; no additional code changes are needed after the passing release regression suite.
Waiting for the existing Rust test build in the full gate; the gate has not reported a failure and the focused tests remain green.
Standard Rust tests and validation-report comparison passed; the gate is building and running the no_std suite next.
The no_std test build is still running without a reported failure; waiting for the remaining mandatory gate checks.
Rust standard/no_std tests, documentation, microcontroller builds, and C smoke checks passed; the gate is now checking WebAssembly and language bindings.
WebAssembly fixture replay matched all 16075 rows bit for bit, and C/JavaScript documentation checks passed; Python binding checks are running next.
Python native error tests passed (19 tests); the gate is building the local wheel for its offline installation and replay checks.
Local wheel checks and all 137 Python package tests passed; the gate is now checking Go.
The gate stopped because staticcheck's default cache is read-only in this sandbox. Rerunning the unchanged gate with XDG_CACHE_HOME under target/ while retaining Go's existing build cache.
The gate rerun is using the writable task cache; prior code/test results are unchanged and no further implementation edits were made.
The full gate rerun has repeated the workflow and Rust checks successfully so far; waiting to confirm Go lint and the final binding checks with the writable cache.
The cache-adjusted gate rerun passed Rust, C, and WebAssembly again and advanced through Python wheel validation; awaiting remaining language checks.
Python checks passed again and the gate reached Go checks; waiting for staticcheck to confirm the writable-cache workaround.
Staticcheck and golangci-lint passed with the writable cache; Go race tests and benchmarks are running next.
Go lint, race tests, benchmarks, and cross builds passed. The isolated-module check failed because launcher-shim git archive did not produce tar; system Git archive verified successfully. Rerunning the unchanged gate with system Git on PATH and the writable cache.
The final gate rerun uses only environment adjustments for sandbox cache permissions and the archive-capable Git binary; the implementation remains unchanged.
System Git produced a valid archive before the final rerun; the unchanged gate has passed Rust and C again and is progressing through the bindings.
The final rerun is completing the local Python wheel checks; no additional source edits or gate failures have occurred.
Go lint, race tests, and cross builds passed again; the gate reached the isolated Go module test using the verified system Git archive.
The isolated Go module check and Ada build, format, analysis, and AUnit checks passed; Perl checks are now running.
Perl and its standalone distribution checks passed; MATLAB generated-file, lint, MEX, and Octave checks are in progress.
MATLAB/Octave and Excel add-in checks passed; the gate is running XLL cross-build and lint checks.
The gate passed every earlier language check but exited at the final XLL Wine harness. Running that existing final command directly to identify the remaining environment failure.
The final Wine command fails before executing the harness: wineserver cannot create /run/user/1000/wine/server-802-18454dc on the read-only filesystem. XDG_RUNTIME_DIR and TMPDIR pointed at target/gate-runtime did not resolve it; no system paths or gate code were changed.
Finished: requested workflow/token checks and both misplaced-token regressions are written; all 89 Node tests passed. The full offline gate passed all stages through XLL build/lint but cannot reach GATE GREEN here because the final Wine harness is blocked by runtime filesystem permissions.
