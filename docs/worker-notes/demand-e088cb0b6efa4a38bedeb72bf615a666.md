Trim cross-function identity tests below 150 lines while retaining task coverage.
Review project signatures and existing test conventions before editing.
Run focused Rust test, then gate if time permits; keep changes inside assigned test path plus required notes.
CodeGraph index was stale for Rust and returned no symbols; inspected named sources directly.
Removed redundant diagnostic context from the shared assertion helper; all identity groups remain.
Focused cargo test passes: 2 tests in 0.67s. File is 141 lines, below 150-line budget.
