# Worker notes: MIE-MUTANTS-3-BACKSCATTER-FLOAT-COEFFICIENTS-AMPLITUDE
Plan: read AGENTS.md, then the mutated functions (back_amplitude, q_back, lidar_ratio, fill_work, fill, narrow_f64, recurrence_index).
Write tests in tests/mutants_3_backscatter_float.rs (public API) or #[cfg(test)] modules for private fns.
Verify each kill by hand-mutating where cargo-mutants is absent; document equivalents in docs/mutants/3-backscatter-float.md.
Finish with tools/gate.sh.
- tests written for narrow_f64 (NaN payload, exponent -150); others judged equivalent; cargo mutants needs approval here, so checking by hand.
- hand-verified: 3 killed, float:119, coeff:295/319, backscatter:89 survive full suite (equivalent). Doc written. Running gate.
