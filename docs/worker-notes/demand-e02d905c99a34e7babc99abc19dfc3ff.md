I will describe the plain Python API using the repository documentation and citation register.
I will add the supplied assistant checker, search questions, package resource validation, and a gate part.
I will generate example results through the compiled library and run focused checks; the full gate belongs to merge testing.
Read the API and package metadata: 23 base functions, two backends, and complex values require small repository-specific checker adaptations.
Added Rust acceptance tests first and started their baseline run; implemented the supplied checker with backend discovery and complex JSON support.
Generated all 23 examples from documented arguments; 28 natural questions pass unchanged. Added wheel inclusion, resource check and gate part. Initial mw-test selection failed on --collect-only; retrying --full for the Rust target.
Ruff passes after formatting. Moved compiled-library acceptance checks to the permitted Node runner so fresh Cargo package tests need no Python or prebuilt C library; the new gate part runs them after the build. Building a wheel for installed-resource validation.
Focused Node acceptance tests pass (3/3). Every generated result matches the Python function page, including coefficient count and first coefficients. Maturin built the wheel and explicitly included assistant.json; checking its installed PyO3 package next.
Installed wheel resource is byte-identical to the docs; installed PyO3 backend passes the checker and self-test without the C-library path. Spreadsheet aliases were verified against docs/excel-xll.md. Ruff, user-text, function-doc and lint-baseline checks pass.
Finished: catalog, search questions, generated package copy, wheel inclusion, resource test, Node acceptance tests, gate part and changelog are written. Focused tests pass; full gate is reserved for merge testing by the run instructions.
