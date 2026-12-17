Task MIE-PLATFORM-1: call the shared platform workflows.
Plan: .gitattributes, skip-with-reason in python/git tests, i8 check, then the workflow calls.
Risk: the shared workflow files are not in the repo, so their inputs are unknown. Gate tools check wheels.yml.
- min 1: read AGENTS.md, both workflows, the wheel check tool. Next: the tests of steps 4 and 5.
