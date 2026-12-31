"""Run Python fences on a page and compare each result with its shown text."""

from __future__ import annotations

import pathlib
import subprocess
import sys


def examples(page: str) -> list[tuple[str, str]]:
    blocks: list[tuple[str, str]] = []
    for tail in page.split("\n```python\n")[1:]:
        code, rest = tail.split("\n```\n", 1)
        shown_block = rest.removeprefix("\n```text\n")
        shown, _ = shown_block.split("\n```", 1)
        blocks.append((code, shown))
    return blocks


def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("usage: document_examples.py PAGE")
    page_path = pathlib.Path(sys.argv[1])
    blocks = examples(page_path.read_text(encoding="utf-8"))
    if len(blocks) < 3:
        raise SystemExit(f"{page_path}: expected at least three Python examples")
    for number, (code, shown) in enumerate(blocks, 1):
        result = subprocess.run(
            [sys.executable, "-c", code],
            check=True,
            capture_output=True,
            text=True,
            cwd=page_path.resolve().parents[2],
        ).stdout.rstrip("\n")
        if result != shown:
            raise SystemExit(
                f"{page_path}: Python example {number} printed {result!r}, expected {shown!r}"
            )
    print(f"{page_path}: {len(blocks)} Python examples match")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
