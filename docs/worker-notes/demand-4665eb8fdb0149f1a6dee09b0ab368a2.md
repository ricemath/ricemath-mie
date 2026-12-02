Repair attempt: reduce Go Mueller and phase additions to the enforced 400-line budget.
Preserve public behavior and fixture replay coverage; consolidate repeated tests where useful.
Run focused Go tests and the declared project gate; leave changes for launcher commit.
Found 423 Go lines; reuse existing checkObservable assertions to remove duplication without losing coverage.
Reused existing checkObservable and centralized angular error checks; retained all assertions and replay rows. Focused race tests passed before edits.
Final Go code is 392 lines; focused race tests pass after consolidation. Full gate is running; no fixtures or existing helpers changed.
Gate passed Rust, C, WebAssembly and Python checks but staticcheck cache was read-only; rerunning with writable temporary caches.
Complete: gate exits 0 with GATE GREEN using temporary caches; focused race tests pass. Total additions: 400 lines including this required note.
