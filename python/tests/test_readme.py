"""Keep the PyPI page (python/README.md) correct: its examples, sections, links and metadata."""

import re
import runpy
import tomllib
from pathlib import Path

import pyrmathmie
import pytest

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
EXAMPLE = re.compile(
    r"^```python\n(?P<code>(?:(?!```)[^\n]*\n)*)```\n\nThe output is:\n\n"
    r"```text\n(?P<output>(?:(?!```)[^\n]*\n)*)```$",
    re.MULTILINE | re.DOTALL,
)
EXAMPLES = list(EXAMPLE.finditer(README))
SECTION = re.compile(
    r"^### `(?P<name>\w+)`\n(?P<body>.*?)(?=^#{1,3} |\Z)", re.MULTILINE | re.DOTALL
)
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")


def public_functions() -> list[str]:
    """Return the public function names of the package without the single-precision forms."""
    return sorted(
        name
        for name in pyrmathmie.__all__
        if name[0].islower() and not name.startswith("__") and not name.endswith("_f32")
    )


def test_every_example_prints_the_documented_output(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given each python block with an output block, when run, then it prints that output."""
    assert len(EXAMPLES) >= 2 + len(public_functions())
    for number, match in enumerate(EXAMPLES):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(match["code"], encoding="utf-8")
        runpy.run_path(str(script))
        actual = capsys.readouterr()
        assert actual.out == match["output"], match["code"]
        assert not actual.err


def test_sections_are_in_order() -> None:
    """Given the page, when read, then the title and sections are in the set order."""
    lines = README.splitlines()
    assert lines[0] == "# pyrmathmie"
    assert lines[2].startswith("**Languages:** ")
    assert [line[3:] for line in lines if line.startswith("## ")] == [
        "Install",
        "Quick start",
        "Functions",
        "Measured inputs",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathmie" in README
    assert "import pyrmathmie as mie" in README


def test_each_public_function_has_its_own_section() -> None:
    """Given the package, when compared with the page, then each function has a full section."""
    sections = {m["name"]: m["body"] for m in SECTION.finditer(README)}
    assert sorted(sections) == public_functions()
    for name, body in sections.items():
        for field in FIELDS:
            assert f"**{field}:**" in body, f"{name}: missing {field}"
        assert f"`{name}_f32`" in body, f"{name}: missing single-precision form"
        assert "InvalidInputError" in body
        assert f"- **Call:** `{name}(" in body
        assert body.count("```python") == 1


def test_index_links_reach_each_section() -> None:
    """Given the function index, when read, then each name links to its own section."""
    for name in public_functions():
        assert f"[`{name}`](#{name})" in README
    anchors = set(re.findall(r"^#+ `?(\w[\w ]*)`?$", README, re.MULTILINE))
    for target in re.findall(r"\]\(#([^)]+)\)", README):
        assert target in anchors, target


def test_footer_release_notes_and_help() -> None:
    """Given the page, when searched, then it has release notes, help and the footer."""
    assert "## Release notes" in README
    assert "Python 0.1.2 (2026-12-14)" in README
    assert "Python 0.1.1 (2026-12-11)" in README
    assert "https://github.com/ricemath/ricemath-mie/issues" in README
    assert "[justanyone.com](https://justanyone.com)" in README
    assert "Copyright (c) 2026 Kevin J. Rice" in README
    assert "LICENSE-MIT" in README
    assert README.rstrip().endswith("<!-- user-page -->")


def test_pyproject_names_the_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names the page, the links and the metadata."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert 'readme = "README.md"' in text.splitlines()
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not [c for c in project["classifiers"] if c.startswith("License ::")]
    urls = project["urls"]
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= set(urls)
    assert all(url.startswith("https://github.com/ricemath/ricemath-mie") for url in urls.values())


def test_links_are_absolute_and_no_repository_text() -> None:
    """Given the page, when scanned, then links are absolute and no work text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\s*\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    assert links
    assert [link for link in links if not link.startswith(("https://", "#"))] == []
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "fixture", "plan.md"):
        assert word not in README.lower(), f"forbidden text: {word}"
