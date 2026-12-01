# Worker notes: fix of MIE-LINT-STANDARD-V1

Will: run the gate on the merged head, fix each failing step (fixtures MANIFEST, clippy macro errors, ruff).
Why: the lint branch fails the gate after the merge of dev-001.

- m1: read gate.sh, MANIFEST, AGENTS.md; next: reproduce failures.
