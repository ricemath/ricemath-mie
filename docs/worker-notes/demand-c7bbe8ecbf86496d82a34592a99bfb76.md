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
Gate reached MATLAB: all 16,075 replay rows match, but test_pkg reports 1 of 2 passed and stops the gate. Investigating whether packaging needs another writable environment path; scoped lint/type fixes remain green.
MATLAB package test intentionally rejects temporary package builds inside the checkout. Rerunning with the dedicated permitted task temporary directory outside the checkout and writable target/ caches.
Final gate rerun continues with dedicated external temporary storage; Rust, C, wasm and Python checks pass again. Awaiting completion of binding checks.
All gate stages through Excel passed; final XLL harness hit Wine read-only /run/user/1000. Rerunning the unchanged gate with a private writable XDG_RUNTIME_DIR in the permitted task temporary area.
Final: four Pyright errors fixed and three helpers removed to address the 15-to-12 function budget; arithmetic, fixtures and APIs unchanged. Ruff/Pyright and 108 equivalence cases pass. Gate stages through XLL compilation passed across attempts; no GATE GREEN because the final harness hit read-only Wine runtime storage and a subsequent run hit temporary disk quota. Full gate needs rerun with sufficient writable temporary/runtime storage.
