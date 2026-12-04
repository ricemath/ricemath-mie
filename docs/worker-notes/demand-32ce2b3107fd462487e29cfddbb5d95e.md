Implement MATLAB slice and buffer wrappers within the named task paths.
Read the plan, C API contract, generator, and gateway before changing behavior.
Write shape and error tests first, regenerate wrappers, and run focused tests and the project gate.
Keep fixture sources unchanged; the launcher owns commits.
The prior attempt already supplies wrappers and test_shapes; generator --check and --list-skipped pass. Validate inherited implementation and add a failing regression for any remaining defect.
