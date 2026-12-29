# Worker notes: gprbuild missing must fail the Ada gate

- Plan: find where gate.sh turns a missing gprbuild into SKIPPED for the Ada build/tests; make it fail and name gprbuild.
- Update gate-prerequisites.mjs for the gprbuild part only; add one test that runs with PATH lacking gprbuild.
- Revert the out-of-scope CHANGELOG.md change (review finding) to the base version.
- Run only the focused test and the gate steps touched; do not run the full gate.
