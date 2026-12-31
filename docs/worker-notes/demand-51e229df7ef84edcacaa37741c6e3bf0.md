Plan: inspect PLAN.md, the number-form generator, and existing test/document wiring.
Then complete missing number-form lists and make the required gate step use --check --complete.
Add the focused Rust coverage and concise user guidance in existing generated-page conventions.
Run only focused tests and lint steps; the full gate exceeds this session's time budget.
Inspected the joined number-form docs: all lists are complete, the gate already uses --check --complete, and both user texts already cover the requested examples and integer error. Added the missing integration regression test; next I’m running the focused test and formatter/tool checks.
Fixed ratio-test generation to preserve the plain function's Result as the inner value when appropriate; regenerated all number-form outputs. The full Rust library tests (73), number_forms integration tests (2), workspace clippy in standard and SIMD modes, formatter, lint checker, and --check --complete pass. Final scope review complete; the full tools/gate.sh remains intentionally unrun per session instruction.
