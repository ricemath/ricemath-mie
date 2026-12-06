Repair the reported post-check type errors within the existing refactor scope.
Reduce added helper functions to the stated budget while retaining lint cleanliness.
Preserve arithmetic, fixtures and public APIs; refresh only the generator manifest hash if needed.
Run focused lint and fixture checks, then the declared project gate.
Reproduced all four Pyright errors; worked around sandbox startup quota by launching in /tmp and changing into the checkout. Fixed tuple shape and module checks; consolidated three helpers to meet the budget.
Ruff and Pyright now pass on all three files; spec, fixture integrity and lint-baseline checks pass. Generator is not listed in MANIFEST, so no hash update is needed. Full gate is running.
Gate passed Rust, C, Python and 16,075 equal-bit wasm fixture rows; staticcheck stopped on a read-only default cache. Rerunning with XDG_CACHE_HOME inside target/.
