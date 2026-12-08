# MIE-CROSS-1-SVERIF notes
- Plan: read tests/sverif.rs line 133, find why index_and_size_corners_are_finite_or_no_value fails on aarch64/riscv64/s390x (qemu), fix the platform-dependent code path, add regression test, run gate.
