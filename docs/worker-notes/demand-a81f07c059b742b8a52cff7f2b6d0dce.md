# demand-a81f07c0 MIE-CROSS-1-SVERIF
Plan: read tests/sverif.rs:133 (index_and_size_corners_are_finite_or_no_value), find why it panics under qemu on aarch64/riscv64/s390x.
Times 51-77s under emulation suggest a time limit assert, not a numeric fault; check that first.
Fix the cause without changing fixtures or tolerances; keep tools/gate.sh green.
- Cause: 5 s time assert, not numerics. Prior run made log_derivative axis steps + opt-level 3; aarch64 11 s, s390x 6.4 s still.
- Next: test computes q_ext(MAX,m) twice per axis m (x=1 and x=100 give the same call): compute once. In log_derivative axis loop replace int->float conversion and float compare by integer bit ops (softfloat helper calls under qemu). No qemu here to time it.
- added exact_f64/is_nonzero (integer-only) in bessel.rs log_derivative axis loop + unit test; host corner test 0.24 s; lib tests pass. Running gate next.
- 2026-12-08T05:13:56Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-a81f07c059b742b8a52cff7f2b6d0dce.md, src/bessel.rs.
- 2026-12-08T05:15:27Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-a81f07c059b742b8a52cff7f2b6d0dce.md, src/bessel.rs.
- 2026-12-08T05:16:27Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-a81f07c059b742b8a52cff7f2b6d0dce.md, src/bessel.rs.
- 2026-12-08T05:17:27Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-a81f07c059b742b8a52cff7f2b6d0dce.md, src/bessel.rs.
- 2026-12-08T05:18:28Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/worker-notes/demand-a81f07c059b742b8a52cff7f2b6d0dce.md, src/bessel.rs.
- 2026-12-08T05:19:28Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: docs/worker-notes/demand-a81f07c059b742b8a52cff7f2b6d0dce.md, src/bessel.rs.
- 2026-12-08T05:20:28Z launcher: no commit for 60 s; 572 s elapsed. Files changed so far: docs/worker-notes/demand-a81f07c059b742b8a52cff7f2b6d0dce.md, src/bessel.rs.
- 2026-12-08T05:21:28Z launcher: no commit for 60 s; 632 s elapsed. Files changed so far: docs/worker-notes/demand-a81f07c059b742b8a52cff7f2b6d0dce.md, src/bessel.rs.
- last: gate GREEN on host. Cross qemu timing not measurable here (no qemu). Estimate: s390x likely under 5 s, aarch64 likely still over. Stopping.
