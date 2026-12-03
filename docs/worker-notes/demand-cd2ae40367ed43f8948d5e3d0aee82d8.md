Plan: clear ruff findings in tools/oracle/gen_fixtures.py with behaviour unchanged (split long functions, add types/docstrings).
Then drop its entry from tools/lint/ruff-baseline.toml and update the sha256 line of the generator in tests/fixtures/MANIFEST (owner answer 2026-12-02).
Generator cannot run here (mpmath, numpy, scipy are missing), so byte-identical output is not checked by a run; strings and operation order are kept by hand.
