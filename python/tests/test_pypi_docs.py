"""Keep the documents that the PyPI sidebar links to correct."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "docs"
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-mie/blob/main/"
BLOCK = re.compile(r"^```python\n(.*?)^```$", re.MULTILINE | re.DOTALL)
BLOCKS = [
    pytest.param(code, id=f"{name}-{index}")
    for name in ("python-install.md", "python-notes.md")
    for index, code in enumerate(BLOCK.findall((DOCS / name).read_text(encoding="utf-8")))
    if code.splitlines()[0] != "# not run"
]


@pytest.mark.parametrize("name", NAMES)
def test_title_links_and_no_work_text(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no work text."""
    text = (DOCS / name).read_text(encoding="utf-8")
    assert text.startswith("# ")
    for link in re.findall(r"\]\(\s*([^)\s]+)", text):
        if not link.startswith(("https://", "#")):
            assert (DOCS / link.split("#")[0]).is_file(), link
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in text.lower(), f"forbidden text: {word}"


def test_urls_and_readme_links() -> None:
    """Given pyproject.toml and the readme, when read, then both link the documents."""
    text = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    urls = tomllib.loads(text)["project"]["urls"]
    readme = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
    for key, name in zip(("Install", "Wheels", "Python notes"), NAMES, strict=True):
        assert urls[key] == f"{BASE}docs/{name}"
        assert f"]({urls[key]})" in readme
    assert urls["Changelog"] == f"{BASE}CHANGELOG.md"
    assert (ROOT / "CHANGELOG.md").is_file()


def test_required_content() -> None:
    """Given the documents, when read, then they hold the commands and platform tags."""
    install = (DOCS / "python-install.md").read_text(encoding="utf-8")
    for part in ("pip install pyrmathmie", "3.11", "Scripts", "bin/activate", "RICEMATH_MIE_LIB"):
        assert part in install, part
    gate = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    command = re.search(r"\(cd python && maturin build [^)]*\)", gate)
    assert command
    assert command[0] in install
    wheels = (DOCS / "python-wheels.md").read_text(encoding="utf-8")
    workflow = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    rows = [line for line in wheels.splitlines() if "`cp311-abi3` |" in line]
    platforms = re.findall(r"^ +- name: (?:linux|macos|windows)-", workflow, re.MULTILINE)
    assert len(rows) == len(platforms)


@pytest.mark.parametrize("code", BLOCKS)
def test_python_block_runs(code: str, tmp_path: Path) -> None:
    """Given a python block of a document, when run, then it raises no error."""
    script = tmp_path / "block.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script))
