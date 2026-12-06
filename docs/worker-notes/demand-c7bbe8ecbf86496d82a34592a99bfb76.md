I will clear the listed Python lint findings while preserving the existing calculations and interfaces.
I will inspect the repository plan, provenance rules, and lint configuration before editing.
I will update only the affected lint baseline entries and the generator hash if required.
I will run focused lint and fixture checks, then the declared project gate.
Confirmed all 66 findings with the strict Ruff configuration; Rust baseline has no entries for these Python files. Starting behavior-preserving refactors and annotation fixes.
Split spec validation into focused helpers and retained diagnostic ordering. Added generator annotations/docs without changing arithmetic; the generator is absent from MANIFEST, so no hash change is needed. Checking process execution and parser edge cases next.
