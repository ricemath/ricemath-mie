# demand-43a5f1627eae4be9ba572c7e9b1f17ec notes
- Plan: link static lib in r/src/Makevars (not shared/-rpath).
- Plan: add r/tests/testthat test that runs README examples in order in new env.
- Plan: run only the R test and the gate steps touching changed files.
- Done: Makevars links static .a. Next: README LD_LIBRARY_PATH bullet, R test file.
- Wrote r/tests/testthat/test-readme-examples.R. Trying cargo build capi (bg, log /tmp/capi.log) to install R pkg.
- 2026-12-27T21:07:58Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: docs/worker-notes/demand-43a5f1627eae4be9ba572c7e9b1f17ec.md, r/README.md, r/src/Makevars, r/tests/testthat/test-readme-examples.R.
- CHANGELOG entry added. Waiting on capi build then R CMD INSTALL + testthat.
- 2026-12-27T21:09:59Z launcher: no commit for 60 s; 244 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-43a5f1627eae4be9ba572c7e9b1f17ec.md, r/README.md, r/src/Makevars, r/tests/testthat/test-readme-examples.R.
- R pkg installs; no rpath/NEEDED capi. rm of r/src/*.o/.so denied: report to owner, do not commit them.
