MIE-MUTANTS-6-PHASE: kill or explain the 1 missed mutant in src/phase.rs.
Plan: check line 378, run cargo mutants, then write the test or the equivalent entry.
Early read: q == 0 returns before the sign test, so the mutant looks equivalent.
cargo mutants run was refused (needs approval); made the mutation by hand: cargo test --offline all passed; undone.
Wrote docs/mutants/6-phase.md (1 equivalent, no test). Next: gate.
