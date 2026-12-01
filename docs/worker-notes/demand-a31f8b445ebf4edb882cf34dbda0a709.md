# MIE-LINT-STANDARD-V1

Gate fails: fixture MANIFEST sha256 of tools/oracle/gen_fixtures.py differs, and the crate does not compile (`no rules expected ty metavariable`).

Plan: locate the hand edit in gen_fixtures.py and restore generator bytes so the MANIFEST matches, then fix the macro `ty` fragment so clippy and tests compile. Keep fixture values and Cargo.lock bit-identical. Then re-run tools/gate.sh.

Next: read the compile error site and the generator diff against the MANIFEST.
Tried: MANIFEST sha256 of gen_fixtures.py already matches (noqa removal is hashed). check_lints.py was never written. float macro forwards `$t:ty` into literal f32/f64 rules, which is the `ty` metavariable error.
Next: change `$t` to `tt`, run clippy, write check_lints.py, and fill baseline.txt from the expect counts.
Clippy: lib compiles. Integration tests fail on dead_code, unreachable_pub, casts and doc markdown in tests/common and tests/replay_guard.rs. Next: pub(crate) for test helpers, expect the casts, then rebuild the baseline.
- 2026-12-01T06:40:39Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-a31f8b445ebf4edb882cf34dbda0a709.md, spec/physical.yaml, src/physical.rs, tests/physical.rs.
- 2026-12-01T06:41:40Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-a31f8b445ebf4edb882cf34dbda0a709.md, spec/physical.yaml, src/physical.rs, tests/physical.rs.
- 2026-12-01T06:42:40Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-a31f8b445ebf4edb882cf34dbda0a709.md, spec/physical.yaml, src/physical.rs, tests/physical.rs.
- 2026-12-01T06:43:40Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-a31f8b445ebf4edb882cf34dbda0a709.md, spec/physical.yaml, src/physical.rs, tests/physical.rs.
- 2026-12-01T06:44:40Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-a31f8b445ebf4edb882cf34dbda0a709.md, spec/physical.yaml, src/physical.rs, tests/physical.rs.
- 2026-12-01T06:50:10Z launcher: no commit for 60 s; 661 s elapsed. Files changed so far: docs/worker-notes/demand-a31f8b445ebf4edb882cf34dbda0a709.md, spec/physical.yaml, src/float.rs, src/physical.rs, tests/physical.rs, tools/lint/check_lints.py.
- 2026-12-01T06:51:10Z launcher: no commit for 60 s; 721 s elapsed. Files changed so far: docs/worker-notes/demand-a31f8b445ebf4edb882cf34dbda0a709.md, spec/physical.yaml, src/float.rs, src/physical.rs, tests/physical.rs, tools/lint/check_lints.py.
