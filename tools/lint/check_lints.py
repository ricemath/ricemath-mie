"""Check lint standard v1: tables, attributes, baseline counts and ruff pairs.

Run from anywhere: python3 -I tools/lint/check_lints.py [--self-test]
"""

from __future__ import annotations

import asyncio
import io
import json
import locale
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SKIP_DIRS = {"target", ".git", "node_modules"}

RUST_TABLE = """\
[workspace.lints.rust]
rust_2018_idioms = { level = "deny", priority = -1 }
missing_docs = "deny"
missing_debug_implementations = "deny"
unreachable_pub = "deny"
trivial_casts = "deny"
trivial_numeric_casts = "deny"
unused_qualifications = "deny"
unsafe_op_in_unsafe_fn = "deny"
"""

CLIPPY_TABLE = """\
[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "deny", priority = -1 }
many_single_char_names = "allow"
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
cognitive_complexity = "deny"
dbg_macro = "deny"
expect_used = "deny"
float_cmp_const = "deny"
indexing_slicing = "deny"
lossy_float_literal = "deny"
multiple_unsafe_ops_per_block = "deny"
panic = "deny"
print_stderr = "deny"
print_stdout = "deny"
std_instead_of_core = "deny"
todo = "deny"
undocumented_unsafe_blocks = "deny"
unimplemented = "deny"
unreachable = "deny"
unwrap_used = "deny"
"""

CLIPPY_TOML = """\
cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
"""

RUFF_TOML = """\
line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001",\
 "INP001", "S101", "T201"]
"""

CLANG_TIDY = """\
Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,\
-bugprone-easily-swappable-parameters,-readability-identifier-length,\
-readability-magic-numbers,-readability-math-missing-parentheses,\
-readability-uppercase-literal-suffix,-cert-err33-c,\
-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
"""

CARGO_CONFIG = """\
[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
"""

TSCONFIG_OPTIONS = {
    "strict": True,
    "allowJs": True,
    "checkJs": True,
    "noEmit": True,
    "noUnusedLocals": True,
    "noUnusedParameters": True,
    "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True,
    "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True,
    "target": "es2022",
    "lib": ["es2022", "dom"],
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "types": [],
}

TEXT_FILES = {
    "tools/lint/clippy.toml": CLIPPY_TOML,
    "tools/lint/ruff.toml": RUFF_TOML,
    "tools/lint/clang-tidy.yaml": CLANG_TIDY,
    ".cargo/config.toml": CARGO_CONFIG,
}

BASELINE_HEADER = "# only shrinks; a new exception adds its line in the same change"
REASON_MARK = "reason " + '= "'
ALLOW_MARK = "all" + "ow("
NOQA_MARK = "#" + " noqa"
NEXTLINE_MARK = "NO" + "LINT" + "NEXTLINE"
PLAIN_MARK = "NO" + "LINT"
SUPPRESS_MARK = "cppcheck-" + "suppress"
LOWER_MARK = "//" + "nolint:"


def main(argv: list[str]) -> int:
    """Run the check, or the self-test when asked."""
    if "--self-test" in argv:
        return self_test()
    faults, total = check(ROOT)
    if faults:
        for fault in faults:
            print(f"check_lints: {fault}", file=sys.stderr)
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


def check(root: Path) -> tuple[list[str], int]:
    """Return faults (`path: message`) and the total baseline count."""
    faults: list[str] = []
    faults.extend(check_rust_tables(root))
    faults.extend(check_workspace_manifests(root))
    faults.extend(check_forbid(root))
    faults.extend(check_text_files(root))
    faults.extend(check_tsconfig(root))
    faults.extend(check_attributes(root))
    count_faults, total = check_baseline(root)
    faults.extend(count_faults)
    faults.extend(check_ruff_baseline(root))
    return faults, total


