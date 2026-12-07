# demand-02be17ea notes
- Plan: switch python/pyproject.toml to maturin (pyo3), add pyo3 backend param to test_replay, add test_wheel_pyo3.py, wheels.yml to maturin-action, gate wheel step, docs.
- switched pyproject to maturin, removed setup.py; next: build wheel
- 2026-12-07T22:24:11Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-02be17eaea254ec7a3a0c46cd31f49e8.md, python/pyproject.toml, python/setup.py.
- test_replay: package/pyo3/ctypes params; next test_wheel_pyo3, gate, workflow, docs
- wrote test_wheel_pyo3.py and wheels.yml (maturin-action); next gate step + docs
- docs edited (overhead numbers pending measurement); waiting for prep build
- ruff clean; waiting on prep build for tests
- 2026-12-07T22:26:44Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-02be17eaea254ec7a3a0c46cd31f49e8.md, python/pyproject.toml, python/setup.py, python/tests/run_wheel_replay.py, python/tests/test_replay.py, python/tests/test_wheel_pyo3.py, tools/gate.sh.
- python tests pass locally; next full gate run
