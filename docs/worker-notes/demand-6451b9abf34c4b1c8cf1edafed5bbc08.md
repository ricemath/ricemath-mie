# Worker notes: MIE-C-STRING-TESTS-COMPARE-THE-TEXT

- Plan: read AGENTS.md, find `.as_ptr()` inside asserts in wasm/ and capi/ tests.
- Replace address comparisons with text comparisons via `CStr::from_ptr`.
- No change to results, tolerances or reference values; tests only.
- Run only the focused tests and the fmt/clippy checks for changed files (no full gate).
- Done: wasm/src/lib.rs names_and_version compares C text via CStr::from_ptr; CHANGELOG line added.
- Ran: cargo fmt --check (clean), cargo test names_and_version (ok). capi has no address asserts.
- Last: committed; full gate not run here (factory runs it).
