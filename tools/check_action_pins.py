"""Gate check: action pins of the workflow files (standard library only, no network).

Run: python3 -I tools/check_action_pins.py [--self-test | WORKFLOW_DIR]
Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not exist
(aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b), or when a `uses: owner/repo@<ref>` line has a
ref that is not 40 lowercase hexadecimal characters.
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([^\s#]+)")
REF = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_./-]+)?@(.+)$")
SHA = re.compile(r"^[0-9a-f]{40}$")


def problems(name: str, text: str) -> list[str]:
    """Return 'file:line: message' strings for the bad pins in one workflow text."""
    found: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            found.append(
                f"{name}:{number}: pins pypa/gh-action-pypi-publish to {BAD_PYPI_PIN}, "
                "which does not exist"
            )
        match = USES.match(line)
        if not match:
            continue
        ref = REF.match(match.group(1))
        if ref is None:
            continue
        sha = ref.group(1)
        if not SHA.match(sha):
            found.append(f"{name}:{number}: action ref is not a 40-character lowercase sha: {sha}")
    return found


def self_test() -> int:
    """Run the three self-test cases: correct file, bad pin, short sha."""
    good = (
        "steps:\n"
        "  - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 "
        "# v1.14.3\n"
    )
    bad_pin = (
        "  - uses: pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b "
        "# v1.14.3\n"
    )
    short = "  - uses: actions/checkout@3d3c42e5 # v7\n"
    cases = [
        ("correct file", good, 0),
        ("bad pin", bad_pin, 1),
        ("short sha", short, 1),
    ]
    for label, text, expected in cases:
        got = len(problems("case.yml", text))
        if got != expected:
            print(
                f"check_action_pins: self-test '{label}': expected {expected} problem(s), "
                f"got {got}",
                file=sys.stderr,
            )
            return 1
    print("check_action_pins: self-test passed")
    return 0


def main(argv: list[str]) -> int:
    """Check every workflow file in the given folder, or run the self-test."""
    if "--self-test" in argv:
        return self_test()
    args = [a for a in argv if not a.startswith("--")]
    root = Path(args[0]) if args else Path(".github/workflows")
    all_problems: list[str] = []
    for path in sorted(root.glob("*.yml")):
        all_problems.extend(problems(str(path), path.read_text(encoding="utf-8")))
    for item in all_problems:
        print(f"gate: ERROR: {item}", file=sys.stderr)
    if all_problems:
        return 1
    print("action pins: every workflow pin is a 40-character sha, no known-bad pin")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
