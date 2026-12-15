I will port the coefficient API to Ada using the Rust definitions and existing Ada helpers.
I will write fixture replay and API checks first, then verify that they fail before implementation.
I will preserve operation order, error values, caller-owned work arrays, and the existing project layout.
I will run the focused Ada tests and the declared project gate before handing in the change.
Read the Ada helpers, Rust recurrence, coefficient fixtures, and Go replay; next I write the failing AUnit coverage.
- 2026-12-15T04:21:31Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: ada/tests/src/coefficient_tests.adb, ada/tests/src/coefficient_tests.ads, ada/tests/src/run_tests.adb, docs/worker-notes/demand-4cc18fe8c7224dd69a4eb2eb95893be7.md.
New AUnit tests failed as expected because the coefficient package did not exist. Added the recurrence and coefficient implementation; next compile and resolve Ada diagnostics.
Both precision replays of external coefficients passed on the first execution. Internal fixture values also passed; the asserted total needs to include its error rows.
All nine AUnit cases pass, including every external and internal fixture row in both precisions. Added first-row handling for the headerless internal fixture tables. Started the full gate and now extend edge-case properties.
Added the Rust surface-continuity, subnormal-index, and cross-precision tests; compiling these extra edge cases while the full gate progresses.
All ten AUnit tests pass, including subnormal indices, surface continuity, and f32/f64 agreement. Internal replay now compares in f64 with the fixture bound and checks term counts and untouched tails.
AUnit finished in 1.02 seconds and GNATformat check passed. No numerical tolerance changes were needed; waiting for the full repository gate.
- 2026-12-15T04:27:07Z launcher: no commit for 61 s; 518 s elapsed. Files changed so far: ada/src/ricemath_mie-bessel.adb, ada/src/ricemath_mie-bessel.ads, ada/src/ricemath_mie-coefficients.adb, ada/src/ricemath_mie-coefficients.ads, ada/src/ricemath_mie.adb, ada/src/ricemath_mie.ads, ada/tests/src/coefficient_tests.adb, ada/tests/src/coefficient_tests.ads, ada/tests/src/run_tests.adb, docs/worker-notes/demand-4cc18fe8c7224dd69a4eb2eb95893be7.md.
The full gate passed the standard Rust tests and is building the no_std test configuration; Ada implementation and focused tests remain complete.
Waiting on the unchanged no_std gate build. Focused Ada replay, properties, warnings-as-errors build, and formatting have passed.
The gate passed no_std tests, documentation, microcontroller builds, and C smoke checks; WebAssembly replay is running.
Matched the Rust property-test input sets, including x=300 and the 10+10i dipole case; focused verification repeated for this coverage change.
Expanded Rust-equivalent property inputs pass in both Ada precisions. The repository gate passed Python native-module tests and built the wheel.
The full gate stopped at Go staticcheck because its default cache is read-only. Rerunning with XDG and golangci caches under target/, without changing project configuration.
The gate rerun uses writable tool caches; no implementation changes are pending.
The rerun passed the Rust, C, and WebAssembly checks again; awaiting the remaining language bindings.
Python native tests and wheel build passed again; waiting for Go checks with the writable cache.
Go staticcheck and golangci-lint passed with zero issues using target/ caches; race tests are running.
Go race tests and benchmark checks passed; cross-platform builds are running before the Ada gate steps.
Go cross builds passed, but the standalone-Go step failed because git archive did not emit a tar archive. Investigating the checkout tool behavior; Ada verification is already green.
Confirmed that the Git shim truncates binary archive output; /usr/bin/git produces a valid archive. Rerunning the gate with the system Git for its read-only archive step.
The gate rerun uses system Git for valid binary archives and writable caches; all project source changes remain limited to Ada and the required worker notes.
The system-Git rerun passed Rust, C, and WebAssembly again and continues through Python.
- 2026-12-15T04:39:19Z launcher: no commit for 60 s; 1250 s elapsed. Files changed so far: ada/src/ricemath_mie-bessel.adb, ada/src/ricemath_mie-bessel.ads, ada/src/ricemath_mie-coefficients.adb, ada/src/ricemath_mie-coefficients.ads, ada/src/ricemath_mie.adb, ada/src/ricemath_mie.ads, ada/tests/src/coefficient_tests.adb, ada/tests/src/coefficient_tests.ads, ada/tests/src/run_tests.adb, docs/worker-notes/demand-4cc18fe8c7224dd69a4eb2eb95893be7.md.
Python package tests passed again; the corrected gate environment is now running the Go checks.
The gate passed standalone Go, Ada warnings-as-errors build, GNATformat, and all ten AUnit tests; GNATcheck is unavailable. Remaining wrapper checks continue.
Perl repository and standalone-package tests passed. MATLAB lint checks passed, and Octave tests are running.
MATLAB replay passed 16075 rows and all 27 Excel custom-function tests passed; final add-in build checks continue.
Excel build and XLL cross-build/lint checks passed; the XLL harness is running under Wine.
Wine could not write /run/user/1000/wine. Rerunning the gate with XDG_RUNTIME_DIR under target/, retaining writable caches and system Git.
- 2026-12-15T04:43:52Z launcher: no commit for 60 s; 1522 s elapsed. Files changed so far: ada/src/ricemath_mie-bessel.adb, ada/src/ricemath_mie-bessel.ads, ada/src/ricemath_mie-coefficients.adb, ada/src/ricemath_mie-coefficients.ads, ada/src/ricemath_mie.adb, ada/src/ricemath_mie.ads, ada/tests/src/coefficient_tests.adb, ada/tests/src/coefficient_tests.ads, ada/tests/src/run_tests.adb, docs/worker-notes/demand-4cc18fe8c7224dd69a4eb2eb95893be7.md.
The final gate rerun uses writable cache and runtime directories plus system Git; no project configuration was changed.
