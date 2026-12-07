# Worker notes: MIE-PYTHON-PYO3-PYRMMIE-3 (post-check fix)

Fix the pyright reportArgumentType finding at python/tests/test_replay.py:183:
`module.__file__` can be None, so bind it to a local, assert it is not None, then build the Path.
No behaviour change. Next: run pyright, ruff and the replay test, then commit.
- pyright 0 errors on test_replay.py; ruff (tools/lint/ruff.toml) check+format clean; test_replay.py 5 passed in 5.5 s. Next: commit, then run tools/gate.sh.
