I will check the repository rules and the verification followups before changing code.
This attempt targets the reported redundant complex conversion in the fresh-point generator.
I will preserve the existing verification work and run focused checks for the changed generator.
The full project gate is reserved for the factory, as required by this packet.
Reproduced FURB123 before the edit; removed only the redundant complex conversion. Refurb and focused ruff passed. mw-test could not collect Rust tests because it supplied --collect-only to cargo; next run the named Rust test directly.
The literal suggested cast replacement failed for numpy.float32: mpmath cannot convert it directly. Passing float real/imaginary components preserves the old conversion while removing FURB123. The named Rust SVERIF target passed all 24 tests in 0.32 s.
Finished: refurb and focused ruff pass; 12 scalar/precision cases match the original generated rows, including nonzero calibration errors. git diff --check passes. Whole-gate execution remains with the factory; no GATE GREEN result is claimed in this run.
