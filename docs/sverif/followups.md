KEY_TAIL: SVERIF-FIX-R2-1-REMAINING-SKIPPED
TITLE: Settle the SKIPPED statements of the SVERIF report
SIZE: m
DEPENDS_ON: none
TEXT: F3 (SKIPPED statements of docs/sverif/report.md: D1.9, D2.12, D2.14, D3.13 to D3.16, D4.4, D4.10 to D4.12, D4.15, D4.16, D5.3, D5.5, D5.7, D5.9, D5.12, D6.6, D7.2, D7.6). No test is ignored now. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Run the oracle in an environment that has mpmath; ambiguous checklist criteria go to the owner before any change. Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the extension tuples, When tests/sverif.rs runs, Then endpoint and regime cases use per-point bounds, D2.14 and D7.2 are yes, and each test runs under five seconds.
2. Given the C, wasm, Go and Python bindings, When their replay tests run, Then ten fresh cross-language cases and every error kind are checked (D5.3, D5.5, D5.9, D5.12).
3. Given a machine with a writable Wine runtime folder, When tools/gate.sh runs, Then it exits 0 with GATE GREEN (D7.6).
Attempt 2026-12-06 (SVERIF-FIX-R2-1-REMAINING-SKIPPED): python3 here has no mpmath, so no new oracle digits were made and no SKIPPED status changed. Owner answer for D4.4 and the D3.15 correction are recorded as notes in docs/sverif/report.md. Open: per-point bounds (D2.14, D7.2), binding replay and error kinds (D5.3, D5.5, D5.9, D5.12), and a gate run with a writable Wine runtime (D7.6) need an environment with mpmath and a writable runtime folder.
