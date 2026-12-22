"""The maturin wheel: pyproject settings, wheel contents, wheel workflow and documentation.

`test_wheel_contents` reads the wheel that tools/gate.sh builds into target/wheels/; set
PYRMATHMIE_WHEEL to read another wheel file.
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
# The platforms of the cibuildwheel workflow that maturin-action replaced: (runner, target,
# manylinux value of maturin-action; "auto" is manylinux, musllinux_1_2 is musllinux).
PLATFORMS = {
    ("ubuntu-24.04", "x86_64", "auto"),
    ("ubuntu-24.04", "x86_64", "musllinux_1_2"),
    ("ubuntu-24.04-arm", "aarch64", "auto"),
    ("ubuntu-24.04-arm", "aarch64", "musllinux_1_2"),
    ("macos-15-intel", "x86_64", ""),
    ("macos-15", "aarch64", ""),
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
    assert maturin["module-name"] == "pyrmathmie._native_pyo3"
    assert any(feature.startswith("pyo3/abi3") for feature in maturin["features"])
    assert (PYPROJECT.parent / maturin["manifest-path"]).is_file()
    assert "setuptools" not in data.get("tool", {})
    assert not (PYPROJECT.parent / "setup.py").exists()


def _wheel() -> Path:
    named = os.environ.get("PYRMATHMIE_WHEEL")
    if named:
        return Path(named)
    wheels = sorted((ROOT / "target" / "wheels").glob("pyrmathmie-*.whl"))
    assert len(wheels) == 1, f"expected one wheel in target/wheels, found {wheels}"
    return wheels[0]


def test_wheel_contents() -> None:
    """Given the head wheel, when its file list is read, then it holds pyo3 and ctypes files."""
    wheel = _wheel()
    assert re.search(r"-cp311-abi3-[^-]+\.whl$", wheel.name), wheel.name
    names = set(zipfile.ZipFile(wheel).namelist())
    modules = [
        name for name in names if re.fullmatch(r"pyrmathmie/_native_pyo3\.(abi3\.so|pyd)", name)
    ]
    assert len(modules) == 1, f"pyo3 extension module missing: {sorted(names)}"
    for name in ("__init__.py", "__init__.pyi", "_native_pyo3.pyi", "py.typed", *CTYPES_FILES):
        assert f"pyrmathmie/{name}" in names, f"pyrmathmie/{name} missing"
    assert not any(name.startswith("tests/") for name in names)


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
        (entry["os"], entry["target"], entry.get("manylinux", ""))
        for entry in entries
        if "os" in entry and "target" in entry
    }


def test_workflow_publishes_on_py_tag() -> None:
    """Given wheels.yml, when parsed, then maturin builds all, publish has no secret."""
    text = WORKFLOW.read_text(encoding="utf-8")
    assert "maturin build --release --locked" in text
    assert "cibuildwheel" not in text
    assert "secrets" not in text.lower()
    assert "upload-pypi" not in text.lower()
    assert "twine" not in text.lower()
    assert text.count("id-token: write") == 1
    assert "environment:\n      name: pypi" in text
    runners = set(re.findall(r"\{ name: [a-z0-9_-]+, os: ([a-z0-9.-]+)", text))
    assert runners == {
        "ubuntu-24.04",
        "ubuntu-24.04-arm",
        "macos-15-intel",
        "macos-15",
        "windows-2025",
        "windows-11-arm",
    }


def test_docs_mention_pyo3() -> None:
    """Given docs/python.md, when read, then it names the pyo3 module and the overhead note."""
    text = DOCS.read_text(encoding="utf-8")
    assert "pyrmathmie._native_pyo3" in text
    assert re.search(r"wheel[^.]*compiled pyo3 module", text)
    assert "## Call overhead: ctypes and pyo3" in text
    assert re.search(r"\d+(\.\d+)? µs", text), "the overhead note has measured numbers"
