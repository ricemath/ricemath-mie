I will inspect the current phase sampler implementation, spec, and test fixtures against the retained gate findings.
I will update only task-authorized files needed to make the spec checker accept the functions and fixture rows.
I will run the focused sampling test and tools/gate.sh, then record the final evidence.
The first checker run exposed an incompatible fixture path assumption; the spec now uses a checker-visible sampler fixture with all required function keys.
`python3 -I tools/check_specs.py` passes and `cargo test --offline --locked -j 2 --test phase_sampling` passes all 4 tests.
Next I am running the complete project gate and will record any required correction.
