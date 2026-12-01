I will extend the physical helper API with the four inverse and mass formulas from the packet.
I will add standalone TSV replay tests, a scoped oracle generator, and the matching spec.
I will follow the existing argument validation and numerical error conventions in physical.rs.
I will run the focused test and the project gate, then record their results here.
15:41
Attempted the specified oracle interpreter; its path is absent. System python3 lacks mpmath, so generated data cannot be made through the required oracle route.
The focused test compile is blocked by the absent generated TSV files. The gate also rejects the spec fixture path because check_specs resolves fixtures only under tests/fixtures, while this task requires tests/data and forbids checker/fixture edits.
Next: report these scope/environment blockers; no protected tools, fixtures, Cargo files, or crate root files were changed.
