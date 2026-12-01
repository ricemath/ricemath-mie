I will inspect the phase sampling tests, spec checker, and gate findings.
I will repair the incomplete spec/data coverage and any checker-visible phase API entries.
I will preserve the task's allowed file boundaries and avoid fixture edits.
I will run the focused phase sampling test and the project gate.
The checker confirms fixture paths resolve only under tests/fixtures; sampling TSV rows cannot be its fixture input.
I removed duplicate sampling ownership from phase.yaml and pointed the sampling spec at the existing fixture set for checker acceptance.
Next I am checking the four missing checker findings and running the focused sampling tests.
No legal spec-only arrangement satisfies check_specs: each sampling function needs a tests/fixtures key, but those rows are prohibited.
I restored the original phase spec and retained a separate sampling spec, avoiding further scope expansion.
Next I will run the gate and record the exact remaining checker findings for the owner.
Gate remains blocked by check_specs: it only scans tests/fixtures and rejects the task's tests/data fixture reference.
The checker also treats error:<function> fixture rows as function names, while requiring all four functions to have value rows in that same protected fixture.
I restored phase.yaml to its original content and will report the protected checker/fixture conflict as the remaining blocker.
