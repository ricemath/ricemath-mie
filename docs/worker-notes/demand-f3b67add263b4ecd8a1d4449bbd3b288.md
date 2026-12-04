I will inspect the plan and MATLAB call/replay interfaces, then write failing error tests first.
I will implement status formatting and fixture replay within the three task paths.
I will run focused Octave checks and the declared gate, recording replay counts and timing.
The launcher owns commits; this note records progress and verification.
Inspected generated wrappers and MEX gateway: wrappers reject extra outputs before the helper runs; the gateway throws after discarding the C code and numeric detail. Both required fixes are in explicitly forbidden paths.
Wrote test_errors.m first and ran focused Octave tests: 0/2 passed, with q_ext and terms both reporting too many outputs. Next: request owner scope decision rather than change protected paths or the planned packet.
Confirmed the native fixture writer emits only the original two tables and omits newer bound functions; complete replay also needs protected prerequisite work. Created NEEDS_OWNER.json with two options, recommending a prerequisite while preserving this task's plan.
Stopped for the explicit protected-path blocker. Focused Octave regression: 0/2 passed as expected; all three MISS_HIT checks passed. Full gate not run because the required interface is blocked; no helper, generated, gateway, fixture, or git metadata changes made.
