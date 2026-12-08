"""Run test_replay.py against an installed pyrmathmie wheel (wheel workflow test command).

Usage: python run_wheel_replay.py <repository root> <native results file>. The results file
is the output of `cargo run --release --locked -p ricemath-mie-wasm --example fixture_results`.
RICEMATH_MIE_LIB and the PYTHONPATH entries are removed, so the import must find the
installed package and its compiled pyo3 module. The wheel holds no C library, so the ctypes
backend case of the replay does not run.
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
    os.environ.pop("RICEMATH_MIE_LIB", None)
    os.environ.pop("PYTHONPATH", None)
    os.environ["RICEMATH_MIE_RESULTS"] = str(results)
    test = root / "python" / "tests" / "test_replay.py"
    return int(pytest.main(["-q", "-p", "no:cacheprovider", "-k", "not ctypes", str(test)]))


if __name__ == "__main__":
    sys.exit(main())
