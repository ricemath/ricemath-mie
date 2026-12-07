# Worker notes: MIE-PYTHON-PYO3-PYRMMIE-3 (post-check fix)

Fix the pyright reportArgumentType finding at python/tests/test_replay.py:183:
`module.__file__` can be None, so bind it to a local, assert it is not None, then build the Path.
No behaviour change. Next: run pyright, ruff and the replay test, then commit.
- pyright 0 errors on test_replay.py; ruff (tools/lint/ruff.toml) check+format clean; test_replay.py 5 passed in 5.5 s. Next: commit, then run tools/gate.sh.
- 2026-12-07T22:44:58Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-02be17eaea254ec7a3a0c46cd31f49e8.md, python/pyproject.toml, python/setup.py, python/tests/run_wheel_replay.py, python/tests/test_example.py, python/tests/test_replay.py, python/tests/test_wheel_pyo3.py, tools/gate.sh.
- 2026-12-07T22:45:58Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-02be17eaea254ec7a3a0c46cd31f49e8.md, python/pyproject.toml, python/setup.py, python/tests/run_wheel_replay.py, python/tests/test_example.py, python/tests/test_replay.py, python/tests/test_wheel_pyo3.py, tools/gate.sh.
- 2026-12-07T22:46:59Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-02be17eaea254ec7a3a0c46cd31f49e8.md, python/pyproject.toml, python/setup.py, python/tests/run_wheel_replay.py, python/tests/test_example.py, python/tests/test_replay.py, python/tests/test_wheel_pyo3.py, tools/gate.sh.
- 2026-12-07T22:48:02Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-02be17eaea254ec7a3a0c46cd31f49e8.md, python/pyproject.toml, python/setup.py, python/tests/run_wheel_replay.py, python/tests/test_example.py, python/tests/test_replay.py, python/tests/test_wheel_pyo3.py, tools/gate.sh.
