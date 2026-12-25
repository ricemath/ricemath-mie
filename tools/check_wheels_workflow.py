"""Gate check of .github/workflows/wheels.yml (standard library only).

Run: python3 -I tools/check_wheels_workflow.py [--self-test]
The workflow must start on a tag py-v* (and workflow_dispatch), never on a tag v*. The job
publish needs every build job, runs only on a py-v tag, uses the environment pypi with the
pyrmathmie url, checks the version against the tag, and is the only job with id-token. Every
uses: line is pinned to a 40-hex commit with a version comment. No file under
.github/workflows/ may name a retired macOS runner (macos-13 or macos-14).
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORKFLOW = ROOT / ".github" / "workflows" / "wheels.yml"
WORKFLOW_DIR = ROOT / ".github" / "workflows"
RETIRED_RUNNER = re.compile(r"macos-1[34](?![0-9])")
PIN = re.compile(r"^[ \t]*(- )?uses: [^\s@]+@[0-9a-f]{40} # \S")
JOB = re.compile(r"^  [A-Za-z0-9_-]+:\s*$")
NEEDS = re.compile(r"^    needs:\s*\[(.*)\]\s*$", re.MULTILINE)


def split_jobs(lines: list[str], start: int) -> dict[str, str]:
    """Return the text of each job under the jobs: line at index start."""
    starts = [i for i in range(start + 1, len(lines)) if JOB.match(lines[i])]
    ends = [*starts[1:], len(lines)]
    return {
        lines[s].strip().rstrip(":"): "\n".join(lines[s:e])
        for s, e in zip(starts, ends, strict=True)
    }


def trigger_faults(lines: list[str]) -> list[str]:
    """Return the faults of the on: section."""
    top = [i for i, line in enumerate(lines) if line and not line.startswith((" ", "#"))]
    ends = [*top[1:], len(lines)]
    sections = {
        lines[s].split(":", 1)[0]: "\n".join(lines[s + 1 : e])
        for s, e in zip(top, ends, strict=True)
    }
    trigger = sections.get("on", "")
    faults = []
    if re.search(r'^    tags: \["py-v\*"\]\s*$', trigger, re.MULTILINE) is None:
        faults.append('trigger must be tags: ["py-v*"]')
    if re.search(r"^  workflow_dispatch:", trigger, re.MULTILINE) is None:
        faults.append("workflow_dispatch trigger is missing")
    if re.search(r"(?<![\w-])v\*", trigger) is not None:
        faults.append("a v* tag trigger is still present")
    return faults


def is_extra(body: str) -> bool:
    """Return True when every artifact of a job is named extra- (the job publish skips it)."""
    names = re.findall(r"^\s+name: (.+?)\s*$", body, re.MULTILINE)
    artifacts = [n for n in names if n.startswith(("wheels-", "extra-"))]
    return bool(artifacts) and all(n.startswith("extra-") for n in artifacts)


def publish_faults(publish: str) -> list[str]:
    """Return the faults of the publish job text."""
    faults = []
    checks = [
        ("startsWith(github.ref, 'refs/tags/py-v')", "publish must run only on a py-v tag"),
        ("url: https://pypi.org/p/pyrmathmie", "publish environment url must name pyrmathmie"),
        ("pattern: wheels-*", "publish must download the artifacts wheels-*"),
        ("pypa/gh-action-pypi-publish@", "publish must use pypa/gh-action-pypi-publish"),
        ("packages-dir: dist", "publish must use packages-dir: dist"),
        ("pyrmathmie-*", "publish must check that every file in dist starts with pyrmathmie-"),
        ("python/pyproject.toml", "publish must check the version of python/pyproject.toml"),
        ("py-v", "publish must compare the version with the py-v tag"),
    ]
    faults.extend(message for needle, message in checks if needle not in publish)
    if re.search(r"^      name: pypi\s*$", publish, re.MULTILINE) is None:
        faults.append("publish environment must be pypi")
    if re.search(r"^      id-token: write\s*$", publish, re.MULTILINE) is None:
        faults.append("publish must have id-token: write")
    return faults


def check(text: str) -> list[str]:
    """Return every fault of the workflow text."""
    lines = text.splitlines()
    if "jobs:" not in lines:
        return ["no jobs: section"]
    faults = trigger_faults(lines)
    jobs_at = lines.index("jobs:")
    jobs = split_jobs(lines, jobs_at)
    extra = [name for name, body in jobs.items() if is_extra(body)]
    build = [name for name in jobs if name != "publish" and name not in extra]
    faults.extend(
        f"job {name} is missing" for name in ("sdist", "freethreaded") if name not in jobs
    )
    faults.extend(
        f"job {name} must upload artifacts named extra-"
        for name in ("sdist", "freethreaded")
        if name in jobs and name not in extra
    )
    if "publish" not in jobs:
        return [*faults, "job publish is missing"]
    if not build:
        faults.append("no build job")
    needs = NEEDS.search(jobs["publish"])
    named = [n.strip() for n in needs.group(1).split(",")] if needs else []
    if any(name not in named for name in build):
        faults.append("publish must need every build job")
    faults.extend(publish_faults(jobs["publish"]))
    faults.extend(
        f"job {name} must not have id-token"
        for name, body in jobs.items()
        if name != "publish" and "id-token" in body
    )
    if "id-token" in "\n".join(lines[:jobs_at]):
        faults.append("top-level permissions must not have id-token")
    faults.extend(
        f"action is not pinned by a 40-hex commit with a version comment: {line.strip()}"
        for line in lines
        if re.match(r"^\s*(- )?uses:", line) and not PIN.match(line)
    )
    return faults


def runner_faults(name: str, text: str) -> list[str]:
    """Return one fault for each line of a workflow file that names a retired macOS runner."""
    return [
        f"{name}: line {number}: GitHub retired this macOS runner: {match.group(0)}"
        for number, line in enumerate(text.splitlines(), 1)
        for match in RETIRED_RUNNER.finditer(line)
    ]


def self_test(text: str) -> list[str]:
    """Return the faults of the self-test: the real file passes, each broken copy fails."""
    errors = [f"real workflow: {f}" for f in check(text)]
    start = text.index("\n  publish:")
    broken = {
        "missing publish job": text[:start] + "\n",
        "unpinned action": text.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1",
            "actions/checkout@v4",
            1,
        ),
        "v* tag trigger": text.replace('tags: ["py-v*"]', 'tags: ["py-v*", "v*"]', 1),
        "id-token on build job": text.replace(
            "jobs:\n  wheels:", "jobs:\n  wheels:\n    permissions:\n      id-token: write", 1
        ),
        "no version check": text.replace("python/pyproject.toml", "x.toml"),
        "sdist artifact named wheels-": text.replace("name: extra-sdist", "name: wheels-sdist", 1),
        "freethreaded job missing": text.replace("\n  freethreaded:", "\n  freethreadedx:", 1),
        "publish without needs": text.replace("needs: [wheels]", "needs: []", 1),
    }
    errors.extend(
        f"self-test: {name} was not detected" for name, bad in broken.items() if not check(bad)
    )
    for current, retired in (("macos-15-intel", "macos-13"), ("macos-15", "macos-14")):
        old = f"os: {current},"
        if old not in text:
            errors.append(f"self-test: runner {current} not found in the workflow")
        elif not runner_faults("wheels.yml", text.replace(old, f"os: {retired},", 1)):
            errors.append(f"self-test: retired runner {retired} was not detected")
    errors.extend(f"real workflow: {f}" for f in runner_faults("wheels.yml", text))
    return errors


def main() -> int:
    """Run the check, or the self-test with --self-test."""
    text = WORKFLOW.read_text(encoding="utf-8")
    faults = self_test(text) if "--self-test" in sys.argv else check(text)
    if "--self-test" not in sys.argv:
        for path in sorted(WORKFLOW_DIR.glob("*.y*ml")):
            faults.extend(runner_faults(path.name, path.read_text(encoding="utf-8")))
    for fault in faults:
        print(f"gate: ERROR: wheels.yml: {fault}", file=sys.stderr)
    if not faults:
        print("wheels.yml: publish job, py-v tags, trusted publishing, pins, existing runners")
    return 1 if faults else 0


if __name__ == "__main__":
    raise SystemExit(main())
