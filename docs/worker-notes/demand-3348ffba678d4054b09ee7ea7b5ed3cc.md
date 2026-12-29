Plan: read the repository rules and plan, then inspect the Ada gate and prerequisite test.
I will change only the gprbuild handling, its focused test, and any required Ada page/changelog wording.
I will preserve the other Ada tool checks and run focused checks only because the full gate exceeds the session budget.
Focused run: node --test .github/workflows/gate-prerequisites.mjs passed 61/61; bash -n tools/gate.sh and git diff --check passed.
The two Ada gprbuild absence branches fail explicitly; I am finishing after reviewing the diff. Full gate was not run per the session budget instruction.
