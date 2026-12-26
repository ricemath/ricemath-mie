#!/usr/bin/env python3
"""Standard-library check: every `cross test` step of the job `emulated` in
.github/workflows/release-ci.yml has the settings file (CROSS_CONFIG), the QEMU
handler step comes first, and .github/cross.toml has a table for each matrix target
with runner = "native" for s390x and powerpc64le (the two targets where QEMU 5.1.0 is wrong).
Usage: check_cross_settings.py [--self-test] [workflow] [config]
"""
import re
import sys

WORKFLOW = ".github/workflows/release-ci.yml"
CONFIG = ".github/cross.toml"
NATIVE = ("s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu")


def job_lines(text, job):
    lines = text.splitlines()
    start = None
    for i, line in enumerate(lines):
        if line == f"  {job}:":
            start = i
            break
    if start is None:
        raise SystemExit(f"job {job} not found")
    end = len(lines)
    for j in range(start + 1, len(lines)):
        if re.match(r"^  \S", lines[j]):
            end = j
            break
    return lines[start:end]


def steps(lines):
    out, cur = [], None
    for line in lines:
        if re.match(r"^      - ", line):
            cur = [line]
            out.append(cur)
        elif cur is not None:
            cur.append(line)
    return out


def matrix_targets(lines):
    targets, on = [], False
    for line in lines:
        stripped = line.strip()
        if stripped == "target:":
            on = True
        elif on and stripped.startswith("- "):
            targets.append(stripped[2:].strip())
        elif on and stripped:
            on = False
    return targets


def check(workflow_text, config_text):
    errors = []
    lines = job_lines(workflow_text, "emulated")
    job_env = any(re.match(r"^      CROSS_CONFIG:\s*\$\{\{\s*github\.workspace\s*\}\}/\.github/cross\.toml\s*$", l)
                  for l in lines)
    qemu_index = None
    first_cross = None
    for n, step in enumerate(steps(lines)):
        text = "\n".join(step)
        if "tonistiigi/binfmt" in text and qemu_index is None:
            qemu_index = n
        if re.search(r"\bcross test\b", text):
            if first_cross is None:
                first_cross = n
            step_env = "CROSS_CONFIG:" in text
            if not job_env and not step_env:
                errors.append(f"cross test step {n} has no CROSS_CONFIG")
    if first_cross is not None and (qemu_index is None or qemu_index > first_cross):
        errors.append("the QEMU handler step (tonistiigi/binfmt) does not come before the first cross test")
    targets = matrix_targets(lines)
    if not targets:
        errors.append("no matrix targets found in job emulated")
    tables = {}
    current = None
    for line in config_text.splitlines():
        m = re.match(r"^\[target\.([^\]]+)\]\s*$", line)
        if m:
            current = m.group(1)
            tables[current] = None
        elif current is not None and re.match(r"^\s*runner\s*=", line):
            tables[current] = re.search(r'"([^"]*)"', line).group(1)
    for t in targets:
        if t not in tables:
            errors.append(f"target {t} has no table in {CONFIG}")
        elif t in NATIVE and tables[t] != "native":
            errors.append(f"target {t} has no native runner in {CONFIG}")
    return errors


def self_test():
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
    env_line = "    env:\n      CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml\n    strategy:"
    good = old.replace("    strategy:", env_line)
    native = '[target.s390x-unknown-linux-gnu]\nrunner = "native"\n[target.powerpc64le-unknown-linux-gnu]\nrunner = "native"\n'
    # The old text (no settings) must fail.
    assert check(old, native) == ["cross test step 1 has no CROSS_CONFIG"], check(old, native)
    # The new text with the settings passes.
    assert check(good, native) == [], check(good, native)
    # A table without the native runner fails.
    bad_cfg = native.replace('runner = "native"', 'runner = "qemu"', 1)
    assert check(good, bad_cfg) == ["target s390x-unknown-linux-gnu has no native runner in .github/cross.toml"], check(good, bad_cfg)
    # QEMU handler after the first cross test fails.
    late = good.replace("      - name: Install QEMU handlers and cross\n        run: docker run tonistiigi/binfmt --install all\n      - run: cross test --release\n",
                        "      - run: cross test --release\n      - name: Install QEMU handlers and cross\n        run: docker run tonistiigi/binfmt --install all\n")
    assert any("QEMU" in e for e in check(late, native)), check(late, native)
    print("self-test ok")


def main(argv):
    if "--self-test" in argv:
        self_test()
        return 0
    args = [a for a in argv if not a.startswith("--")]
    wf = args[0] if args else WORKFLOW
    cfg = args[1] if len(args) > 1 else CONFIG
    with open(wf, encoding="utf-8") as f:
        wtext = f.read()
    with open(cfg, encoding="utf-8") as f:
        ctext = f.read()
    errors = check(wtext, ctext)
    for e in errors:
        print(f"check_cross_settings: {e}", file=sys.stderr)
    if errors:
        return 1
    print("cross settings: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
