# Worker notes: gprbuild missing must fail the Ada gate

- Plan: find where gate.sh turns a missing gprbuild into SKIPPED for the Ada build/tests; make it fail and name gprbuild.
- Found: gate.sh build and AUnit steps already fail with "install gprbuild for the Ada package"; gate-prerequisites.mjs already updated; new test "Ada gate build and test steps fail when gprbuild is missing" present.
- Reverted CHANGELOG.md to base (review finding: outside allowed paths). The changelog line is not added; asked owner via NEEDS_OWNER.json.
- docs/ada.md has no sentence saying the tests can be skipped; nothing to correct.
- Ada test count: AUnit runner prints it; no change made.
- Ran: node --test .github/workflows/gate-prerequisites.mjs -> 61 pass, 0 fail (includes the new gprbuild test).
- Not run: full gate (per session budget). Gate steps for Ada not executed here (no gprbuild check on this machine).
