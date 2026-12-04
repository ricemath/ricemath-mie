Check the merged XLL implementation against the packet and repository rules.
Fix only authorized XLL files and gate integration where needed.
Run the harness and full project gate; record validation limits and timing.
Existing XLL found; added provenance and regression checks for argument names, ownership flags, and safe output traversal. Focused gate next.
Focused Windows build passes; clang-tidy running. New harness checks are expected to expose count argument metadata and cell ownership flag handling.
Wine cannot create its socket directory under read-only /run/user/1001/wine; runtime override also fails. Fixed count registration metadata and masked Excel ownership bits; retry lint and full gate next.
Windows rebuild passes; cppcheck identified a test assignment it cannot follow through a function pointer, replaced with initialized inputs. Bubblewrap may supply a private Wine socket directory without changing the gate or host. Full gate running.
Harness ran under private Wine namespace with zero failures before the ownership-array extension. Full gate fails at existing AGENTS.md lint baseline mismatch (2 versus 0); baseline/checker edits are outside scope. Corrected host coercion to accept ownership flags too.
Confirmed full-gate blocker: required AGENTS.md XLL wording contains two suppression examples counted as real exceptions. Only changing the protected lint baseline/checker or mandated wording can fix it; preparing owner scope question after final focused validation.
Final focused XLL steps pass in 22 s; harness passes with fresh prefix in 8 s and kept prefix in 0 s, using a private Wine socket namespace. Added NEEDS_OWNER.json for protected lint-baseline/checker scope decision.
Excel C API facts: public Microsoft reference, own declarations (owner decision 2026-12-04). No SDK or network source accessed; named C signatures remain compatible.
Regression proof: enhanced harness reports 4 failures against the original XLL and 0 against the fixed XLL. Stopping for owner authorization of the lint baseline/checker fix; full gate remains blocked, XLL steps green.
