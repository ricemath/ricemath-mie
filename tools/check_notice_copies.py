"""Check that the npm package, the C archive and the wheel carry NOTICE with the licence files.

Run from the repository root: python3 -I tools/check_notice_copies.py
"""

import json
import pathlib
import sys

ROOT = pathlib.Path(".")


def main() -> int:
    """Return 0 when every packaging reference and copy holds, 1 otherwise."""
    checks = {
        "wasm/build-npm.sh": "NOTICE" in (ROOT / "wasm/build-npm.sh").read_text(),
        "wasm/js/package.json": "NOTICE" in json.loads((ROOT / "wasm/js/package.json").read_text())["files"],
        ".github/workflows/c-release.yml": "NOTICE" in (ROOT / ".github/workflows/c-release.yml").read_text(),
        ".github/workflows/wheels.yml": "NOTICE" in (ROOT / ".github/workflows/wheels.yml").read_text(),
        "python/pyproject.toml": "NOTICE" in (ROOT / "python/pyproject.toml").read_text(),
    }
    bad = [name for name, ok in checks.items() if not ok]
    if bad:
        print("NOTICE is missing from: " + ", ".join(bad), file=sys.stderr)
        return 1
    for name in ("go/NOTICE",):
        if (ROOT / name).read_bytes() != (ROOT / "NOTICE").read_bytes():
            print(name + " differs from NOTICE", file=sys.stderr)
            return 1
    print("NOTICE copies and packaging references: OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
