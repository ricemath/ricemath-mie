I will fix the reported typing and unused-attribute findings in the SVERIF generator.
I will preserve the existing verification scope and generated reference values.
I will run focused checks and the repository gate to verify the correction.
Replaced untyped keyword options with explicit selection/cross parameters and used SupportsFloat for scales; precision now uses the mpmath context manager.
Focused Rust tests passed (11 passed, one known ignored F1); the ignored test fails with Ok coefficients containing NaN as documented. Initial lint edits exposed Ruff/vulture constraints; reduced the fix to an explicit tuple cast and float protocol.
Pyright and vulture findings are addressed without extra parameters or a new options class; the local oracle venv is available for an exact regeneration check. Gate attempts caught transient lint errors during editing; rerunning after lint checks pass.
All targeted lint checks pass. Independently regenerated 1,200 extension rows in both precisions; each matches the existing TSV exactly. The final full gate is running.
The exact oracle regeneration passed for all 1,200 extension rows. The final gate passed repository lint and the Rust SVERIF suite; broader binding checks are still running.
The gate passed Rust/no_std builds, C checks, WebAssembly replay (16,075 matching rows), and Python tests (86 passed); Go and later bindings remain.
Go race tests/cross builds and all 548 Perl tests passed; MATLAB lint passed and Octave checks are running. No protected source or reference file changed.
- 2026-12-06T23:55:21Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/sverif/followups.md, docs/sverif/report.md, docs/worker-notes/demand-1ed5129c938f496ca4bfb3bd24aaf902.md, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py.
MATLAB fixture replay reported 16,075 rows with no differences, though Octave emitted the existing package-path assertion; Excel Node tests passed (24). The gate is at XLL checks.
Final: reported Pyright/Vulture findings fixed; lint checks, focused tests and exact extension regeneration pass. The full gate reaches the final XLL harness and exits 1 because Wine socket creation is blocked by the read-only runtime filesystem; this limitation remains documented in the report.
