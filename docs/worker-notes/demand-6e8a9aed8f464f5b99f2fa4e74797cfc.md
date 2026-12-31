Plan: fix capi/tests/soname_linux.rs to search CARGO_TARGET_DIR/target/release paths and skip with a message on musl/cross; add C-lib build step to release-ci.yml/platform-tests.yml; run focused test only (no whole gate).
Edited soname test
Workflow edited (native, musl, emulated build steps). Focused soname test passed. Committing.
