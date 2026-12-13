"""Keep the PyPI page (python/README.md) correct: its examples, its links and its metadata."""

import re
import runpy
import textwrap
import tomllib
from pathlib import Path

import pytest

import pyrmathmie

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"^( *)```(\w+)\n(.*?)^\1```$", re.MULTILINE | re.DOTALL)


def example_pairs() -> list[tuple[str, str]]:
    """Return each python block with the text block that follows it (one short line between)."""
    blocks = [(m.start(), m.end(), m[2], textwrap.dedent(m[3])) for m in FENCE.finditer(README)]
    pairs = []
    for (_, end, kind, code), (start, _, next_kind, output) in zip(blocks, blocks[1:]):
        gap = README[end:start].strip()
        if kind == "python" and next_kind == "text" and len(gap.splitlines()) <= 1:
            pairs.append((code, output))
    return pairs


def test_every_example_prints_the_documented_output(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """Given each python block, when run, then it prints the text block after it."""
    pairs = example_pairs()
    assert len(pairs) >= 24 + 3
    for number, (code, output) in enumerate(pairs):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        runpy.run_path(str(script))
        actual = capsys.readouterr()
        assert actual.out == output, code
        assert not actual.err


def test_each_function_has_a_full_section() -> None:
    """Given the public functions, when the page is read, then each has all parts."""
    names = [n for n in pyrmathmie.__all__ if callable(getattr(pyrmathmie, n)) and n[0].islower()]
    base = [n for n in names if not n.endswith("_f32")]
    assert len(base) == 24
    for name in base:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^#{{1,3}} )", README, re.MULTILINE | re.DOTALL)
        assert match, name
        for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{label}:**" in match[1], (name, label)
        assert f"{name}_f32" in match[1]


def test_sections_are_in_order() -> None:
    """Given the page, when read, then the title and sections are in the set order."""
    lines = README.splitlines()
    assert lines[0] == "# pyrmathmie"
    assert lines[2].startswith("**Languages:**")
    assert [line[3:] for line in lines if line.startswith("## ")] == [
        "Install",
        "Quick start",
        "Functions",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathmie" in README
    assert lines[-1] == "<!-- user-page -->"


def test_pyproject_names_the_readme_and_urls() -> None:
    """Given pyproject.toml, when read, then it names the page and the project links."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert 'readme = "README.md"' in text.splitlines()
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert not any(c.startswith("License ::") for c in project["classifiers"])
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= set(project["urls"])


def test_links_are_absolute_and_no_repository_text() -> None:
    """Given the page, when scanned, then links are absolute and no work text occurs."""
    links = re.findall(r"\]\(\s*([^)\s]*)", README)
    links += re.findall(r"^\s*\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    assert links
    assert [link for link in links if not link.startswith(("https://", "#"))] == []
    for word in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3"):
        assert word not in README.lower(), f"forbidden text: {word}"
