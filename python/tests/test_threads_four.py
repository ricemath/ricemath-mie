"""Four threads run the replay rows; the free-threaded import keeps the GIL off."""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import _from_bits, read_results
from test_threads import outcome


def test_four_threads_equal_serial_bits() -> None:
    """Given the replay rows, when 4 threads run them, then each result equals the serial bits."""
    rows, _ = read_results()
    rows = [
        row
        for row in rows
        if not (row.function == "coefficients" and _from_bits(row.arguments.split(",")[0]) > 100)
    ]
    serial = [outcome(row) for row in rows]

    def replay(worker: int) -> list[tuple[int, object]]:
        return [(index, outcome(rows[index])) for index in range(worker, len(rows), 4)]

    with ThreadPoolExecutor(max_workers=4) as pool:
        parts = list(pool.map(replay, range(4)))
    seen = 0
    for part in parts:
        for index, result in part:
            assert result == serial[index], (rows[index].function, rows[index].location)
            seen += 1
    assert seen == len(rows)


def test_import_keeps_gil_off() -> None:
    """Given the GIL is off before the import, when pyrmathmie is imported, then it stays off."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        return
    importlib.import_module("pyrmathmie")
    importlib.import_module("pyrmathmie._native_pyo3")
    assert not check()
