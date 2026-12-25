"""Run test_replay.py against an installed pyrmathmie wheel (wheel workflow test command).

Usage: python run_wheel_replay.py <repository root> <native results file>. The results file
is the output of `cargo run --release --locked -p ricemath-mie-wasm --example fixture_results`.
RICEMATH_MIE_LIB and the PYTHONPATH entries are removed, so the import must find the
installed package and its compiled pyo3 module. The wheel holds no C library, so the ctypes
backend case of the replay does not run.

With a third argument, the path of a C library (the library of a C archive), only the ctypes
backend case runs, and RICEMATH_MIE_LIB is set to that path. The pyo3 module is not used.
"""

import os
import sys
from pathlib import Path

import pytest


def main() -> int:
    """Run the replay test in this interpreter, with the installed package only."""
    root = Path(sys.argv[1]).resolve()
    results = Path(sys.argv[2]).resolve()
    if not results.is_file():
        message = f"native fixture results not found: {results}"
        raise FileNotFoundError(message)
    extra = {
        str(Path(entry).resolve())
        for entry in os.environ.get("PYTHONPATH", "").split(os.pathsep)
        if entry
    }
    sys.path[:] = [
        entry for entry in sys.path if not entry or str(Path(entry).resolve()) not in extra
    ]
    library = Path(sys.argv[3]).resolve() if len(sys.argv) > 3 else None
    if library is not None and not library.is_file():
        message = f"C library not found: {library}"
        raise FileNotFoundError(message)
    os.environ.pop("RICEMATH_MIE_LIB", None)
    if library is not None:
        os.environ["RICEMATH_MIE_LIB"] = str(library)
    os.environ.pop("PYTHONPATH", None)
    os.environ["RICEMATH_MIE_RESULTS"] = str(results)
    test = root / "python" / "tests" / "test_replay.py"
    select = "ctypes" if library is not None else "not ctypes"
    return int(pytest.main(["-q", "-p", "no:cacheprovider", "-k", select, str(test)]))


if __name__ == "__main__":
    sys.exit(main())
