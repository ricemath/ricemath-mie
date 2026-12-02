The implementation is already present; this attempt addresses the generator post-check findings.
I will reduce new function count by reusing existing oracle helpers and correct the Python typing issues.
I will preserve generated values and verify the focused Rust test, Python checks, and project gate.
Inspected generator and existing helpers; CodeGraph index contains no relevant code. Preparing import/type fixes and consolidating small helpers to meet the function budget.
Focused Rust tests passed before edits. Consolidated four helpers, reused the existing tolerance helper, and replaced unresolved imports and global precision mutation.
