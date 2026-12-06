Verify the release definitions against the existing Rust implementation and present bindings.
Generate independent fresh reference points and add replay and property tests without changing production code.
Record evidence, skipped checks, grades, and concrete follow-up rows, then run the project gate.
Read the checklist, oracle definitions and binding replay adapters; default and system Python lack oracle packages. Checking local package cache; production paths remain unchanged.
Found locally cached oracle packages and created an isolated target environment without network access. Started the gate and the initial failing fresh-table test before generating references.
The first gate reached Rust tests; its only failure was the intentionally absent fresh table. Cached binary packages require Python 3.13; generation now uses that local interpreter. Added generic replay dispatch and dirty-work, buffer-length and extreme-input checks.
Fresh generation covers twenty core cases with the oracle's original condition scales and mirror-derived multipliers; extension checks use independent formulas. Inspecting subnormal index behavior and documentation precision rules while generation runs.
Documentation/spec lint confirms 18 specs and 44 implemented functions. Coverage tool is installed but llvm-tools is absent; its attempted component setup failed on the read-only cache, so coverage is SKIPPED. Added a quarantined regression for coefficient finiteness at a subnormal index.
Independent mpmath evaluation gives finite coefficients for the minimum positive f64 index; the coefficient API lacks the finite-result check used by efficiencies. Preparing the evidence report and grouped follow-ups; no production fix is permitted here.
- 2026-12-06T23:22:39Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/worker-notes/demand-1ed5129c938f496ca4bfb3bd24aaf902.md, tests/sverif.rs, tools/sverif/fresh_points.py.
