# Assistant examples and search use the same C library as the Python step.
step "Python: assistant descriptions, examples, search and checker self-test"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" \
  python3 tools/check_assistant.py pyrmathmie --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so" \
  python3 tools/check_assistant.py pyrmathmie
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py
node --test tests/assistant.mjs
step "Python: installed wheel contains the assistant catalog"
(
  cd target/wheel-run
  unset RICEMATH_MIE_LIB PYTHONPATH
  PYTHONDONTWRITEBYTECODE=1 ../wheel-venv/bin/python -P \
    "$OLDPWD/python/check_assistant_resource.py" "$OLDPWD/docs/assistant/functions.json" --installed
)
