"""The maturin wheel: pyproject settings, wheel contents, wheel workflow and documentation.

`test_wheel_contents` reads the wheel that tools/gate.sh builds into target/wheels/; set
PYRMMIE_WHEEL to read another wheel file.
"""

import os
import re
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PYPROJECT = ROOT / "python" / "pyproject.toml"
WORKFLOW = ROOT / ".github" / "workflows" / "wheels.yml"
DOCS = ROOT / "docs" / "python.md"
# The platforms of the cibuildwheel workflow that maturin-action replaced.
PLATFORMS = {
    ("ubuntu-24.04", "x86_64", "manylinux"),
    ("ubuntu-24.04", "x86_64", "musllinux"),
    ("ubuntu-24.04-arm", "aarch64", "manylinux"),
    ("ubuntu-24.04-arm", "aarch64", "musllinux"),
    ("macos-13", "x86_64", ""),
    ("macos-14", "aarch64", ""),
    ("windows-2022", "x64", ""),
}
CTYPES_FILES = ("_basic.py", "_errors.py", "_native.py", "_series.py")


def test_pyproject_uses_maturin() -> None:
    """Given pyproject.toml, when parsed, then maturin builds the abi3 pyo3 module."""
    data = tomllib.loads(PYPROJECT.read_text(encoding="utf-8"))
    assert data["build-system"]["build-backend"] == "maturin"
    assert any(item.startswith("maturin") for item in data["build-system"]["requires"])
    maturin = data["tool"]["maturin"]
    assert maturin["bindings"] == "pyo3"
    assert maturin["module-name"] == "pyrmmie._native_pyo3"
    assert any(feature.startswith("pyo3/abi3") for feature in maturin["features"])
    assert (PYPROJECT.parent / maturin["manifest-path"]).is_file()
    assert "setuptools" not in data.get("tool", {})
    assert not (PYPROJECT.parent / "setup.py").exists()


def _wheel() -> Path:
    named = os.environ.get("PYRMMIE_WHEEL")
    if named:
        return Path(named)
    wheels = sorted((ROOT / "target" / "wheels").glob("pyrmmie-*.whl"))
    assert len(wheels) == 1, f"expected one wheel in target/wheels, found {wheels}"
    return wheels[0]


def test_wheel_contents() -> None:
    """Given the head wheel, when its file list is read, then it holds pyo3 and ctypes files."""
    wheel = _wheel()
    assert re.search(r"-cp311-abi3-[^-]+\.whl$", wheel.name), wheel.name
    names = set(zipfile.ZipFile(wheel).namelist())
    modules = [
        name
        for name in names
        if re.fullmatch(r"pyrmmie/_native_pyo3\.(abi3\.so|pyd)", name)
    ]
    assert len(modules) == 1, f"pyo3 extension module missing: {sorted(names)}"
    for name in ("__init__.py", "__init__.pyi", "_native_pyo3.pyi", "py.typed", *CTYPES_FILES):
        assert f"pyrmmie/{name}" in names, f"pyrmmie/{name} missing"
    assert not any(name.startswith("tests/") for name in names)


def _jobs(text: str) -> set[tuple[str, str, str]]:
    jobs, current = set(), {}
    for line in text.splitlines():
        match = re.match(r"\s+(-\s+)?(name|os|target|manylinux):\s*(\S+)", line)
        if not match:
            continue
        if match.group(1) and current:
            jobs.add(current)
            current = {}
        current = {**current, match.group(2): match.group(3)} if isinstance(current, dict) else {}
        if match.group(1):
            current = {match.group(2): match.group(3)}
    if current:
        jobs.add(current)
    return jobs


def _matrix(text: str) -> set[tuple[str, str, str]]:
    """Return (os, target, manylinux) for each `- name:` entry of the matrix include list."""
    entries: list[dict[str, str]] = []
    for line in text.splitlines():
        match = re.match(r"\s+(-\s+)?(name|os|target|manylinux):\s*(\S+)", line)
        if not match or "${{" in line:
            continue
        if match.group(1):
            entries.append({})
        if entries:
            entries[-1][match.group(2)] = match.group(3).strip("\"'")
    return {
        (entry["os"], entry["target"], entry.get("manylinux", "").replace("musllinux_1_2", "musllinux").replace("auto", "manylinux"))
        for entry in entries
        if "os" in entry and "target" in entry
    }


def test_workflow_no_publish_no_secret() -> None:
    """Given wheels.yml, when parsed, then maturin-action builds every platform, no publish."""
    text = WORKFLOW.read_text(encoding="utf-8")
    assert "PyO3/maturin-action@" in text
    assert "cibuildwheel" not in text
    assert "secrets" not in text.lower()
    for word in ("publish", "upload-pypi", "twine", "pypa/gh-action-pypi", "id-token"):
        assert word not in text.lower().replace("publishes nothing", ""), word
    assert re.search(r"command:\s*build\b", text)
    assert _matrix(text) == PLATFORMS


def test_docs_mention_pyo3() -> None:
    """Given docs/python.md, when read, then it names the pyo3 module and the overhead note."""
    text = DOCS.read_text(encoding="utf-8")
    assert "pyrmmie._native_pyo3" in text
    assert re.search(r"wheel[^.]*compiled pyo3 module", text)
    assert "## Call overhead: ctypes and pyo3" in text
    assert re.search(r"\d+(\.\d+)? µs", text), "the overhead note has measured numbers"
