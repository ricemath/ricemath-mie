"""Run Python fences on a page and compare each result with its shown text."""

from __future__ import annotations

import contextlib
import io
import os
import pathlib
import runpy
import sys
import tempfile


def _examples(page: str) -> list[tuple[str, str]]:
    blocks: list[tuple[str, str]] = []
    for tail in page.split("\n```python\n")[1:]:
        code, rest = tail.split("\n```\n", 1)
        shown_block = rest.removeprefix("\n```text\n")
        shown, _ = shown_block.split("\n```", 1)
        blocks.append((code, shown))
    return blocks


def _main() -> int:
    if len(sys.argv) != 2:
        print("usage: document_examples.py PAGE", file=sys.stderr)
        return 2
    page_path = pathlib.Path(sys.argv[1])
    blocks = _examples(page_path.read_text(encoding="utf-8"))
    if len(blocks) < 3:
        print(f"{page_path}: expected at least three Python examples", file=sys.stderr)
        return 1
    for number, (code, shown) in enumerate(blocks, 1):
        output = io.StringIO()
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", suffix=".py") as source:
            source.write(code)
            source.flush()
            python_path = os.environ.get("PYTHONPATH", "")
            if python_path:
                sys.path.extend(python_path.split(os.pathsep))
            with contextlib.redirect_stdout(output):
                runpy.run_path(source.name, run_name="__main__")
        result = output.getvalue().rstrip("\n")
        if result != shown:
            print(
                f"{page_path}: Python example {number} printed {result!r}, expected {shown!r}",
                file=sys.stderr,
            )
            return 1
    print(f"{page_path}: {len(blocks)} Python examples match")
    return 0


if __name__ == "__main__":
    raise SystemExit(_main())
