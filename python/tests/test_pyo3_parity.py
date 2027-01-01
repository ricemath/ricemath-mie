"""Parity of the pyo3 module pyrmathmie._native_pyo3 with the ctypes layer of pyrmathmie."""

import ast
import importlib
import inspect
import math
import os
import re
import shutil
import struct
import subprocess
import sys
from array import array
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from typing import Any

import pyrmathmie
import pytest
from pyrmathmie import _basic, _errors, _series

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
SOURCE = ROOT / "python" / "pyrmathmie"
MODULE_DIR = ROOT / "target" / "pyo3" / "pyrmathmie"
NAMES = sorted(
    name + suffix
    for module in (_basic, _series)
    for name in module.FUNCTIONS
    for suffix in ("", "_f32")
)


def native() -> ModuleType:
    """Import pyrmathmie._native_pyo3 from the folder that tools/gate.sh fills."""
    if str(MODULE_DIR) not in pyrmathmie.__path__:
        pyrmathmie.__path__.append(str(MODULE_DIR))
    return importlib.import_module("pyrmathmie._native_pyo3")


def ctypes_function(name: str) -> Callable[..., Any]:
    """Return the ctypes binding of a public name, from its source module."""
    base = name.removesuffix("_f32")
    module = _basic if base in _basic.FUNCTIONS else _series
    return getattr(module, name)


def shape(signature: inspect.Signature) -> list[tuple[str, Any, Any]]:
    """Return the parameter names, kinds and defaults of a signature."""
    return [(p.name, p.kind, p.default) for p in signature.parameters.values()]


def bits(value: object) -> object:
    """Return a value with each float replaced by its IEEE-754 bit pattern."""
    if isinstance(value, float):
        return struct.pack("<d", value)
    if isinstance(value, complex):
        return (bits(value.real), bits(value.imag))
    if isinstance(value, tuple | list):
        return [bits(item) for item in value]
    return value


def outcome(function: Callable[..., Any], args: tuple[object, ...]) -> tuple[str, object]:
    """Return ("ok", bits of the result) or ("error", class name and C fields)."""
    try:
        return ("ok", bits(function(*args)))
    except (TypeError, ValueError, ArithmeticError) as error:
        fields = tuple(getattr(error, key, None) for key in ("code", "field", "reason"))
        bases = tuple(cls.__name__ for cls in type(error).__mro__)
        return ("error", (bases, fields))


def sample_args(name: str) -> list[tuple[object, ...]]:
    """Return argument tuples for a public function: valid and edge values."""
    params = list(inspect.signature(ctypes_function(name)).parameters)
    values = {
        "x": (0.1, 1.5, 12.0, 0.0, -1.0, math.nan, math.inf),
        "m": (1.33 + 0.01j, 1.5, 2 - 1j, 0j, complex(math.nan, 0.0)),
        "mu": (-1.0, 0.3, 1.0, 2.0),
    }
    default = (0.5, 1.0, 2.5, 0.0, -1.0, math.nan)
    rows: list[tuple[object, ...]] = []
    for index in range(max(len(values.get(p, default)) for p in params)):
        row = []
        for param in params:
            choices = values.get(param, default)
            row.append(choices[index % len(choices)])
        rows.append(tuple(row))
    base = tuple(values.get(p, default)[1] for p in params)
    rows.extend(
        (*base[:position], value, *base[position + 1 :])
        for position, param in enumerate(params)
        for value in values.get(param, default)
    )
    return rows


def test_public_names_and_signatures_match() -> None:
    """Each public name exists in both layers with the same names, kinds and defaults."""
    module = native()
    pyo3_names = sorted(
        name
        for name in dir(module)
        if not name.startswith(("_", "raise_")) and inspect.isbuiltin(getattr(module, name))
    )
    assert pyo3_names == NAMES
    for name in NAMES:
        ctypes_shape = shape(inspect.signature(ctypes_function(name)))
        pyo3_shape = shape(inspect.signature(getattr(module, name)))
        assert pyo3_shape == ctypes_shape, name


def test_error_classes_match_per_function() -> None:
    """Input that makes the C library fail raises the same class and C fields in both."""
    module = native()
    for name in NAMES:
        params = list(inspect.signature(ctypes_function(name)).parameters)
        args = tuple(math.nan if p != "m" else complex(math.nan, 0.0) for p in params)
        with pytest.raises(_errors.MieError) as ctypes_error:
            ctypes_function(name)(*args)
        with pytest.raises(module.MieError) as pyo3_error:
            getattr(module, name)(*args)
        assert type(pyo3_error.value).__name__ == type(ctypes_error.value).__name__, name
        assert issubclass(
            type(pyo3_error.value), getattr(module, type(ctypes_error.value).__name__)
        )
        assert outcome(getattr(module, name), args) == outcome(ctypes_function(name), args), name


