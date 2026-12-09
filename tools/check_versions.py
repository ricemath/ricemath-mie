"""Gate check: the Python package has the version of the crate (standard library only).

Run: python3 -I tools/check_versions.py [--self-test | ROOT]
`version` in python/pyproject.toml must equal `version` in the root Cargo.toml.
"""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def check(cargo: str, pyproject: str) -> list[str]:
    """Return the faults of the two manifest texts."""
    crate = tomllib.loads(cargo).get("package", {}).get("version")
    python = tomllib.loads(pyproject).get("project", {}).get("version")
    if crate is None:
        return ["Cargo.toml has no package version"]
    if python != crate:
        return [f"python/pyproject.toml version {python} differs from Cargo.toml version {crate}"]
    return []


def self_test() -> list[str]:
    """Return the faults of the self-test: equal versions pass, other pairs fail."""
    cargo = '[package]\nversion = "1.2.3"\n'
    errors = []
    if check(cargo, '[project]\nversion = "1.2.3"\n'):
        errors.append("self-test: equal versions were rejected")
    errors.extend(
        f"self-test: {bad!r} was not detected"
        for bad in ('[project]\nversion = "1.2.4"\n', "[project]\n")
        if not check(cargo, bad)
    )
    return errors


def main() -> int:
    """Check the tree at ROOT, or run the self-test with --self-test."""
    args = sys.argv[1:]
    if args == ["--self-test"]:
        faults = self_test()
    else:
        root = Path(args[0]) if args else ROOT
        faults = check(
            (root / "Cargo.toml").read_text(encoding="utf-8"),
            (root / "python" / "pyproject.toml").read_text(encoding="utf-8"),
        )
    for fault in faults:
        print(f"gate: ERROR: version: {fault}", file=sys.stderr)
    if not faults:
        print("version: the Python package has the version of the crate")
    return 1 if faults else 0


if __name__ == "__main__":
    raise SystemExit(main())
