Port the four Mueller and six phase functions into the existing Go API.
Write fixture replay and Rust property-test ports before implementation.
Preserve Rust validation order and floating-point operation order.
Run focused Go tests, race tests, and the declared project gate; leave commits to the launcher.
- 2026-12-02T20:54:36Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-4665eb8fdb0149f1a6dee09b0ab368a2.md.
Named Rust sources reviewed; CodeGraph contains no indexed code. Added table-driven replay, error-order, matrix, normalization, and sampling tests first.
Tests failed on the base with missing function errors, as required. Implemented all ten functions, preserving explicit product rounding and validation order; focused replay run started.
