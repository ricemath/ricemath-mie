#!/usr/bin/env python3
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
import glob
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

# Work notes in docs/*.md that no page links to, each with its reason. Empty: the scan of every
# docs/*.md file finds no words of the work, so no file needs an exemption.
WORK_NOTES = {}

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bMIE(?:-[A-Z0-9]+){3,}\b")
ROW_BEFORE_MIE = re.compile(r"(?:\bRow|\btask) MIE-[A-Z0-9-]*")
CITATION = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")


def problems(line):
    found = []
    if PLAN_ROW.search(line):
        found.append("'plan row' is a word of the work, not of the user")
    if TASK_NAME.search(line):
        found.append("a task name is not for the user")
    if ROW_BEFORE_MIE.search(line):
        found.append("'Row' or 'task' before a task name")
    return found


def check_lines(lines, name, skip_fences=False):
    bad = []
    in_fence = False
    for number, line in enumerate(lines, 1):
        if skip_fences:
            if line.lstrip().startswith("```"):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
        for reason in problems(line):
            bad.append("%s:%d: %s" % (name, number, reason))
    return bad


def read_lines(path):
    with open(path, encoding="utf-8", errors="replace") as handle:
        return handle.read().splitlines()


def rel(path):
    return os.path.relpath(path, ROOT).replace(os.sep, "/")


def files_to_scan():
    paths = [os.path.join(ROOT, "README.md"), os.path.join(ROOT, "CHANGELOG.md")]
    paths += glob.glob(os.path.join(ROOT, "*", "README.md"))
    for pattern in ("docs/*.md", "docs/pages/**/*", "docs/guide/**/*", "docs/validation/**/*"):
        paths += glob.glob(os.path.join(ROOT, pattern), recursive=True)
    seen = set()
    for path in sorted(paths):
        if not os.path.isfile(path):
            continue
        name = rel(path)
        if name in WORK_NOTES or name in seen:
            continue
        seen.add(name)
        yield path


def scan_repository():
    bad = []
    for path in files_to_scan():
        skip = path.endswith(".md")
        bad += check_lines(read_lines(path), rel(path), skip_fences=skip)
    for path in sorted(glob.glob(os.path.join(ROOT, "spec", "*.yaml"))):
        lines = read_lines(path)
        cited = [text if CITATION.match(text) else "" for text in lines]
        bad += check_lines(cited, rel(path))
    for path in sorted(glob.glob(os.path.join(ROOT, "src", "**", "*.rs"), recursive=True)):
        docs = [text.strip()[3:] if text.strip().startswith("///") or text.strip().startswith("//!")
                else "" for text in read_lines(path)]
        bad += check_lines(docs, rel(path))
    return bad


def self_test():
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
            print("self-test: wrong result for %r: got %s" % (text, got))
            return 1
    fences = ["```", "the plan row WAVE-4 in code", "```", "plain text"]
    if check_lines(fences, "fence.md", skip_fences=True):
        print("self-test: a code block was not skipped")
        return 1
    if not check_lines(["plan row"], "x.md", skip_fences=True):
        print("self-test: a line outside a code block was not checked")
        return 1
    print("self-test: check_user_text OK (%d cases)" % (len(cases) + 2))
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    if self_test() != 0:
        return 1
    bad = scan_repository()
    for line in bad:
        print(line)
    if bad:
        print("check_user_text: %d line(s) with words of the work" % len(bad))
        return 1
    print("check_user_text: user text is clean")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
