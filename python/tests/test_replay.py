"""Replay native Rust fixture results through the public Python package."""

import os
import struct
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
from unittest.mock import patch

import ricemath_mie as mie


def _scalars(values: list[float]) -> tuple[float, ...]:
    return tuple(values)


def _sphere(values: list[float]) -> tuple[complex, ...]:
    x, real, imag, *angle = values
    return (x, complex(real, imag), *angle)


def _index(values: list[float]) -> tuple[complex, float]:
    real, imag, medium = values
    return complex(real, imag), medium


# Each entry names the public f64 function and its flat-argument decoder.
FUNCTIONS = {
    "amplitude_s1": (mie.amplitude_s1, _sphere),
    "amplitude_s2": (mie.amplitude_s2, _sphere),
    "asymmetry": (mie.asymmetry, _sphere),
    "coefficients": (mie.coefficients, _sphere),
    "cross_section": (mie.cross_section, _scalars),
    "linear_polarization": (mie.linear_polarization, _sphere),
    "mueller_s11": (mie.mueller_s11, _sphere),
    "mueller_s12": (mie.mueller_s12, _sphere),
    "mueller_s33": (mie.mueller_s33, _sphere),
    "mueller_s34": (mie.mueller_s34, _sphere),
    "phase_function": (mie.phase_function, _sphere),
    "q_abs": (mie.q_abs, _sphere),
    "q_back": (mie.q_back, _sphere),
    "q_ext": (mie.q_ext, _sphere),
    "q_pr": (mie.q_pr, _sphere),
    "q_sca": (mie.q_sca, _sphere),
    "rayleigh_q_abs": (mie.rayleigh_q_abs, _sphere),
    "rayleigh_q_ext": (mie.rayleigh_q_ext, _sphere),
    "rayleigh_q_sca": (mie.rayleigh_q_sca, _sphere),
    "relative_index": (mie.relative_index, _index),
    "size_parameter": (mie.size_parameter, _scalars),
    "terms": (mie.terms, _scalars),
    "work_len": (mie.work_len, _scalars),
}


@dataclass(frozen=True)
class Row:
    """One R record, retaining its precision and fixture location for diagnostics."""

    precision: str
    function: str
    location: str
    arguments: str
    selection: str
    code: str
    expected: str
    field: str


def read_results() -> tuple[list[Row], int]:
    """Read a complete native replay stream; missing configuration is an error."""
    filename = os.environ.get("RICEMATH_MIE_RESULTS")
    if not filename:
        message = "RICEMATH_MIE_RESULTS must name the native fixture_results.tsv"
        raise RuntimeError(message)
    rows, end = [], None
    with Path(filename).open(encoding="utf-8") as stream:
        for line in stream:
            assert end is None, "record after END"
            if line.startswith("END "):
                tag, count = line.split()
                assert tag == "END"
                end = int(count)
                continue
            fields = line.rstrip("\n").split("\t")
            assert len(fields) == 9, "invalid R column count"
            assert fields[0] == "R", "invalid R tag"
            row = Row(*fields[1:])
            assert row.precision in ("f64", "f32"), "unknown precision"
            rows.append(row)
    assert end is not None, "missing END count"
    return rows, end


def _from_bits(text: str) -> float:
    return struct.unpack("<d", struct.pack("<Q", int(text, 16)))[0]


def _bits(values: tuple[float, ...]) -> str:
    return ",".join(struct.pack("<d", value)[::-1].hex() for value in values)


def _result_parts(
    row: Row, result: complex | tuple[list[complex], list[complex]] | None
) -> tuple[float, ...]:
    if row.function == "coefficients":
        assert isinstance(result, tuple), "expected coefficient arrays"
        a, b = result
        assert len(a) == len(b), "coefficient array lengths differ"
        order, part = row.selection.split(":")
        n = int(order)
        assert part in ("a", "b"), "unknown coefficient part"
        assert 1 <= n <= len(a), "coefficient order out of range"
        value = (a if part == "a" else b)[n - 1]
        return float(len(a)), value.real, value.imag
    assert row.selection == "-", "unexpected coefficient selection"
    if isinstance(result, complex):
        return result.real, result.imag
    assert isinstance(result, (float, int)), "expected scalar result"
    return (result,)


def compare_row(row: Row) -> None:
    """Check one row's public call, bits and error detail; reusable by thread tests."""
    function, decode = FUNCTIONS[row.function]
    if row.precision == "f32":
        function = getattr(mie, row.function + "_f32")
    args = decode([_from_bits(value) for value in row.arguments.split(",")])
    expected_code = int(row.code)
    actual_code, actual_field = 0, ""
    result = None
    try:
        result = function(*args)
    except mie.MieError as error:
        actual_code, actual_field = error.code, error.field
    assert actual_code == expected_code, f"code {actual_code}, expected {expected_code}"
    if expected_code:
        expected_field = "" if row.field == "-" else row.field
        assert actual_field == expected_field, (
            f"field {actual_field!r}, expected {expected_field!r}"
        )
        assert row.expected == "-", "error row has result bits"
    else:
        actual = _bits(_result_parts(row, result))
        assert actual == row.expected, f"bits {actual}, expected {row.expected}"


def test_fixture_rows_replay() -> None:
    """Given native R rows, when replayed, then retain every bit, code and field."""
    rows, _ = read_results()
    differences = []
    for row in rows:
        try:
            compare_row(row)
        except (AssertionError, KeyError, ValueError, TypeError, IndexError, mie.MieError) as error:
            differences.append(f"{row.precision} {row.function} {row.location}: {error}")
    assert not differences, f"{len(differences)} fixture differences:\n" + "\n".join(
        differences[:10]
    )


def test_every_function_covered() -> None:
    """Given the stream, when counted, then cover all 23 functions and 16075 rows."""
    rows, end = read_results()
    assert len(rows) == end == 16075, "R count must equal END and the fixture total"
    assert Counter(row.precision for row in rows) == {"f64": 8230, "f32": 7845}
    assert len(FUNCTIONS) == 23
    for precision in ("f64", "f32"):
        assert {row.function for row in rows if row.precision == precision} == set(FUNCTIONS)


def test_results_environment_required() -> None:
    """Given no results variable, when loading rows, then fail and name it."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_MIE_RESULTS", None)
        message = ""
        try:
            read_results()
        except RuntimeError as error:
            message = str(error)
        assert "RICEMATH_MIE_RESULTS" in message
