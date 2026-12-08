# MIE-CROSS-1-SVERIF notes
- Plan: read tests/sverif.rs line 133, find why index_and_size_corners_are_finite_or_no_value fails on aarch64/riscv64/s390x (qemu), fix the platform-dependent code path, add regression test, run gate.
- host debug run passes in 3.8s; failure is the 5s time assert under qemu (~20x slower). Hot spot: log_derivative complex recurrence from ~1e7 for x=1e4,|m|=1000. Measuring release.
- added one-axis fast path in src/bessel.rs log_derivative (bit-identical, unit test compares bits vs complex steps); timing sverif next
- fast path + dev opt-level=3: host 0.25s, but s390x qemu still fails time assert; investigating
- removed redundant finite check; qemu: riscv64 1.7s pass, s390x 6.4s, aarch64 11s fail. Bit-exact recurrence of ~2e7 serial divisions is the floor. Running fmt/clippy/tests.
- 2026-12-08T04:57:33Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-3eae709a0f0c4de2a422b57fdd9c1c3a.md, src/bessel.rs.
- wrote NEEDS_OWNER.json: bit-identity + 5s limit cannot both hold under qemu aarch64/s390x; kept bit-identical speedup (src/bessel.rs log_derivative axis steps, Cargo.toml dev opt-level=3 for package). fmt/clippy/workspace tests green.
- last: stopping with owner question.
