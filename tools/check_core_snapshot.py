"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT names one file. The check fails for a missing file, an
extra file, a changed file and a link. The standard library only.
"""

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_expected(snapshot: Path) -> dict[str, str]:
    """Return the path to sha256 map of the `file` lines."""
    expected: dict[str, str] = {}
    for line in snapshot.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            expected[parts[2]] = parts[1]
    return expected


def list_files(folder: Path) -> tuple[set[str], list[str]]:
    """Return the regular files below the folder and the problems of links."""
    files: set[str] = set()
    problems: list[str] = []
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            problems.append(f"{rel}: is a link")
        elif path.is_file():
            files.add(rel)
    files.discard("SNAPSHOT")
    return files, problems


def check(folder: Path) -> list[str]:
    """Return the list of problems of the folder."""
    snapshot = folder / "SNAPSHOT"
    if snapshot.is_symlink() or not snapshot.is_file():
        return [f"SNAPSHOT: missing or a link in {folder}"]
    expected = read_expected(snapshot)
    actual, problems = list_files(folder)
    for rel in sorted(expected):
        if rel in actual:
            digest = hashlib.sha256((folder / rel).read_bytes()).hexdigest()
            if digest != expected[rel]:
                problems.append(f"{rel}: changed")
        elif not (folder / rel).is_symlink():
            problems.append(f"{rel}: missing")
    problems.extend(f"{rel}: extra file" for rel in sorted(actual - set(expected)))
    return problems


def report(folder: Path) -> int:
    """Print the problems and return the exit code."""
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    return 1 if problems else 0


def damage(copy: Path, case: str) -> None:
    """Change a copy of the folder in one way."""
    target = copy / "src" / "lib.rs"
    if case == "changed":
        with target.open("ab") as handle:
            handle.write(b" ")
    elif case == "missing":
        target.unlink()
    elif case == "extra":
        (copy / "src" / "extra.rs").write_text("\n", encoding="utf-8")
    else:
        target.unlink()
        target.symlink_to(copy / "src" / "dual.rs")


def self_test() -> int:
    """Check that each kind of damage to a copy below target/ is found and named."""
    base = ROOT / "target" / "core-snapshot-test"
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    for case in ("changed", "missing", "extra", "link"):
        copy = base / case
        shutil.copytree(DEFAULT, copy)
        if check(copy):
            print(f"self-test: the copy is not clean ({case})", file=sys.stderr)
            return 1
        damage(copy, case)
        if not any("lib.rs" in p or "extra.rs" in p for p in check(copy)):
            print(f"self-test: the {case} case was not found", file=sys.stderr)
            return 1
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot: self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    return report(Path(argv[1]) if len(argv) > 1 else DEFAULT)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
