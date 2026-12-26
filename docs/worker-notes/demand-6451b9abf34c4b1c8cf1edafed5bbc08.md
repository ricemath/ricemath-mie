# Worker notes: MIE-C-STRING-TESTS-COMPARE-THE-TEXT

- Plan: read AGENTS.md, find `.as_ptr()` inside asserts in wasm/ and capi/ tests.
- Replace address comparisons with text comparisons via `CStr::from_ptr`.
- No change to results, tolerances or reference values; tests only.
- Run only the focused tests and the fmt/clippy checks for changed files (no full gate).
