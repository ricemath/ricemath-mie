"""Check that the npm package, the C archive and the wheel carry NOTICE with the licence files.

Run from any folder: python3 -I tools/check_notice_copies.py
"""

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def read(name: str) -> str:
    """Return the text of a file in the repository."""
    return (ROOT / name).read_text(encoding="utf-8")


def main() -> int:
    """Return 0 when every packaging reference and copy holds, 1 otherwise."""
    files = json.loads(read("wasm/js/package.json"))["files"]
    checks = {
        "wasm/build-npm.sh": "NOTICE" in read("wasm/build-npm.sh"),
        "wasm/js/package.json": "NOTICE" in files,
        ".github/workflows/c-release.yml": "NOTICE" in read(".github/workflows/c-release.yml"),
        ".github/workflows/wheels.yml": "NOTICE" in read(".github/workflows/wheels.yml"),
        "python/pyproject.toml": "NOTICE" in read("python/pyproject.toml"),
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
