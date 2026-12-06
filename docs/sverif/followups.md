KEY_TAIL: SVERIF-FIX-1-FINITE-COEFFICIENTS
TITLE: Reject nonfinite external coefficient results for valid tiny indices
SIZE: m
DEPENDS_ON: none
TEXT: F1. Turn on tests/sverif.rs::subnormal_coefficients_are_finite_or_error. Allowed files: src/coefficients.rs, tests/coefficients.rs, tests/sverif.rs, spec/coefficients.yaml. Preserve the no-allocation and no_std contracts and existing tolerances. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given x=1 and the smallest positive f64 index, when coefficients runs, then it returns finite coefficients or documented NoValue; tests/sverif.rs::subnormal_coefficients_are_finite_or_error passes without ignore.
2. Given f32 subnormal indices and small x, when tests/coefficients.rs exercises both output arrays, then no successful output contains a nonfinite coefficient and existing normal-input replay still passes.
KEY_TAIL: SVERIF-FIX-2-DOC-CONTRACTS
TITLE: State precision rules and reconcile release scope documentation
SIZE: m
DEPENDS_ON: none
TEXT: F2. No ignored tests to turn on. Allowed files: src/*.rs rustdoc only, README.md, PLAN.md, tests/sverif.rs. Add runnable examples and explicit arithmetic precision rules, preserving numerical behavior. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 44 numerical functions, when their rustdoc is checked by tests/sverif.rs and doctests run, then each states its f32 computation rule and has a runnable example.
2. Given implemented extension specs, when README.md and PLAN.md are read, then internal coefficients, inverse CDF and quadrature are described as implemented with their limits.
KEY_TAIL: SVERIF-FIX-3-VERIFY-REMAINDER
TITLE: Complete independent edge and binding verification
SIZE: m
DEPENDS_ON: none
TEXT: F3. No ignored tests to turn on. Allowed files: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/, docs/sverif/report.md, binding test folders. Limits: tests only. Reconcile ambiguous D3/D4 criteria through owner planning before changing their definitions. Stage incomplete experiments into dependent continuations if writing exceeds 40 minutes; never silently narrow a criterion. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the report's SKIPPED numerical cases, when tests/sverif.rs runs, then independent fresh tests establish the required counts, metal cases, endpoint/error matrices and calibrated per-point extension bounds within five seconds per test.
2. Given each binding present on the base, when its replay tests run, then ten fresh cross-language cases and all supported error kinds are checked, with open binding extensions explicitly excluded.
3. Given available upstream and coverage tools, when independent comparisons and five-formula mutation checks run, then the report records results or precise source/tool unavailability, with every checklist id retained.