def check_rust_tables(root: Path) -> list[str]:
    """R1: the two workspace lint tables match the standard text."""
    path = root / "Cargo.toml"
    text = path.read_text(encoding="utf-8")
    faults: list[str] = []
    rust = extract_table(text, "[workspace.lints.rust]")
    clippy = extract_table(text, "[workspace.lints.clippy]")
    if rust != RUST_TABLE:
        faults.append("Cargo.toml: [workspace.lints.rust] differs from lint standard v1")
    if clippy != CLIPPY_TABLE:
        faults.append("Cargo.toml: [workspace.lints.clippy] differs from lint standard v1")
    return faults


def extract_table(text: str, header: str) -> str:
    """Return one TOML table, from its header through the line before the next table."""
    lines = text.splitlines()
    out: list[str] = []
    capturing = False
    for line in lines:
        if line.strip() == header:
            capturing = True
            out = [header]
            continue
        if capturing:
            if line.startswith("["):
                break
            out.append(line)
    while out and out[-1].strip() == "":
        out.pop()
    return "\n".join(out) + "\n"


def check_workspace_manifests(root: Path) -> list[str]:
    """R1: every Cargo.toml uses `[lints] workspace = true` and no `[lints.*]` table."""
    faults: list[str] = []
    for path in sorted(root.rglob("Cargo.toml")):
        if skip_path(path, root):
            continue
        rel = path.relative_to(root).as_posix()
        text = path.read_text(encoding="utf-8")
        if lints_star(text):
            faults.append(f"{rel}: has a [lints.*] table")
        if not lints_workspace_true(text):
            faults.append(f"{rel}: [lints] workspace = true is missing")
    return faults


def skip_path(path: Path, root: Path) -> bool:
    """Check whether a path sits under target, .git or node_modules."""
    rel = path.relative_to(root)
    return any(part in SKIP_DIRS for part in rel.parts)


def lints_star(text: str) -> bool:
    """Check whether a manifest has a `[lints.something]` table."""
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("[") and stripped.endswith("]"):
            name = stripped[1:-1].strip()
            if name.startswith("lints."):
                return True
    return False


def lints_workspace_true(text: str) -> bool:
    """Check whether a `[lints]` table sets `workspace = true`."""
    inside = False
    for line in text.splitlines():
        stripped = line.strip()
        if stripped == "[lints]":
            inside = True
            continue
        if inside and stripped.startswith("["):
            inside = False
        if inside and stripped.replace(" ", "") == "workspace=true":
            return True
    return False


FORBID_LINES = (
    '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]',
    '#![cfg_attr(feature = "simd", deny(unsafe_code))]',
)
UNSAFE_EXPECT = "exp" + "ect(unsafe_code"
SIMD_DECL = "\n".join(
    [
        '#[cfg(feature = "simd")]',
        "#[cfg_attr(",
        '    any(target_arch = "x86_64", target_arch = "aarch64"),',
        "    " + UNSAFE_EXPECT.removesuffix("unsafe_code"),
        "        unsafe_code,",
        '        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"',
        "    )",
        ")]",
        "mod simd;",
    ]
)



def check_forbid(root: Path) -> list[str]:
    """R1: src/lib.rs has the two unsafe lines and the one simd exception."""
    lib = root / "src" / "lib.rs"
    text = lib.read_text(encoding="utf-8")
    lines = text.splitlines()
    faults = [f"src/lib.rs: missing {line}" for line in FORBID_LINES if line not in lines]
    if "#![deny(unsafe_code)]" in lines:
        faults.append("src/lib.rs: plain #![deny(unsafe_code)] is not allowed")
    if SIMD_DECL not in text:
        faults.append("src/lib.rs: missing the cfg(feature = simd) unsafe exception on mod simd")
    for path in sorted((root / "src").rglob("*.rs")):
        count = len(re.findall(r"\bexpect\s*\(\s*unsafe_code\b", path.read_text(encoding="utf-8")))
        rel = path.relative_to(root).as_posix()
        if count and (rel != "src/lib.rs" or count != 1):
            faults.append(f"{rel}: unsafe_code exception is only allowed once, on mod simd")
    return faults


