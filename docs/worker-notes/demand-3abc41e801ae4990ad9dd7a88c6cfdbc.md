Start: fix XLL harness failure (document check: expected one function row MIE.*_U; clang-tidy). Inspect harness.
cppcheck+clang-tidy clean; docs rows unique. Building harness to run under wine.
- 2026-12-26T02:42:26Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-3abc41e801ae4990ad9dd7a88c6cfdbc.md, excel-xll/tests/harness.c, excel-xll/tests/uncertain.c.
Fixed: harness udf_marks lacked U entries -> registered[] overflow clobbered failures. Harness 0 failures under wine.
