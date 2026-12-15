I will inspect the plan and the existing Ada coefficient port.
This attempt addresses the reported 762-line change against the 400-line budget.
I will reuse existing Ada helpers and retain coefficient fixture and behavior tests.
I will run focused Ada checks and the declared project gate before finishing.
The existing change adds 762 lines across coefficient, Bessel, and test units. Baseline AUnit checks are running; shared calculation and paired coefficient assertions will remove duplication.
All 10 baseline AUnit tests passed in 1.04 seconds. I started with test refactoring and will share the external/internal coefficient traversal next.
- 2026-12-15T04:57:06Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: ada/src/ricemath_mie-bessel.adb, ada/src/ricemath_mie-bessel.ads, ada/src/ricemath_mie-coefficients.adb, ada/src/ricemath_mie-coefficients.ads, ada/src/ricemath_mie.adb, ada/src/ricemath_mie.ads, ada/tests/src/coefficient_tests.adb, ada/tests/src/coefficient_tests.ads, ada/tests/src/run_tests.adb, docs/worker-notes/demand-4cc18fe8c7224dd69a4eb2eb95893be7.md.
The shared traversal removes the duplicate internal-field loop. The compiler caught required helper declarations and alphabetical body ordering; I restored both before rerunning AUnit.
The shared traversal passes all 10 tests. The full gate is running. I am replacing duplicate scalar/complex declarations and bodies with Ada expression functions to reduce the remaining footprint.
Bessel expression functions compile with warnings as errors. The gate has passed Rust, C, wasm, and reached the remaining language checks; the full task still exceeds the requested total-line cap.
Generic wrapper instances in the same spec fail Ada elaboration, so I removed that attempt. The gate hit a read-only Go cache; the retry will use writable XDG cache and runtime directories without changing gate files.
The public API is preserved. Buffer validation now uses one pair-kind mapping, and Terms supplies the shared x check and count. The next build verifies error ordering after this consolidation.
I retained the original Count behavior on invalid m, and factored the internal oracle/X comparison into one assertion helper. All Rust property ports remain present; the unresolved work is the stricter total-line budget.
AUnit still passes all 10 tests and library formatting is clean. I kept the original replay assertions because the helper did not reduce total lines. The cache-adjusted full gate is still running.
The remaining change is correct under focused tests, but does not meet the requested 400-line total. I will report this as partial rather than remove required fixture or property coverage to satisfy the count.
The cache-adjusted gate passed Go lint, race tests, and cross-builds, then failed in its isolated Go archive step (tar rejected the archive). Ada builds, formatting, and all 10 AUnit tests passed separately. Final status: partial; the 400-line budget remains unmet, with 719 Ada added lines.