def normalized(text: str) -> list[str]:
    """Drop blank lines and whole-line comments."""
    kept: list[str] = []
    for line in text.splitlines():
        if not line.strip():
            continue
        if line.lstrip().startswith("#"):
            continue
        kept.append(line)
    return kept


def check_text_files(root: Path) -> list[str]:
    """R2: the lint config texts match, ignoring blank lines and comments."""
    faults: list[str] = []
    for rel, expected in TEXT_FILES.items():
        path = root / rel
        if not path.is_file():
            faults.append(f"{rel}: missing")
            continue
        got = normalized(path.read_text(encoding="utf-8"))
        want = normalized(expected)
        if got != want:
            faults.append(f"{rel}: text differs from lint standard v1")
    return faults


def check_tsconfig(root: Path) -> list[str]:
    """R2: tsconfig compilerOptions equal the standard object."""
    rel = "tools/lint/tsconfig.lint.json"
    path = root / rel
    if not path.is_file():
        return [f"{rel}: missing"]
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as err:
        return [f"{rel}: invalid json ({err})"]
    options = data.get("compilerOptions")
    if options != TSCONFIG_OPTIONS:
        return [f"{rel}: compilerOptions differ from lint standard v1"]
    return []


def walk_files(root: Path) -> list[Path]:
    """Every file under root, skipping build and vcs directories."""
    found: list[Path] = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [name for name in dirnames if name not in SKIP_DIRS]
        found.extend(Path(dirpath) / name for name in filenames)
    return found


def read_text(path: Path) -> str | None:
    """UTF-8 text, or None for a binary file."""
    data = path.read_bytes()
    if b"\0" in data:
        return None
    return data.decode("utf-8")


def check_attributes(root: Path) -> list[str]:
    """R3: no allow attributes, every expect has a reason, no suppression comments."""
    faults: list[str] = []
    for path in walk_files(root):
        rel = path.relative_to(root).as_posix()
        text = read_text(path)
        if text is None:
            continue
        if path.suffix == ".rs":
            faults.extend(rust_attribute_faults(rel, text))
        if path.suffix == ".py" and NOQA_MARK in text:
            faults.append(f"{rel}: {NOQA_MARK} is not allowed")
    return faults


def rust_attribute_faults(rel: str, text: str) -> list[str]:
    """Faults for an allow attribute and an expect attribute without a reason."""
    faults: list[str] = []
    if ALLOW_MARK in text:
        faults.append(f"{rel}: allow( lint attribute")
    for body in expect_bodies(text):
        if REASON_MARK not in body:
            faults.append(f"{rel}: " + "exp" + "ect( attribute has no reason")
            break
    return faults


def expect_bodies(text: str) -> list[str]:
    """Parenthesized bodies of expect attributes."""
    key = "exp" + "ect("
    bodies: list[str] = []
    start = 0
    while True:
        found = text.find(key, start)
        if found < 0:
            return bodies
        if found > 0 and (text[found - 1].isalnum() or text[found - 1] == "_"):
            start = found + len(key)
            continue
        body, end = balanced(text, found + len(key) - 1)
        bodies.append(body)
        start = end


def balanced(text: str, open_at: int) -> tuple[str, int]:
    """Return the inside of the paren at open_at, and the index after it."""
    depth = 0
    index = open_at
    quote: str | None = None
    while index < len(text):
        char = text[index]
        if quote is not None:
            if char == "\\":
                index += 2
                continue
            if char == quote:
                quote = None
            index += 1
            continue
        if char in {'"', "'"}:
            quote = char
            index += 1
            continue
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return text[open_at + 1 : index], index + 1
        index += 1
    return text[open_at + 1 :], len(text)


def lint_name_count(body: str) -> int:
    """How many lint names an expect body lists before its reason."""
    head = body
    mark = body.find("reason")
    if mark >= 0:
        head = body[:mark]
    names = [part.strip() for part in split_commas(head) if part.strip()]
    return len(names)


