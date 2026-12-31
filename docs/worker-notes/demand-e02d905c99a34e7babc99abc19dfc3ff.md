Fix the two reported pyright failures in the assistant checker and package resource check.
Read repository scope and preserve the existing assistant data and validation behavior.
Run focused checks through the available test runner; leave the full gate to merge tests as instructed.
Replaced the two dynamic attribute accesses with getattr lookups, preserving the backend assertion and record conversion; ruff check and formatting both pass. Focused type and assistant acceptance checks are running.
