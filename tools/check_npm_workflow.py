"""Gate check of .github/workflows/npm.yml (standard library only).

Run: python3 -I tools/check_npm_workflow.py [--self-test] [FILE]
The workflow starts on a tag npm-v* and on workflow_dispatch. A tag run checks the tag against
the version of wasm/js/package.json. Every npm publish without --dry-run runs only on a tag
npm-v*, in a job with environment npm. A manual run runs npm publish --dry-run. Every uses:
line is pinned to a 40-hex commit. Each fault is printed with its file and line.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORKFLOW = ROOT / ".github" / "workflows" / "npm.yml"
USES = re.compile(r"^\s*(?:-\s+)?uses:")
PIN = re.compile(r"^\s*(?:-\s+)?uses:\s+\S+@[0-9a-f]{40}\s+# \S")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")
ENV_NPM = re.compile(r"^    environment: npm\s*$", re.MULTILINE)
TAG_PATTERN = re.compile(r'^    tags: \["npm-v\*"\]\s*$', re.MULTILINE)
TAG_CHECK = re.compile(r"npm-v\$\{version\}")
DRY_RUN = "npm publish --dry-run --access public"
NPM_VERSION = re.compile(r"npm@11\.\d+\.\d+")


def trigger_text(lines: list[str]) -> str:
    """Return the on: section of the workflow."""
    out = []
    inside = False
    for line in lines:
        if line.startswith("on:"):
            inside = True
            continue
        if inside and line and not line.startswith((" ", "#")):
            break
        if inside:
            out.append(line)
    return "\n".join(out)


def job_spans(lines: list[str]) -> dict[str, tuple[int, int]]:
    """Return the first and last line index (exclusive) of each job."""
    starts = []
    in_jobs = False
    for i, line in enumerate(lines):
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith(" "):
            in_jobs = False
        if in_jobs and JOB.match(line):
            starts.append((JOB.match(line).group(1), i))
    ends = [s for _, s in starts[1:]] + [len(lines)]
    return {name: (s, e) for (name, s), e in zip(starts, ends, strict=True)}


TRIGGER_MESSAGES = (
    (lambda t: TAG_PATTERN.search(t) is None, 'tag pattern must be tags: ["npm-v*"]'),
    (lambda t: re.search(r"(?<![\w-])v\*", t) is not None,
     "a v* tag trigger is present; only npm-v* is allowed"),
    (lambda t: re.search(r"^  workflow_dispatch:", t, re.MULTILINE) is None,
     "workflow_dispatch trigger is missing"),
)


def trigger_faults(lines: list[str]) -> list[tuple[int, str]]:
    """Return faults of the on: section."""
    trigger = trigger_text(lines)
    return [(1, message) for bad, message in TRIGGER_MESSAGES if bad(trigger)]


def text_faults(text: str) -> list[tuple[int, str]]:
    """Return faults that are checked on the whole text."""
    faults: list[tuple[int, str]] = []
    if TAG_CHECK.search(text) is None:
        faults.append((1, ("tag/version check is missing: the tag must equal npm-v plus "
                           "the package.json version")))
    if DRY_RUN not in text:
        faults.append((1, f"manual run must run `{DRY_RUN}`"))
    if NPM_VERSION.search(text) is None:
        faults.append((1, "npm must be installed as an exact 11.x.y version"))
    return faults


def pin_faults(lines: list[str]) -> list[tuple[int, str]]:
    """Return faults of action pins."""
    return [(i + 1, "action is not pinned by a 40-character commit sha with a version comment")
            for i, line in enumerate(lines) if USES.match(line) and PIN.match(line) is None]


def publish_faults(lines: list[str]) -> list[tuple[int, str]]:
    """Return faults of each npm publish line that is not a dry run."""
    faults: list[tuple[int, str]] = []
    spans = job_spans(lines)
    for i, line in enumerate(lines):
        if not PUBLISH.search(line) or "--dry-run" in line:
            continue
        start, end = next((s, e) for s, e in spans.values() if s <= i < e)
        job_lines = lines[start:end]
        if_line = next((x for x in job_lines if x.startswith("    if:")), "")
        step_start = max(k for k in range(start, i + 1) if lines[k].startswith("      - "))
        guard = if_line + "\n" + "\n".join(lines[step_start:i])
        if "github.ref_type == 'tag'" not in guard or "npm-v" not in guard:
            faults.append((i + 1, ("npm publish without --dry-run can run on workflow_dispatch; "
                                   "it needs a tag npm-v* guard")))
        if ENV_NPM.search("\n".join(job_lines)) is None:
            faults.append((i + 1, "npm publish has no environment: npm in its job"))
    return faults


def check(text: str) -> list[tuple[int, str]]:
    """Return (line number, message) for each fault of the workflow text."""
    lines = text.splitlines()
    return (trigger_faults(lines) + text_faults(text) + pin_faults(lines)
            + publish_faults(lines))


def report(path: Path, text: str) -> int:
    """Print each fault with its file and line; return the exit status."""
    faults = check(text)
    for number, message in faults:
        print(f"{path}:{number}: npm workflow: {message}", file=sys.stderr)
    return 1 if faults else 0


GOOD = """name: npm

on:
  push:
    tags: ["npm-v*"]
  workflow_dispatch:

permissions:
  contents: read

jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm install -g npm@11.5.1
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        working-directory: wasm/js
        run: |
          version=$(node -p "require('./package.json').version")
          if [ "${GITHUB_REF_NAME}" != "npm-v${version}" ]; then exit 1; fi
      - name: Dry run of the publish (manual run)
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js

  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - run: npm install -g npm@11.5.1
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def self_test() -> int:
    """Check one good text and one bad text per rule; return the exit status."""
    cases = {
        "dispatch publish without dry run": (
            GOOD.replace("npm publish --dry-run --access public", "npm publish --access public"),
            "npm publish without --dry-run",
        ),
        "publish job without environment": (
            GOOD.replace("    environment: npm\n", ""),
            "has no environment: npm",
        ),
        "tag pattern not npm-v*": (
            GOOD.replace('tags: ["npm-v*"]', 'tags: ["v*"]'),
            "tag pattern must be",
        ),
        "tag/version check missing": (
            GOOD.replace('"npm-v${version}"', '"x"'),
            "tag/version check is missing",
        ),
        "action not pinned by sha": (
            GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                         "actions/checkout@v4"),
            "not pinned by a 40-character",
        ),
    }
    failed = 0
    good_faults = check(GOOD)
    if good_faults:
        print("self-test: good file reported faults:", good_faults, file=sys.stderr)
        failed += 1
    for name, (text, expected) in cases.items():
        found = check(text)
        if not any(expected in message for _, message in found):
            print(f"self-test: {name}: expected fault '{expected}', got {found}", file=sys.stderr)
            failed += 1
    if failed:
        return 1
    print("npm workflow self-test: ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow file named by argv (default npm.yml)."""
    if argv == ["--self-test"]:
        return self_test()
    path = Path(argv[0]) if argv else WORKFLOW
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        print(f"{path}: cannot read: {exc}", file=sys.stderr)
        return 1
    return report(path, text)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
