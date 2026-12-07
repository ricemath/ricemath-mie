# Worker notes: MIE-MUTANTS-3-BACKSCATTER-FLOAT-COEFFICIENTS-AMPLITUDE
Plan: read AGENTS.md, then the mutated functions (back_amplitude, q_back, lidar_ratio, fill_work, fill, narrow_f64, recurrence_index).
Write tests in tests/mutants_3_backscatter_float.rs (public API) or #[cfg(test)] modules for private fns.
Verify each kill by hand-mutating where cargo-mutants is absent; document equivalents in docs/mutants/3-backscatter-float.md.
Finish with tools/gate.sh.
- tests written for narrow_f64 (NaN payload, exponent -150); others judged equivalent; cargo mutants needs approval here, so checking by hand.
- hand-verified: 3 killed, float:119, coeff:295/319, backscatter:89 survive full suite (equivalent). Doc written. Running gate.
- 2026-12-07T19:02:04Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, src/backscatter.rs, src/coefficients.rs, src/float.rs, tests/mutants_3_backscatter_float.rs.
- 2026-12-07T19:03:05Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, src/backscatter.rs, src/coefficients.rs, src/float.rs, tests/mutants_3_backscatter_float.rs.
- 2026-12-07T19:04:05Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, src/backscatter.rs, src/coefficients.rs, src/float.rs, tests/mutants_3_backscatter_float.rs.
- 2026-12-07T19:05:05Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, src/backscatter.rs, src/coefficients.rs, src/float.rs, tests/mutants_3_backscatter_float.rs.
- 2026-12-07T19:06:06Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, src/backscatter.rs, src/coefficients.rs, src/float.rs, tests/mutants_3_backscatter_float.rs.
- 2026-12-07T19:07:06Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, src/backscatter.rs, src/coefficients.rs, src/float.rs, tests/mutants_3_backscatter_float.rs.
- 2026-12-07T19:08:07Z launcher: no commit for 60 s; 633 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, src/backscatter.rs, src/coefficients.rs, src/float.rs, tests/mutants_3_backscatter_float.rs.
- gate GREEN; 3 killed, 10 equivalent documented; cargo mutants rerun not possible (command needs approval in this session). Done.
- launcher snapshots had captured hand mutants in src/; restored src/ from base 047b8db, re-running gate.
- 2026-12-07T19:09:37Z launcher: no commit for 60 s; 724 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, tests/mutants_3_backscatter_float.rs.
- 2026-12-07T19:10:37Z launcher: no commit for 60 s; 784 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, tests/mutants_3_backscatter_float.rs.
- 2026-12-07T19:11:38Z launcher: no commit for 60 s; 844 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, tests/mutants_3_backscatter_float.rs.
- 2026-12-07T19:12:38Z launcher: no commit for 60 s; 905 s elapsed. Files changed so far: docs/mutants/3-backscatter-float.md, docs/worker-notes/demand-ae0e5f83d7f545d890a5efbc9b4aa9fd.md, tests/mutants_3_backscatter_float.rs.
- src/ equals base; new tests pass; gate GREEN. Final.
