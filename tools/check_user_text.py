"""Check that the text a user reads has no words from the work on the library.

Standard library only. Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "MIE-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "MIE-".

Scanned: README.md, CHANGELOG.md, */README.md (one folder deep), docs/*.md, docs/pages/,
docs/guide/, docs/validation/ (text files), the citation fields of spec/*.yaml (source, via,
read, locator, note; the key row: is not scanned) and the doc comments (/// and //!) of src/.

Not scanned: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/,
docs/sources/. Work notes in docs/*.md that no page links to are listed in WORK_NOTES, each with
a reason, and are not scanned.

Usage: python3 -I tools/check_user_text.py [--self-test]
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to, each with its reason. Empty: the scan of every
# docs/*.md file finds no words of the work, so no file needs an exemption.
WORK_NOTES: dict[str, str] = {}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bMIE(?:-[A-Z0-9]+){3,}\b")
ROW_BEFORE_MIE = re.compile(r"(?:\bRow|\btask) MIE-[A-Z0-9-]*")
CITATION = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")


def problems(line: str) -> list[str]:
    """Return the reasons why a line of user text has words of the work."""
    found = []
    if PLAN_ROW.search(line):
        found.append("'plan row' is a word of the work, not of the user")
    if TASK_NAME.search(line):
        found.append("a task name is not for the user")
    if ROW_BEFORE_MIE.search(line):
        found.append("'Row' or 'task' before a task name")
    return found


def check_lines(lines: list[str], name: str, *, skip_fences: bool = False) -> list[str]:
    """Check each line; with skip_fences, lines inside a Markdown code block are not checked."""
    bad = []
    in_fence = False
    for number, line in enumerate(lines, 1):
        if skip_fences:
            if line.lstrip().startswith("```"):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
        bad.extend(f"{name}:{number}: {reason}" for reason in problems(line))
    return bad


def read_lines(path: Path) -> list[str]:
    """Read a text file as lines, replacing undecodable bytes."""
    return path.read_text(encoding="utf-8", errors="replace").splitlines()


def rel(path: Path) -> str:
    """Return the path relative to the repository root, with forward slashes."""
    return path.relative_to(ROOT).as_posix()


def files_to_scan() -> list[Path]:
    """Return the user-facing text files, sorted, without the excluded work notes."""
    paths = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    paths += ROOT.glob("*/README.md")
    for pattern in ("docs/*.md", "docs/pages/**/*", "docs/guide/**/*", "docs/validation/**/*"):
        paths += ROOT.glob(pattern)
    seen: set[str] = set()
    result = []
    for path in sorted(paths):
        if not path.is_file():
            continue
        name = rel(path)
        if name in WORK_NOTES or name in seen:
            continue
        seen.add(name)
        result.append(path)
    return result


def scan_repository() -> list[str]:
    """Scan every user-facing file and return the problem lines."""
    bad: list[str] = []
    for path in files_to_scan():
        skip = path.suffix == ".md"
        bad += check_lines(read_lines(path), rel(path), skip_fences=skip)
    for path in sorted(ROOT.glob("spec/*.yaml")):
        lines = read_lines(path)
        cited = [text if CITATION.match(text) else "" for text in lines]
        bad += check_lines(cited, rel(path))
    for path in sorted((ROOT / "src").glob("**/*.rs")):
        docs = []
        for text in read_lines(path):
            stripped = text.strip()
            if stripped.startswith(("///", "//!")):
                docs.append(stripped[3:])
            else:
                docs.append("")
        bad += check_lines(docs, rel(path))
    return bad


def self_test() -> int:
    """Check the rules on known lines; return 0 when every case gives the expected result."""
    cases = [
        ("the pages say the plan row WAVE-4 here", True),
        ("see the plan rows of the work", True),
        ("the source is named by the Plan Row", True),
        ("source: MIE-FORWARD-BACK-AMPLITUDES-OPTICAL-THEOREM", True),
        ("Row MIE-LIDAR-RATIO is open", True),
        ("the task MIE-PAGES-SAY-WHAT-A-USER-CAN-DO is open", True),
        ("Name RM-ABC-DEF-OK is a COBOL name", False),
        ("Wiscombe, W. J. (1980), Improved Mie scattering algorithms; not read", False),
        ("the plan names the sources", False),
    ]
    for text, expect in cases:
        got = bool(problems(text))
        if got != expect:
            print(f"self-test: wrong result for {text!r}: got {got}")
            return 1
    fences = ["```", "the plan row WAVE-4 in code", "```", "plain text"]
    if check_lines(fences, "fence.md", skip_fences=True):
        print("self-test: a code block was not skipped")
        return 1
    if not check_lines(["plan row"], "x.md", skip_fences=True):
        print("self-test: a line outside a code block was not checked")
        return 1
    print(f"self-test: check_user_text OK ({len(cases) + 2} cases)")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test and then the scan; return the exit code."""
    if "--self-test" in argv:
        return self_test()
    if self_test() != 0:
        return 1
    bad = scan_repository()
    for line in bad:
        print(line)
    if bad:
        print(f"check_user_text: {len(bad)} line(s) with words of the work")
        return 1
    print("check_user_text: user text is clean")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