def split_commas(text: str) -> list[str]:
    """Split on commas that are not inside a string."""
    parts: list[str] = []
    buf: list[str] = []
    quote: str | None = None
    for char in text:
        if quote is not None:
            buf.append(char)
            if char == quote:
                quote = None
            continue
        if char in {'"', "'"}:
            quote = char
            buf.append(char)
            continue
        if char == ",":
            parts.append("".join(buf))
            buf = []
            continue
        buf.append(char)
    parts.append("".join(buf))
    return parts


def marker_count(text: str) -> int:
    """Count suppression markers, without counting a longer marker twice."""
    total = text.count(NEXTLINE_MARK)
    without_next = text.replace(NEXTLINE_MARK, "")
    total += without_next.count(PLAIN_MARK)
    total += text.count(SUPPRESS_MARK)
    total += text.count(LOWER_MARK)
    return total


def file_exception_count(text: str) -> int:
    """Expect lint names plus suppression markers in one file."""
    total = marker_count(text)
    for body in expect_bodies(text):
        total += lint_name_count(body)
    return total


def exception_counts(root: Path) -> dict[str, int]:
    """Count code exceptions, excluding documentation examples."""
    actual: dict[str, int] = {}
    for file in walk_files(root):
        if file.suffix == ".md":
            continue
        body = read_text(file)
        if body is None:
            continue
        count = file_exception_count(body)
        if count:
            actual[file.relative_to(root).as_posix()] = count
    return actual


def baseline_counts(lines: list[str]) -> tuple[dict[str, int], list[str]]:
    """Read listed exception counts and retain invalid-count diagnostics."""
    listed: dict[str, int] = {}
    faults: list[str] = []
    for line in lines[1:]:
        if not line.strip() or line.startswith("#"):
            continue
        rel, raw = line.rsplit(None, 1)
        try:
            listed[rel] = int(raw)
        except ValueError:
            faults.append(f"tools/lint/baseline.txt: bad count for {rel}")
    return listed, faults


def check_baseline(root: Path) -> tuple[list[str], int]:
    """R4: per-file exception counts equal tools/lint/baseline.txt."""
    path = root / "tools" / "lint" / "baseline.txt"
    if not path.is_file():
        return ["tools/lint/baseline.txt: missing"], 0
    lines = path.read_text(encoding="utf-8").splitlines()
    if not lines or lines[0] != BASELINE_HEADER:
        return ["tools/lint/baseline.txt: header comment is missing"], 0
    listed, faults = baseline_counts(lines)
    actual = exception_counts(root)
    for rel, count in sorted(actual.items()):
        if listed.get(rel) != count:
            faults.append(f"{rel}: {count} exceptions, baseline says {listed.get(rel, 0)}")
    for rel, count in sorted(listed.items()):
        if actual.get(rel, 0) != count:
            note = f"{rel}: baseline says {count}, file has {actual.get(rel, 0)}"
            mismatch = f"{rel}: {actual.get(rel, 0)} exceptions, baseline says {count}"
            if note not in faults and mismatch not in faults:
                faults.append(note)
    return faults, sum(listed.values())


def check_ruff_baseline(root: Path) -> list[str]:
    """R5: ruff-baseline.toml is only extend plus per-file ignores, matching ruff."""
    rel = "tools/lint/ruff-baseline.toml"
    path = root / rel
    if not path.is_file():
        return [f"{rel}: missing"]
    parsed = parse_ruff_baseline(path.read_text(encoding="utf-8"))
    if isinstance(parsed, str):
        return [f"{rel}: {parsed}"]
    if shutil.which("ruff") is None:
        return ["MISSING TOOL: ruff"]
    reported = ruff_pairs(root)
    if isinstance(reported, str):
        return [f"{rel}: {reported}"]
    if reported != parsed:
        return [f"{rel}: (file, code) pairs differ from ruff check"]
    return []


