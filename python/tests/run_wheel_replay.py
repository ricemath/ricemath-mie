"""Run test_replay.py against an installed pyrmmie wheel (wheel workflow test command).

Usage: python run_wheel_replay.py <repository root>. RICEMATH_MIE_LIB and PYTHONPATH are
removed, so the import must find the installed package and its bundled _lib/ library.
"""

import os
import shutil
import subprocess
import sys
from pathlib import Path


def main() -> int:
    """Make the native results stream if it is missing, then run the replay test."""
    root = Path(sys.argv[1]).resolve()
    results = root / "target" / "python" / "fixture_results.tsv"
    if not results.is_file():
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to make the native fixture results"
            raise RuntimeError(message)
        results.parent.mkdir(parents=True, exist_ok=True)
        example = ["run", "--release", "--locked", "-p", "ricemath-mie-wasm"]
        with results.open("w", encoding="utf-8") as stream:
            subprocess.run(  # noqa: S603
                [cargo, *example, "--example", "fixture_results"],
                cwd=root,
                stdout=stream,
                check=True,
            )
    environment = {
        key: value
        for key, value in os.environ.items()
        if key not in {"RICEMATH_MIE_LIB", "PYTHONPATH"}
    }
    environment["RICEMATH_MIE_RESULTS"] = str(results)
    test = root / "python" / "tests" / "test_replay.py"
    command = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", str(test)]
    return subprocess.run(command, env=environment, check=False).returncode  # noqa: S603


if __name__ == "__main__":
    sys.exit(main())
