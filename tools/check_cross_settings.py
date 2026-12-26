"""Check the cross settings of the emulated CI job.

Standard-library check. Every `cross test` step of the job `emulated` in
.github/workflows/release-ci.yml must have the settings file (CROSS_CONFIG).
The QEMU handler step must come before the first `cross test`. The file
.github/cross.toml must have a table for each matrix target, with
runner = "native" for s390x and powerpc64le (the two targets where QEMU 5.1.0
calculates wrongly).

Usage: check_cross_settings.py [--self-test] [workflow] [config]
"""

import re
import sys
from pathlib import Path

WORKFLOW = ".github/workflows/release-ci.yml"
CONFIG = ".github/cross.toml"
NATIVE = ("s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu")
ENV_LINE = re.compile(
    r"^      CROSS_CONFIG:\s*\$\{\{\s*github\.workspace\s*\}\}/\.github/cross\.toml\s*$"
)
TABLE = re.compile(r"^\[target\.([^\]]+)\]\s*$")
RUNNER = re.compile(r'^\s*runner\s*=\s*"([^"]*)"')


def job_lines(text: str, job: str) -> list[str]:
    """Return the lines of one job of a workflow."""
    lines = text.splitlines()
    start = None
    for i, line in enumerate(lines):
        if line == f"  {job}:":
            start = i
            break
    if start is None:
        msg = f"job {job} not found"
        raise SystemExit(msg)
    end = len(lines)
    for j in range(start + 1, len(lines)):
        if re.match(r"^  \S", lines[j]):
            end = j
            break
    return lines[start:end]


def steps(lines: list[str]) -> list[list[str]]:
    """Split the lines of a job into steps."""
    out: list[list[str]] = []
    cur: list[str] | None = None
    for line in lines:
        if re.match(r"^      - ", line):
            cur = [line]
            out.append(cur)
        elif cur is not None:
            cur.append(line)
    return out


def matrix_targets(lines: list[str]) -> list[str]:
    """Return the values of the matrix key target."""
    targets: list[str] = []
    on = False
    for line in lines:
        stripped = line.strip()
        if stripped == "target:":
            on = True
        elif on and stripped.startswith("- "):
            targets.append(stripped[2:].strip())
        elif on and stripped:
            on = False
    return targets


def step_errors(lines: list[str]) -> list[str]:
    """Return the settings and QEMU-order errors for the steps of the job."""
    errors: list[str] = []
    job_env = any(ENV_LINE.match(line) for line in lines)
    qemu_index = None
    first_cross = None
    for n, step in enumerate(steps(lines)):
        text = "\n".join(step)
        if "tonistiigi/binfmt" in text and qemu_index is None:
            qemu_index = n
        if re.search(r"\bcross test\b", text):
            if first_cross is None:
                first_cross = n
            if not job_env and "CROSS_CONFIG:" not in text:
                errors.append(f"cross test step {n} has no CROSS_CONFIG")
    if first_cross is not None and (qemu_index is None or qemu_index > first_cross):
        errors.append(
            "the QEMU handler step (tonistiigi/binfmt) does not come before the first cross test"
        )
    return errors


def config_tables(config_text: str) -> dict[str, str | None]:
    """Map each [target.X] table name to its runner value (or None)."""
    tables: dict[str, str | None] = {}
    current = None
    for line in config_text.splitlines():
        table = TABLE.match(line)
        runner = RUNNER.match(line)
        if table:
            current = table.group(1)
            tables[current] = None
        elif current is not None and runner:
            tables[current] = runner.group(1)
    return tables


def runner_errors(targets: list[str], tables: dict[str, str | None]) -> list[str]:
    """Return the errors of the cross table for each target."""
    errors: list[str] = []
    for t in targets:
        if t not in tables:
            errors.append(f"target {t} has no table in {CONFIG}")
        elif t in NATIVE and tables[t] != "native":
            errors.append(f"target {t} has no native runner in {CONFIG}")
    return errors


def check(workflow_text: str, config_text: str) -> list[str]:
    """Return all errors of a workflow and its cross settings file."""
    lines = job_lines(workflow_text, "emulated")
    targets = matrix_targets(lines)
    errors = step_errors(lines)
    if not targets:
        errors.append("no matrix targets found in job emulated")
    errors += runner_errors(targets, config_tables(config_text))
    return errors


def self_test() -> None:
    """Prove the check fails on the old text and passes on the new one."""
    old = """name: r
jobs:
  emulated:
    name: emulated ${{ matrix.target }}
    runs-on: ubuntu-24.04
    strategy:
      matrix:
        target:
          - s390x-unknown-linux-gnu
          - powerpc64le-unknown-linux-gnu
    steps:
      - name: Install QEMU handlers and cross
        run: docker run tonistiigi/binfmt --install all
      - run: cross test --release
"""
    env_line = (
        "    env:\n      CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml\n    strategy:"
    )
    good = old.replace("    strategy:", env_line)
    native = (
        '[target.s390x-unknown-linux-gnu]\nrunner = "native"\n'
        '[target.powerpc64le-unknown-linux-gnu]\nrunner = "native"\n'
    )
    # The old text (no settings) must fail.
    assert check(old, native) == ["cross test step 1 has no CROSS_CONFIG"], check(old, native)
    # The new text with the settings passes.
    assert check(good, native) == [], check(good, native)
    # A table without the native runner fails.
    bad_cfg = native.replace('runner = "native"', 'runner = "qemu"', 1)
    expected = ["target s390x-unknown-linux-gnu has no native runner in .github/cross.toml"]
    assert check(good, bad_cfg) == expected, check(good, bad_cfg)
    # QEMU handler after the first cross test fails.
    late_old = (
        "      - name: Install QEMU handlers and cross\n"
        "        run: docker run tonistiigi/binfmt --install all\n"
        "      - run: cross test --release\n"
    )
    late_new = (
        "      - run: cross test --release\n"
        "      - name: Install QEMU handlers and cross\n"
        "        run: docker run tonistiigi/binfmt --install all\n"
    )
    late = good.replace(late_old, late_new)
    assert any("QEMU" in e for e in check(late, native)), check(late, native)
    print("self-test ok")


def main(argv: list[str]) -> int:
    """Run the check on the files named in the arguments."""
    if "--self-test" in argv:
        self_test()
        return 0
    args = [a for a in argv if not a.startswith("--")]
    wf = args[0] if args else WORKFLOW
    cfg = args[1] if len(args) > 1 else CONFIG
    errors = check(Path(wf).read_text(encoding="utf-8"), Path(cfg).read_text(encoding="utf-8"))
    for e in errors:
        print(f"check_cross_settings: {e}", file=sys.stderr)
    if errors:
        return 1
    print("cross settings: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