def parse_ruff_baseline(text: str) -> set[tuple[str, str]] | str:
    """Parse the only-two-part baseline, or return a fault message."""
    pairs: set[tuple[str, str]] = set()
    saw_extend = False
    saw_table = False
    in_table = False
    lines = (raw.strip() for raw in text.splitlines())
    for line in (line for line in lines if line and not line.startswith("#")):
        if line == 'extend = "ruff.toml"':
            if in_table:
                return 'extend = "ruff.toml" is inside a table'
            saw_extend = True
            continue
        if line == "[lint.extend-per-file-ignores]":
            if saw_table:
                return "repeated [lint.extend-per-file-ignores]"
            saw_table = True
            in_table = True
            continue
        if line.startswith("["):
            return f"unexpected table {line}"
        if not in_table:
            return f"unexpected line {line}"
        matched = re.match(r'^"([^"]+)"\s*=\s*\[(.*)\]\s*$', line)
        if matched is None:
            return f"bad ignore line {line}"
        filename, codes = matched.groups()
        parsed = (piece.strip().strip("\"'") for piece in codes.split(","))
        pairs.update((filename, code) for code in parsed if code)
    missing = 'extend = "ruff.toml"' if not saw_extend else "[lint.extend-per-file-ignores]"
    return pairs if saw_extend and saw_table else f"missing {missing}"


def ruff_pairs(root: Path) -> set[tuple[str, str]] | str:
    """(file, code) pairs from ruff over tools/ and tests/ Python files."""
    files = sorted(
        path.relative_to(root).as_posix()
        for path in walk_files(root)
        if path.suffix == ".py" and (path.relative_to(root).parts[0] in {"tools", "tests"})
    )
    if not files:
        return set()
    cmd = [
        "ruff",
        "check",
        "--config",
        "tools/lint/ruff.toml",
        "--output-format",
        "json",
        *files,
    ]
    returncode, stdout, stderr = asyncio.run(run_command(cmd, root, capture_output=True))
    if returncode not in (0, 1):
        detail = stderr.strip() or stdout.strip()
        return f"ruff failed: {detail}"
    return parse_ruff_pairs(stdout or "[]", root)


def parse_ruff_pairs(output: str, root: Path) -> set[tuple[str, str]] | str:
    """Parse Ruff diagnostics into repository-relative file and code pairs."""
    try:
        data = json.loads(output)
    except json.JSONDecodeError as err:
        return f"ruff json: {err}"
    if not isinstance(data, list):
        return "ruff json is not a list"
    pairs: set[tuple[str, str]] = set()
    for item in data:
        if not isinstance(item, dict):
            return "ruff json item is not an object"
        filename = item.get("filename")
        code = item.get("code")
        if not isinstance(filename, str) or not isinstance(code, str):
            return "ruff json item has no filename and code"
        rel = filename
        try:
            rel = Path(filename).resolve().relative_to(root).as_posix()
        except ValueError:
            rel = Path(filename).as_posix()
        pairs.add((rel, code))
    return pairs


def self_test() -> int:
    """Verify a clean copy passes and three mutations each fail."""
    faults: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        dest = Path(tmp) / "repo"
        shutil.copytree(
            ROOT,
            dest,
            ignore=shutil.ignore_patterns(*sorted(SKIP_DIRS)),
            symlinks=False,
        )
        # Documentation may show lint syntax without creating code exceptions.
        example = dest / "docs" / "lint-example.md"
        example.write_text(
            PLAIN_MARK + "(check): reason\n" + SUPPRESS_MARK + " id\n", encoding="utf-8"
        )
        script = dest / "tools" / "lint" / "check_lints.py"
        if run_script(script) != 0:
            faults.append("self-test: clean copy did not pass")
        else:
            faults.extend(mutate_and_expect_fail(dest, script))
    if faults:
        for fault in faults:
            print(f"check_lints: {fault}", file=sys.stderr)
        return 1
    print("lint standard v1: self-test ok")
    return 0


