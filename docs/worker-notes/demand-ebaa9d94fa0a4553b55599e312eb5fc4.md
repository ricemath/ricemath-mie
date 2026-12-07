# Worker notes: MIE-PYTHON-PYO3-PYRMMIE-1

Plan: new Cargo package python/pyo3 (cdylib, pyo3 0.30.1 pinned from the local registry cache,
abi3-py311 + extension-module), module pyrmmie._native_pyo3 with MieError / InvalidInputError /
NoValueError that mirror python/pyrmmie/_errors.py, one Rust error -> class mapping, root
[workspace] exclude, gate step that builds it and runs python/tests/test_pyo3_errors.py.
- started: read gate.sh, Cargo.toml, _errors.py; pyo3 0.30.1 is in the cargo cache.
- wrote python/pyo3 (Cargo.toml, src/lib.rs), root exclude, gate step, python/tests/test_pyo3_errors.py.
- direct cargo call needs approval here, so Cargo.lock comes from the first gate run (step builds
  without --locked); after it exists, add --locked. Running the gate now.
- 2026-12-07T20:14:45Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ebaa9d94fa0a4553b55599e312eb5fc4.md.
