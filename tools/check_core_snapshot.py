#!/usr/bin/env python3
"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT names one file. The check fails for a missing file, an
extra file, a changed file and a link. The standard library only.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "vendor", "generated", "num-core")


def check(folder):
    """Return the list of problems of the folder."""
    problems = []
    snapshot = os.path.join(folder, "SNAPSHOT")
    if os.path.islink(snapshot) or not os.path.isfile(snapshot):
        return [f"SNAPSHOT: missing or a link in {folder}"]
    expected = {}
    with open(snapshot, encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                sha, rel = parts[1].split(" ")[0], parts[2]
                expected[rel] = sha
    actual = set()
    for here, dirs, files in os.walk(folder):
        for name in dirs + files:
            path = os.path.join(here, name)
            if os.path.islink(path):
                problems.append(f"{os.path.relpath(path, folder)}: is a link")
        for name in files:
            path = os.path.join(here, name)
            if not os.path.islink(path):
                actual.add(os.path.relpath(path, folder).replace(os.sep, "/"))
    actual.discard("SNAPSHOT")
    for rel in sorted(expected):
        path = os.path.join(folder, rel)
        if rel not in actual:
            if not os.path.islink(path):
                problems.append(f"{rel}: missing")
            continue
        with open(path, "rb") as handle:
            if hashlib.sha256(handle.read()).hexdigest() != expected[rel]:
                problems.append(f"{rel}: changed")
    for rel in sorted(actual - set(expected)):
        problems.append(f"{rel}: extra file")
    return problems


def report(folder):
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    return 1 if problems else 0


def self_test():
    base = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "target", "core-snapshot-test")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(base)
    cases = ("changed", "missing", "extra", "link")
    for case in cases:
        copy = os.path.join(base, case)
        shutil.copytree(DEFAULT, copy)
        if check(copy):
            print(f"self-test: the copy is not clean before the {case} case", file=sys.stderr)
            return 1
        target = os.path.join(copy, "src", "lib.rs")
        if case == "changed":
            with open(target, "ab") as handle:
                handle.write(b" ")
        elif case == "missing":
            os.remove(target)
        elif case == "extra":
            with open(os.path.join(copy, "src", "extra.rs"), "w", encoding="utf-8") as handle:
                handle.write("\n")
        else:
            os.remove(target)
            os.symlink(os.path.join(copy, "src", "dual.rs"), target)
        problems = check(copy)
        if not any("lib.rs" in p or "extra.rs" in p for p in problems):
            print(f"self-test: the {case} case was not found", file=sys.stderr)
            return 1
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot: self-test ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    return report(folder)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
