Start: read AGENTS.md/PLAN.md, scope doc, check existing capi and uncertain Rust; then add header + propagate exports.
Wrote capi/src/uncertain.rs; build next, then header + C test
Added C tests to gate.sh; Rust capi tests pass; full gate not run (needs many tools)
