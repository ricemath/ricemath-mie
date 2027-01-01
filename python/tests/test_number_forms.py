"""Check type dispatch against the native forms and the number-form catalogue."""

import ast
import csv
import inspect
import io
import os
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

import pyrmathmie as mie
import pytest
from pyrmathmie._forms import _call_ratio
from pyrmathmie._forms_generated import FORMS
from test_pyo3_parity import bits, ctypes_function


def test_integer_is_never_silently_rounded() -> None:
    """Given an unrepresentable integer, when rounded forms run, then they refuse it."""
    with pytest.raises(ValueError, match="integer"):
        mie.cross_section(2**53 + 1, 1.0)
    with pytest.raises(ValueError, match="integer"):
        mie.cross_section(2**53 + 1, 1)


def test_ratio_dispatch() -> None:
    """Given exact input types, when called, then the ratio form accepts them."""
    assert mie.size_parameter(Fraction(1, 2), Fraction(1, 2), Fraction(133, 100)) == (
        mie.size_parameter(0.5, 0.5, 1.33)
    )


def test_boolean_is_refused() -> None:
    """Given a bool, when a real argument is bound, then it is refused."""
    with pytest.raises(TypeError):
        mie.cross_section(q=True, radius=1.0)


ROOT = Path(__file__).resolve().parents[2]
BOUND = sorted(FORMS.keys() & set(mie.__all__))


def _example(name: str) -> tuple:
    """Evaluate only generated scalar literals, with no builtins available."""
    tree = ast.parse("(" + FORMS[name]["example"] + ",)", mode="eval")

    def value(node: ast.expr) -> complex | float | int:
        if isinstance(node, ast.BinOp) and isinstance(node.op, ast.Div):
            return ast.literal_eval(node.left) / ast.literal_eval(node.right)
        if isinstance(node, ast.Call):
            return complex(*(value(a) for a in node.args))
        return ast.literal_eval(node)

    return tuple(value(node) for node in tree.body.elts)


@pytest.mark.parametrize("name", BOUND)
def test_each_catalogue_form(name: str) -> None:
    """Given every bound catalogue example, when each form runs, then native bits match."""
    function, desc = getattr(mie, name), FORMS[name]
    args = _example(name)
    assert bits(function(*args)) == bits(ctypes_function(name)(*args))
    ratios = tuple(Fraction(v) if k == "s" else v for v, k in zip(args, desc["kinds"], strict=True))
    assert bits(function(*ratios)) == bits(ctypes_function(name)(*args))
    integers = tuple(round(v) if k == "s" else v for v, k in zip(args, desc["kinds"], strict=True))
    # Some examples (the small-sphere radius) round to zero, outside the function domain.
    integers = tuple(
        1 if k == "s" and v == 0 else v for v, k in zip(integers, desc["kinds"], strict=True)
    )
    floats = tuple(
        float(v) if k == "s" else v for v, k in zip(integers, desc["kinds"], strict=True)
    )
    assert bits(function(*integers)) == bits(ctypes_function(name)(*floats))
    numpy = pytest.importorskip("numpy")
    singles = tuple(
        numpy.float32(v) if k == "s" else v for v, k in zip(args, desc["kinds"], strict=True)
    )
    assert bits(function(*singles)) == bits(ctypes_function(name + "_f32")(*singles))
    assert function(**dict(zip(desc["names"], ratios, strict=True))) == function(*ratios)
    assert list(inspect.signature(function).parameters) == desc["names"]


@pytest.mark.parametrize("name", BOUND)
def test_integer_and_bool_boundaries(name: str) -> None:
    """Given every real slot, when it gets a bool or a rounded integer, then it fails."""
    desc, function, args = FORMS[name], getattr(mie, name), list(_example(name))
    for index, kind in enumerate(desc["kinds"]):
        if kind != "s":
            continue
        for value in (2**53 + 1, 2**64):
            changed = [*args]
            changed[index] = value
            with pytest.raises(ValueError, match="integer"):
                function(*changed)
        changed = [*args]
        changed[index] = True
        with pytest.raises(TypeError, match="bool"):
            function(*changed)


def test_coverage_against_table() -> None:
    """Given the whole catalogue, when checked, then each form exists or the page explains it."""
    rows = csv.DictReader(io.StringIO((ROOT / "docs/number-forms.tsv").read_text()), delimiter="\t")
    page = (
        (ROOT / "python/README.md")
        .read_text()
        .split("## Number types", 1)[1]
        .split("## Accuracy", 1)[0]
    )
    for row in rows:
        name = row["function"]
        if row["f64"] == "-":
            continue
        if name not in BOUND:
            assert f"`{name}`" in page, name
            continue
        for form in ("f32", "ratio", "integer"):
            assert FORMS[name][form] == row[form]
        assert getattr(mie, name).__wrapped__ is not None
    assert not any(n.endswith(("_ratio", "_i64")) for n in mie.__all__)


def test_denominator_and_ratio_range() -> None:
    """Given invalid ratio construction or int64 overflow, when used, then it fails."""
    with pytest.raises(ZeroDivisionError):
        mie.terms(Fraction(1, 0))
    with pytest.raises(ValueError, match="ratio"):
        mie.terms(Fraction(1, 2**64))


def test_single_range() -> None:
    """Given an input above the f32 range, when rounded, then it is refused."""
    with pytest.raises(mie.MieError):
        mie.cross_section_f32(1e40, 1.0)
    numpy = pytest.importorskip("numpy")
    with numpy.errstate(over="ignore"), pytest.raises(mie.MieError):
        mie.cross_section(numpy.float32(1e40), numpy.float32(1.0))


def test_no_implicit_numpy_import() -> None:
    """Given a fresh interpreter, when the package imports, then numpy stays unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys, pyrmathmie; assert 'numpy' not in sys.modules; pyrmathmie.terms(1.0)",
        ],
        check=False,
        capture_output=True,
        text=True,
        env=os.environ.copy(),
    )
    assert result.returncode == 0, result.stderr


def test_exact_result_is_fraction() -> None:
    """Given the exact C formula, when the shared dispatcher runs, then it retains the ratio."""
    # This operation is not yet exported by the Python package; exercise its generated ABI.
    value = _call_ratio(
        "mass_extinction_coefficient",
        [2, Fraction(1, 1000000), 1500],
        FORMS["mass_extinction_coefficient"],
    )
    assert value == Fraction(1000)
    assert isinstance(value, Fraction)


def test_ratio_error_details() -> None:
    """Given invalid ratio inputs, when C refuses them, then public error fields survive."""
    with pytest.raises(mie.InvalidInputError) as caught:
        mie.cross_section(Fraction(-1), Fraction(1))
    assert caught.value.field == "q"
    assert caught.value.kind_name == "invalid_input"
    assert caught.value.status == 1
    assert caught.value.position == 0
