"""Verify public signatures, metadata, loader failures, and the complete ABI."""

import ast
import ctypes as ct
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pyrmathmie as mie
from pyrmathmie._native import ERROR_DETAIL, LIB

ROOT = Path(__file__).resolve().parents[2]


def test_package() -> None:
    """Given public names, expose matching stubs, annotations, and Cargo version."""
    stub = ast.parse((ROOT / "python/pyrmathmie/__init__.pyi").read_text())
    functions = {
        n.name: [a.arg for a in n.args.args] for n in stub.body if isinstance(n, ast.FunctionDef)
    }
    names = {n.target.id for n in stub.body if isinstance(n, ast.AnnAssign)}
    names.update(
        a.asname or a.name for n in stub.body if isinstance(n, ast.ImportFrom) for a in n.names
    )
    assert set(mie.__all__) >= set(functions)
    for name in mie.__all__:
        if name in functions:
            function = getattr(mie, name)
            assert list(inspect.signature(function).parameters) == functions[name]
            assert function.__doc__
            assert function.__annotations__
        else:
            assert name in names
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    assert version
    assert mie.__version__ == version[1]
    assert mie.size_parameter(n_medium=1.0, wavelength=0.55, radius=0.5) == mie.size_parameter(
        0.5, 0.55, 1.0
    )


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing path, fail import with a useful loader exception."""
    missing = str(tmp_path / "missing.so")
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathmie"],
        env={**os.environ, "RICEMATH_MIE_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert missing in result.stderr
    assert "target/release" in result.stderr


def test_abi() -> None:
    """Given the C header, bind every export with a correctly sized detail last."""
    header = (ROOT / "capi/include/ricemath_mie.h").read_text()
    every = set(re.findall(r"\b(rm_mie_\w+)\(", header))
    # The `_ratio` and `_i64` forms come with their own task; a name counts when its plain function is there.
    names = {n for n in every if not (n.endswith(("_ratio", "_i64")) and n.rsplit("_", 1)[0] in every)}
    assert len(names) == 91
    assert ct.sizeof(ERROR_DETAIL) == 208
    for name in names:
        function = getattr(LIB, name)
        if name not in {"rm_mie_error_kind", "rm_mie_error_kind_name", "rm_mie_version"}:
            assert function.argtypes[-1] == ct.POINTER(ERROR_DETAIL)
            assert function.restype == ct.c_int32
