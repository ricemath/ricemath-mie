Implement the shared language lint runner and move independent lint checks out of gate steps.
Add isolated temporary-repository tests for selection, findings, and missing tools.
Run focused tests, packaged-crate checks, and the complete language lint command; leave the full gate to factory.
Repository has no lint runner; CodeGraph has zero indexed files, so inspect gate commands directly. No changes to the task plan.
