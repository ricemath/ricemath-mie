# Worker notes: MIE-PYTHON-PYO3-PYRMMIE-1

Plan: new Cargo package python/pyo3 (cdylib, pyo3 0.30.1 pinned from the local registry cache,
abi3-py311 + extension-module), module pyrmmie._native_pyo3 with MieError / InvalidInputError /
NoValueError that mirror python/pyrmmie/_errors.py, one Rust error -> class mapping, root
[workspace] exclude, gate step that builds it and runs python/tests/test_pyo3_errors.py.
- started: read gate.sh, Cargo.toml, _errors.py; pyo3 0.30.1 is in the cargo cache.
