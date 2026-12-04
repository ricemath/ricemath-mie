"""Exercise caller-owned storage while ctypes releases the Python lock."""

import struct
from concurrent.futures import Future, ThreadPoolExecutor
from threading import Barrier
from time import perf_counter

import pytest
import ricemath_mie as mie
from ricemath_mie._errors import check
from ricemath_mie._native import ERROR_DETAIL, LIB
from test_replay import FUNCTIONS, Row, _from_bits, read_results


def bits(value: object) -> object:
    """Retain every bit, including signed zero and every coefficient component."""
    if isinstance(value, float):
        return struct.pack("<d", value)
    if isinstance(value, complex):
        return struct.pack("<dd", value.real, value.imag)
    if isinstance(value, (tuple, list)):
        return tuple(bits(part) for part in value)
    assert isinstance(value, int)
    return value


def outcome(row: Row) -> object:
    """Capture the full public result or the exception belonging to this call."""
    function, decode = FUNCTIONS[row.function]
    if row.precision == "f32":
        function = getattr(mie, row.function + "_f32")
    arguments = decode([_from_bits(value) for value in row.arguments.split(",")])
    try:
        return bits(function(*arguments))
    except mie.MieError as error:
        return (
            type(error),
            error.code,
            error.field,
            error.status,
            error.position,
            error.kind_name,
            error.reason,
        )


def test_concurrent_calls_equal_serial_bits() -> None:
    """Given eight threads, when replayed four times, then retain serial bits/errors."""
    start = perf_counter()
    rows, _ = read_results()
    rows = [
        row
        for row in rows
        if not (row.function == "coefficients" and _from_bits(row.arguments.split(",")[0]) > 100)
    ]
    assert {(row.precision, row.function) for row in rows} == {
        (precision, name) for precision in ("f64", "f32") for name in FUNCTIONS
    }
    serial = [outcome(row) for row in rows]

    # docs/c-api.md: no shared state; each call owns its work buffer and detail
    # struct. The package makes fresh storage per call. ctypes releases the
    # Python lock during each C call, so these calls can run concurrently.
    def replay(worker: int) -> None:
        for _ in range(4):
            for index in range(worker, len(rows), 8):
                row = rows[index]
                assert outcome(row) == serial[index], (row.precision, row.function, row.location)

    with ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(replay, range(8)))
    assert perf_counter() - start < 20, "thread replay exceeded 20 seconds"


def test_code_decoded_after_another_threads_error() -> None:
    """Given a saved code, when decoded after another error, then keep its meaning."""
    barrier = Barrier(2)

    def fail_without_detail() -> int:
        code = LIB.rm_mie_cross_section(1.0, 1.0, None, None)
        barrier.wait(timeout=5)
        return code

    def decode_after_different_error(first: Future[int]) -> None:
        with pytest.raises(mie.InvalidInputError) as different:
            mie.size_parameter(1.0, -1.0, 1.0)
        assert different.value.position == 1
        assert different.value.field == "wavelength"
        barrier.wait(timeout=5)
        code = first.result(timeout=5)
        with pytest.raises(mie.MieError) as saved:
            check(code, ERROR_DETAIL())
        assert type(saved.value) is mie.MieError
        assert saved.value.code == code
        assert saved.value.status == 3
        assert saved.value.position == 2
        assert saved.value.kind_name == "null_pointer"
        assert saved.value.field == ""

    with ThreadPoolExecutor(max_workers=2) as pool:
        first = pool.submit(fail_without_detail)
        pool.submit(decode_after_different_error, first).result(timeout=10)
