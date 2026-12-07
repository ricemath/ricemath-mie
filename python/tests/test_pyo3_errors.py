"""The pyo3 module pyrmmie._native_pyo3: Cargo package and exception classes like the ctypes layer."""

import importlib
import json
import re
import subprocess
import tomllib
from pathlib import Path

import pytest

import pyrmmie
from pyrmmie import _errors
from pyrmmie._native import ERROR_DETAIL

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
MODULE_DIR = ROOT / "target" / "pyo3" / "pyrmmie"
CLASS_NAMES = ("MieError", "InvalidInputError", "NoValueError")
FIELDS = {"code", "status", "kind_name", "position", "field", "reason"}
# Each C status (1 to 5), a status that the C library does not know (6, 255) and codes that
# carry an argument position (code = status + 256 * (position + 1)).
CODES = (1, 2, 3, 4, 5, 6, 255, 257, 258, 3 + 256 * 3, 1 + 256 * 1000)


def native():
    """Import pyrmmie._native_pyo3 from the folder that tools/gate.sh fills."""
    if str(MODULE_DIR) not in pyrmmie.__path__:
        pyrmmie.__path__.append(str(MODULE_DIR))
    return importlib.import_module("pyrmmie._native_pyo3")


def ctypes_error(code, field, reason):
    """The exception that the ctypes layer raises for a code and detail, or None."""
    detail = ERROR_DETAIL()
    detail.code = code
    detail.field = field.encode("utf-8")
    detail.reason = reason.encode("utf-8")
    try:
        _errors.check(code, detail)
    except _errors.MieError as exc:
        return exc
    return None


def pyo3_error(code, field, reason):
    """The exception that the pyo3 module raises for a code and detail, or None."""
    module = native()
    try:
        module.raise_for_code(code, field, reason)
    except module.MieError as exc:
        return exc
    return None


def assert_same(ours, theirs):
    """Same class name, same message and same field values."""
    assert type(ours).__name__ == type(theirs).__name__
    assert str(ours) == str(theirs)
    assert ours.args == theirs.args
    assert set(vars(ours)) == set(vars(theirs)) == FIELDS
    for name in FIELDS:
        assert getattr(ours, name) == getattr(theirs, name), name


def test_pyo3_package_is_excluded_from_workspace():
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert "python/pyo3" in root["workspace"]["exclude"]
    done = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=50,
    )
    metadata = json.loads(done.stdout)
    members = set(metadata["workspace_members"])
    paths = [Path(p["manifest_path"]) for p in metadata["packages"] if p["id"] in members]
    assert paths
    assert all(PACKAGE not in p.parents for p in paths)
    assert all(p["name"] != "pyrmmie-pyo3" for p in metadata["packages"])
    ours = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert ours["lints"] == root["workspace"]["lints"]
    assert "workspace" not in ours.get("lints", {})


def test_pyo3_cargo_manifest():
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["lib"]["name"] == "_native_pyo3"
    assert manifest["dependencies"]["ricemath-mie"]["path"] == "../.."
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text(encoding="utf-8"))
    locked = [p["version"] for p in lock["package"] if p["name"] == "pyo3"]
    assert locked == [pyo3["version"][1:]]


def test_native_pyo3_imports():
    module = native()
    assert module.__name__ == "pyrmmie._native_pyo3"
    assert Path(module.__file__).parent == MODULE_DIR


def test_error_classes_match_ctypes():
    module = native()
    for name in CLASS_NAMES:
        theirs = getattr(_errors, name)
        ours = getattr(module, name)
        assert ours.__name__ == theirs.__name__
        assert ours.__module__ == "pyrmmie._native_pyo3"
        assert [b.__name__ for b in ours.__bases__] == [b.__name__ for b in theirs.__bases__]
        assert ours.__doc__ == theirs.__doc__
        # The status numbers for which each layer raises exactly this class.
        their_status = {c for c in range(1, 256) if type(ctypes_error(c, "f", "r")) is theirs}
        our_status = {c for c in range(1, 256) if type(pyo3_error(c, "f", "r")) is ours}
        assert our_status == their_status
        if ours.STATUS is None:
            assert len(our_status) > 1
        else:
            assert our_status == {ours.STATUS}
    assert issubclass(module.InvalidInputError, ValueError)
    assert issubclass(module.NoValueError, ArithmeticError)
    assert not issubclass(module.MieError, ValueError | ArithmeticError)


@pytest.mark.parametrize("code", CODES)
def test_status_maps_to_same_class(code):
    field, reason = "x", "is not finite"
    ours = pyo3_error(code, field, reason)
    theirs = ctypes_error(code, field, reason)
    assert ours is not None and theirs is not None
    assert_same(ours, theirs)
    assert isinstance(ours, native().MieError)


def test_status_zero_and_empty_detail():
    assert pyo3_error(0, "x", "r") is None
    assert ctypes_error(0, "x", "r") is None
    assert_same(pyo3_error(2, "", ""), ctypes_error(2, "", ""))
    assert str(pyo3_error(6, "", "")) == "unknown: : "


@pytest.mark.parametrize(("sample", "code"), [(0, 257), (1, 1), (2, 2)])
def test_rust_error_maps_to_same_class(sample, code):
    module = native()
    with pytest.raises(module.MieError) as caught:
        module.raise_core_error(sample)
    ours = caught.value
    assert ours.code == code
    assert_same(ours, ctypes_error(code, ours.field, ours.reason))
    assert module.raise_core_error(3) is None
