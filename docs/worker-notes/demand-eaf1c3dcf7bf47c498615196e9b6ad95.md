I read PLAN.md and a context-listed Rust test; the requested repair concerns packaging checks, not Mie numerics.
I will inspect current NOTICE generation, wheel build/install assertions, and the retained source diff.
I will correct the focused packaging failure and run only relevant checks because the full gate is disallowed here.
The notice generator check and wheel workflow checker pass; the gate failure comes from the wheel zip path assertion.
Next I will reproduce the focused maturin wheel build and inspect its license entry names before changing the check.
The reproduction is compiling from a clean dedicated output directory; the gate builds from python/ without staging the root notice files first.
I found workflow staging only in the sdist job, so I will confirm build contexts and add the missing staging before wheel builds.
The staged wheel now contains LICENSE-MIT, LICENSE-APACHE, and NOTICE byte-for-byte equal to the root; notice and workflow checks pass.
I am doing the final scoped diff review and recording that the full gate remains for the factory, per session instruction.
