# Notes: MIE-FN-DOCS-2-PHYSICAL-RAYLEIGH
- Plan: add rustdoc # Usage / # Errors / # Examples / # See also to 3 fns in src/physical.rs and 3 in src/rayleigh.rs.
- Why: owner goal of user-facing docs; docs only, no code change. Facts come from spec/*.yaml, code, PLAN.md.
- Next: read specs, lib.rs, error.rs, gate.
- Applied docs to the 6 functions. Next: run tools/gate.sh (doctests, cargo doc).
- Last: tools/gate.sh GATE GREEN (6 new doctests pass, cargo doc -D warnings clean). Docs only. Done.
