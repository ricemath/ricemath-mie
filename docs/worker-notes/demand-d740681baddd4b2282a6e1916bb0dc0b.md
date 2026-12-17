Attempt 2: fix the post-check finding new-root-file (.gitattributes).
The launcher does not save a new root file, so I remove it with git rm. A file in a folder cannot cover root documents.
The Windows LF criterion then stays open. It goes to the owner. The workflow calls also stay open (shared files not in the repository).
- min 1: removed .gitattributes; next: read the gate workflow checks, run the focused tests.
- end: 8 focused tests pass, gate GREEN. NEEDS_OWNER.json (root .gitattributes) and NEEDS_INPUT.json (shared workflow file) written. Note: tools/check_wheels_workflow.py expects the current build jobs in wheels.yml.
- 2026-12-17T16:11:39Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-d740681baddd4b2282a6e1916bb0dc0b.md, tests/lint_fn_docs.rs, tests/oracle_density.rs, tests/version_tree.rs.
- 2026-12-17T16:12:40Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-d740681baddd4b2282a6e1916bb0dc0b.md, tests/lint_fn_docs.rs, tests/oracle_density.rs, tests/version_tree.rs.
- 2026-12-17T16:13:41Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-d740681baddd4b2282a6e1916bb0dc0b.md, tests/lint_fn_docs.rs, tests/oracle_density.rs, tests/version_tree.rs.
- 2026-12-17T16:14:42Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: docs/worker-notes/demand-d740681baddd4b2282a6e1916bb0dc0b.md, tests/lint_fn_docs.rs, tests/oracle_density.rs, tests/version_tree.rs.
- 2026-12-17T16:15:43Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: docs/worker-notes/demand-d740681baddd4b2282a6e1916bb0dc0b.md, tests/lint_fn_docs.rs, tests/oracle_density.rs, tests/version_tree.rs.
- 2026-12-17T16:16:44Z launcher: no commit for 61 s; 426 s elapsed. Files changed so far: docs/worker-notes/demand-d740681baddd4b2282a6e1916bb0dc0b.md, tests/lint_fn_docs.rs, tests/oracle_density.rs, tests/version_tree.rs.
- 2026-12-17T16:17:45Z launcher: no commit for 60 s; 487 s elapsed. Files changed so far: docs/worker-notes/demand-d740681baddd4b2282a6e1916bb0dc0b.md, tests/lint_fn_docs.rs, tests/oracle_density.rs, tests/version_tree.rs.
- 2026-12-17T16:18:46Z launcher: no commit for 60 s; 548 s elapsed. Files changed so far: docs/worker-notes/demand-d740681baddd4b2282a6e1916bb0dc0b.md, tests/lint_fn_docs.rs, tests/oracle_density.rs, tests/version_tree.rs.
