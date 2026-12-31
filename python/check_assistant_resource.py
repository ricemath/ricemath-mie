"""Verify that the imported package carries the documented assistant catalog.

Run with the documentation JSON path. Add --installed to require an installed PyO3 package.
"""

import json
import sys
from importlib.resources import files
from pathlib import Path

import pyrmathmie


def main() -> None:
    """Read the resource through importlib, including when run outside the checkout."""
    resource = files("pyrmathmie").joinpath("assistant.json")
    expected = Path(sys.argv[1]).read_bytes()
    assert resource.read_bytes() == expected, "assistant.json differs from the documentation"
    data = json.loads(expected)
    assert data["library"] == "pyrmathmie"
    assert data["functions"]
    if "--installed" in sys.argv[2:]:
        assert getattr(pyrmathmie, "BACKEND", None) == "pyo3", "the installed wheel must use PyO3"
        source = Path(__file__).resolve().parent / "pyrmathmie"
        assert Path(pyrmathmie.__file__).resolve().parent != source, "imported the checkout"
    print(f"assistant resource: good, {len(data['functions'])} functions")


if __name__ == "__main__":
    main()
