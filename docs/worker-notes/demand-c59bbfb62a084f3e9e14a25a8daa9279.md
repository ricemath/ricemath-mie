Implement the phase function and linear polarization using the prescribed amplitude and efficiency helpers.
Read the plan, provenance rules, stub, spec, and replay helpers before writing the tests.
Prove the tests fail against the stub, then implement and run focused checks and the project gate.
Keep changes limited to the row files and this required progress record; do not modify fixtures or shared helpers.
Read the plan, provenance, phase spec, and shared helpers; the required dependency helpers are implemented. Added four replay tests and route P checks; the focused run failed with unresolved imports for both missing phase functions, as required. Next implement the documented formulas.
Implemented both formulas with amplitude validation and finite-result checks, and changed only the phase spec status. The first implementation test run found ambiguous float literals in property tests; explicit f64 types fixed compilation. All nine focused tests now pass, including exact fixture counts for both float types; next run the full gate.
Complete: tools/gate.sh exited 0 with final line GATE GREEN. Formatting, clippy, fixture and spec checks, all default and no-default-features tests, doctests, documentation, and the thumbv7em-none-eabihf no_std build passed. Both phase replays retained the required counts and no fixture or shared-helper changes were needed.
