Reduce the physical and Rayleigh Go port to the enforced 400-line budget.
Preserve the twelve public functions, fixture replays, and meaningful property coverage.
Inspect shared helpers before consolidating duplicate validation and test setup.
Run focused Go tests and the declared project gate; leave git writes to the launcher.
Inspected the four existing Go files; consolidating repeated validation and replay/property setup without changing fixtures or API.
Shared positive-input validation and replay orchestration; reused existing QExt/QSca and confined source reads for parity checks.
Reduced duplicate tests and retained argument-order checks; focused race tests started before the gate.
Focused build exposed Go 1.24 incompatibility in Root.ReadFile; restored Open/ReadAll. Further reduction targets checks already proved by fixture rows.
Focused race tests passed all replays, physical/Rayleigh properties, and 44-function parity. Four Go files now total 400 lines; running full gate.
Four Go files total exactly 400 lines. Gate passed Rust, C, and WebAssembly checks; remaining package and Go checks are running.
Gate reached Go lint, then staticcheck could not write its external cache. Rerunning with temporary writable cache paths; no repository configuration change.
Gate rerun passed fixture integrity, Rust/no_std, C, WebAssembly, Python, and Go build/format checks; Go analysis now uses writable temporary caches.
Complete: four Go files reduced from 568 to 400 lines. Focused race tests passed; full tools/gate.sh exited 0 with GATE GREEN using temporary lint caches. All requested property behaviors remain covered directly or by fixture replays.
