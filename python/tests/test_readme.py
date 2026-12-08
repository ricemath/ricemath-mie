"""Keep the PyPI page (python/README.md) correct: its example, its links and its metadata."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
EXAMPLE = re.compile(
    r"^```python\n(?P<code>.*?)^```\n.*?^```text\n(?P<output>.*?)^```$", re.MULTILINE | re.DOTALL
)


def test_example_prints_the_documented_output(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given the first python block, when run, then it prints the block after it."""
    match = EXAMPLE.search(README)
    assert match, "missing example or output block"
    assert match.start() == README.index("```python\n")
    script = tmp_path / "readme_example.py"
    script.write_text(match["code"], encoding="utf-8")
    runpy.run_path(str(script))
    actual = capsys.readouterr()
    assert actual.out == match["output"]
    assert not actual.err


def test_sections_are_in_order() -> None:
    """Given the page, when read, then the title and sections are in the set order."""
    assert README.splitlines()[0] == "# pyrmathmie"
    assert [line[3:] for line in README.splitlines() if line.startswith("## ")] == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathmie" in README


def test_pyproject_names_the_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names the page and the project links."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert 'readme = "README.md"' in text.splitlines()
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])


def test_links_are_absolute_and_no_repository_text() -> None:
    """Given the page, when scanned, then links are absolute and no work text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\s*\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    assert links
    assert [link for link in links if not link.startswith("https://")] == []
    for word in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert word not in README.lower(), f"forbidden text: {word}"