def mutate_and_expect_fail(dest: Path, script: Path) -> list[str]:
    """Each of the three mutations must make the copy fail."""
    faults: list[str] = []
    lib = dest / "src" / "lib.rs"
    original = lib.read_text(encoding="utf-8")
    lib.write_text(original + "\n#[" + "allow(dead_code)]\n", encoding="utf-8")
    if run_script(script) == 0:
        faults.append("self-test: allow( in src/lib.rs did not fail")
    lib.write_text(original, encoding="utf-8")

    cargo = dest / "Cargo.toml"
    cargo_orig = cargo.read_text(encoding="utf-8")
    weakened = cargo_orig.replace(
        'pedantic = { level = "deny", priority = -1 }',
        'pedantic = "warn"',
        1,
    )
    cargo.write_text(weakened, encoding="utf-8")
    if run_script(script) == 0:
        faults.append('self-test: pedantic = "warn" did not fail')
    cargo.write_text(cargo_orig, encoding="utf-8")

    extra = "\n#[" + "exp" + 'ect(clippy::unwrap_used, reason = "x")]\n'
    lib.write_text(original + extra, encoding="utf-8")
    if run_script(script) == 0:
        faults.append("self-test: unlisted expect did not fail")
    lib.write_text(original, encoding="utf-8")
    faults.extend(mutate_unsafe_policy(dest, script, original))
    return faults


def mutate_unsafe_policy(dest: Path, script: Path, original: str) -> list[str]:
    """Each break of the unsafe policy must make the copy fail."""
    faults: list[str] = []
    lib = dest / "src" / "lib.rs"
    cfg_line = '#[cfg(feature = "simd")]\n'
    deny_line = FORBID_LINES[1] + "\n"
    cases = {
        "old deny line": original.replace(deny_line, "#![deny(unsafe_code)]\n", 1),
        "missing cfg line": original.replace(cfg_line, "", 1),
        "missing deny line": original.replace(deny_line, "", 1),
    }
    for name, text in cases.items():
        lib.write_text(text, encoding="utf-8")
        if run_script(script) == 0:
            faults.append(f"self-test: {name} did not fail")
    lib.write_text(original, encoding="utf-8")
    other = dest / "src" / "float.rs"
    other_original = other.read_text(encoding="utf-8")
    line = "\n#[" + UNSAFE_EXPECT + ', reason = "x")]\nfn unsafe_test() {}\n'
    other.write_text(other_original + line, encoding="utf-8")
    if run_script(script) == 0:
        faults.append("self-test: unsafe_code exception in another file did not fail")
    other.write_text(other_original, encoding="utf-8")
    other.write_text(other_original + line.replace("(", "(\n    "), encoding="utf-8")
    if run_script(script) == 0:
        faults.append("self-test: multiline unsafe_code exception in another file did not fail")
    other.write_text(other_original, encoding="utf-8")
    return faults


def run_script(script: Path) -> int:
    """Run a copy of this checker. Non-zero means it reported a fault."""
    returncode, _, _ = asyncio.run(
        run_command([sys.executable, "-I", str(script)], script.parents[2])
    )
    return returncode


async def run_command(
    args: list[str], cwd: Path, *, capture_output: bool = False
) -> tuple[int, str, str]:
    """Execute an argument vector without a shell and wait for its result."""
    output = asyncio.subprocess.PIPE if capture_output else None
    proc = await asyncio.create_subprocess_exec(*args, cwd=cwd, stdout=output, stderr=output)
    stdout, stderr = await proc.communicate()
    decoded: list[str] = []
    for data in (stdout, stderr):
        if data is None:
            decoded.append("")
        else:
            with io.TextIOWrapper(
                io.BytesIO(data), encoding=locale.getpreferredencoding(do_setlocale=False)
            ) as stream:
                decoded.append(stream.read())
    return await proc.wait(), decoded[0], decoded[1]


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
