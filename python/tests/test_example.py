"""Keep the Python example, its document and the C example in agreement."""

import os
import subprocess
import sys
from pathlib import Path

import pyrmathmie as mie

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the first text block after the marker, as the C gate does."""
    marked = block = False
    lines = []
    for line in document.splitlines():
        if line == f"<!-- expected output of {example} -->":
            marked = True
            continue
        if marked and line == "```text":
            block, marked = True, False
            continue
        if block and line == "```":
            break
        if block:
            lines.append(line)
    assert lines, "missing or empty expected output block"
    return "\n".join(lines) + "\n"


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then match both documented output blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    actual = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        env=os.environ.copy(),
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    assert actual.stdout == expected
    assert not actual.stderr
    assert expected == expected_output(
        (ROOT / "docs/c-api.md").read_text(encoding="utf-8"), "capi/examples/example.c"
    )


def test_document_sections_and_public_api() -> None:
    """Given the document, when inspected, then cover all sections and exports."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    sections = [
        "Status",
        "Install",
        "Backends: pyo3 and ctypes",
        "Call overhead: ctypes and pyo3",
        "Library search order",
        "Setup from a checkout",
        "API",
        "Measured inputs",
        "Threads",
        "Equal bits",
        "Example",
    ]
    assert [line for line in document.splitlines() if line.startswith("## ")] == [
        "## " + section for section in sections
    ]
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = "\n".join(line for line in api.splitlines() if line.startswith("|"))
    for name in vars(mie)["__all__"]:
        assert f"`{name}`" in table, f"missing API table entry: {name}"
