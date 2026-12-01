Implement the backscattering efficiency row within its three assigned code/spec/test paths.
Read the plan, provenance, module contract and replay helpers before writing tests.
Prove the new tests fail against the stub, then implement the documented operation order.
Run focused tests and the project gate; preserve fixtures and shared helpers.
Read the plan, provenance, stub, spec and shared replay contract; wrote all requested tests first. Focused cargo test fails with unresolved q_back (plus inference errors caused by the missing function); next implement the documented sum.
Implemented the exact signed coefficient sum and finite-result check, documented the API, and set the spec status. All six focused tests pass (126 rows and 12 error rows for each type); full gate is running.
Finished: tools/gate.sh exited 0 with GATE GREEN, including clippy, full default/no_std host tests, doctests and docs. Microcontroller build was skipped because its target is not installed. Protected-path diff and whitespace checks are clean; no fixture changes or fixture failures.
