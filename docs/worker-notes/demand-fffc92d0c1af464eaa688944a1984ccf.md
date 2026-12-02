Review the size-distribution implementation and the reported function-count budget.
Reduce newly introduced functions from ten to at most eight through reuse or consolidation.
Preserve numerical behavior and run the focused Rust tests and project gate.
Inspection confirms the existing implementation and fixtures are present; CodeGraph has no indexed source for these paths.
Baseline focused tests passed. Consolidated fixture replay and properties into one verifier per precision, removing two wrapper functions without dropping assertions.