def test_results_equal_bits() -> None:
    """The same f64 and f32 arguments give bit-equal results or the same error in both."""
    module = native()
    for name in NAMES:
        for args in sample_args(name):
            expected = outcome(ctypes_function(name), args)
            assert outcome(getattr(module, name), args) == expected, (name, args)
    # Keyword arguments (no defaults exist, so none can be left out) give the same result.
    assert module.amplitude_s1(x=1.5, m=1.33 + 0.01j, mu=0.3) == ctypes_function("amplitude_s1")(
        mu=0.3, m=1.33 + 0.01j, x=1.5
    )
    for layer in (module.q_ext, ctypes_function("q_ext")):
        with pytest.raises(TypeError):
            layer(1.5)


def test_buffer_edge_cases() -> None:
    """No public function takes a slice; a buffer argument fails with the same class in both.

    The ctypes layer has no slice parameter, so an empty, wrong-format or non-contiguous
    buffer reaches a scalar or complex parameter, where both layers raise TypeError.
    """
    module = native()
    buffers = (
        memoryview(b""),
        memoryview(array("d")),
        memoryview(array("f", [1.0])),
        memoryview(array("i", [1, 2])),
        memoryview(array("d", [1.0, 2.0, 3.0, 4.0]))[::2],
        bytearray(),
    )
    for name in NAMES:
        params = list(inspect.signature(ctypes_function(name)).parameters)
        base = tuple(1.33 + 0.01j if p == "m" else 0.5 for p in params)
        for position in range(len(params)):
            for buffer in buffers:
                args = (*base[:position], buffer, *base[position + 1 :])
                expected = outcome(ctypes_function(name), args)
                assert expected[0] == "error", (name, position)
                assert outcome(getattr(module, name), args)[1][0][0] == expected[1][0][0]


def test_no_unsafe_no_numpy() -> None:
    """python/pyo3 has no unsafe block and no numpy dependency."""
    sources = list(PACKAGE.rglob("*.rs"))
    assert sources
    for path in sources:
        code = "\n".join(
            line.split("//", 1)[0] for line in path.read_text(encoding="utf-8").splitlines()
        )
        assert not re.search(r"\bunsafe\b", code), path
    manifest = (PACKAGE / "Cargo.toml").read_text(encoding="utf-8").lower()
    assert "numpy" not in manifest
    assert "numpy" not in (PACKAGE / "Cargo.lock").read_text(encoding="utf-8").lower()


def run_import(path: Path, check: str) -> str:
    """Run `import pyrmathmie` in a fresh interpreter with `path` first.

    Print BACKEND and `check`.
    """
    env = os.environ | {"PYTHONPATH": str(path), "PYTHONDONTWRITEBYTECODE": "1", "CHECK": check}
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import os, pyrmathmie; print(pyrmathmie.BACKEND, eval(os.environ['CHECK']))",
        ],
        env=env,
        capture_output=True,
        text=True,
        check=True,
    )
    return result.stdout.strip()


def test_init_selects_backend(tmp_path: Path) -> None:
    """`import pyrmathmie` takes the pyo3 module when present, else the ctypes layer."""
    native()
    absent = run_import(
        ROOT / "python",
        "pyrmathmie.q_ext.__wrapped__ is pyrmathmie._series.q_ext"
        " and pyrmathmie.terms.__wrapped__ is pyrmathmie._basic.terms"
        " and pyrmathmie.MieError is pyrmathmie._errors.MieError",
    )
    assert absent == "ctypes True"
    package = tmp_path / "pyrmathmie"
    shutil.copytree(SOURCE, package)
    shutil.copy(next(MODULE_DIR.glob("_native_pyo3*")), package)
    present = run_import(
        tmp_path,
        "all(getattr(getattr(pyrmathmie, n), '__wrapped__', getattr(pyrmathmie, n))"
        " is getattr(pyrmathmie._native_pyo3, n)"
        " for n in pyrmathmie.__all__"
        " if hasattr(pyrmathmie._native_pyo3, n)"
        " and not n.startswith(('size_parameter', 'relative_index',"
        " 'cross_section', 'rayleigh_q_')))"
        " and pyrmathmie.q_ext(1.5, 1.5) > 0",
    )
    assert present == "pyo3 True"


def stub_shapes(path: Path) -> dict[str, list[tuple[str, int]]]:
    """Return the parameter names and default counts of each function of a stub file."""
    tree = ast.parse(path.read_text(encoding="utf-8"))
    return {
        node.name: [(arg.arg, len(node.args.defaults)) for arg in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }


def test_stubs_match_module() -> None:
    """Each public name has a stub with the parameters and defaults of the pyo3 module."""
    module = native()
    for stub in (SOURCE / "__init__.pyi", SOURCE / "_native_pyo3.pyi"):
        shapes = stub_shapes(stub)
        for name in NAMES:
            assert name in shapes, (stub.name, name)
            signature = inspect.signature(getattr(module, name))
            expected = [
                (
                    p.name,
                    sum(
                        q.default is not inspect.Parameter.empty
                        for q in signature.parameters.values()
                    ),
                )
                for p in signature.parameters.values()
            ]
            assert shapes[name] == expected, (stub.name, name)
