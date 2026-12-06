Repair the reported post-check type errors within the existing refactor scope.
Reduce added helper functions to the stated budget while retaining lint cleanliness.
Preserve arithmetic, fixtures and public APIs; refresh only the generator manifest hash if needed.
Run focused lint and fixture checks, then the declared project gate.
Reproduced all four Pyright errors; worked around sandbox startup quota by launching in /tmp and changing into the checkout. Fixed tuple shape and module checks; consolidated three helpers to meet the budget.
Ruff and Pyright now pass on all three files; spec, fixture integrity and lint-baseline checks pass. Generator is not listed in MANIFEST, so no hash update is needed. Full gate is running.
Gate passed Rust, C, Python and 16,075 equal-bit wasm fixture rows; staticcheck stopped on a read-only default cache. Rerunning with XDG_CACHE_HOME inside target/.
Verified 108 status/provenance edge cases against the previous implementation and both subprocess output modes. Second gate attempt hit an LLVM linker bus error in doctests after the earlier run passed them; investigating runtime resource constraints.
Moved temporary build files and caches into target/ for the next gate attempt, avoiding read-only home caches and shared /tmp resource errors. No gate configuration or source outside the three scoped files was changed.
Gate now passes doctests, equal-bit wasm replay, Python, Go lint and Go race tests using writable temporary/cache directories; remaining binding checks are running.
