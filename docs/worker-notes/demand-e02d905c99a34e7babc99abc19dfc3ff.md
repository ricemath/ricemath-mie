Fix the two reported pyright failures in the assistant checker and package resource check.
Read repository scope and preserve the existing assistant data and validation behavior.
Run focused checks through the available test runner; leave the full gate to merge tests as instructed.
Replaced the two dynamic attribute accesses with getattr lookups, preserving the backend assertion and record conversion; ruff check and formatting both pass. Focused type and assistant acceptance checks are running.
Final: pyright reports zero errors and warnings; ruff check and format pass; mw-test tests/assistant.mjs passes all three tests in under one second. Installed-wheel resource verification also passes. Full gate remains reserved for merge tests by the run instructions.
