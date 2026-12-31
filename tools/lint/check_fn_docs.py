"""Gate check of function rustdoc sections (standard library only).

Run: python3 -I tools/lint/check_fn_docs.py [ROOT]

Each `pub fn` item in ROOT/src/**/*.rs needs the headings `# Usage`, `# Examples` and
`# See also` in the `///` block above it, and `# Errors` when its return type names `Result`.
ROOT is the repository root by default. `pub(crate)` functions are not public.
"""

import pathlib
import re
import sys

PUB_FN = re.compile(r'^\s*pub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*fn\s+(\w+)')
REQUIRED = ("# Usage", "# Examples", "# See also")


def doc_block(lines: list[str], index: int) -> list[str]:
    """Return the `///` lines above lines[index], skipping attributes and `//` comments."""
    docs = []
    i = index - 1
    while i >= 0:
        line = lines[i].strip()
        if line.startswith("///"):
            docs.append(line[3:].strip())
        elif line.endswith("]") and not line.startswith("//"):
            # The end of an attribute, which may span lines: go up to its first line.
            while i >= 0 and not lines[i].strip().startswith("#["):
                i -= 1
        elif not line.startswith("//") or line.startswith("//!"):
            break
        i -= 1
    return docs[::-1]


def headings(docs: list[str]) -> set[str]:
    """Return the heading lines of a doc block that are outside code fences."""
    found = set()
    fenced = False
    for line in docs:
        if line.startswith("```"):
            fenced = not fenced
        elif not fenced and line.startswith("# "):
            found.add(line)
    return found


def returns_result(lines: list[str], index: int) -> bool:
    """Tell whether the signature that starts at lines[index] returns a `Result`."""
    signature = ""
    for line in lines[index:]:
        code = line.split("//", 1)[0].strip()
        signature += code + " "
        if "{" in code or code.endswith(";"):
            break
    signature = re.split(r"\{|\bwhere\b", signature)[0]
    # The return arrow is the one outside all parentheses (not that of an `Fn` argument).
    depth = 0
    for i, char in enumerate(signature):
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
        elif depth == 0 and signature.startswith("->", i):
            return re.search(r"\bResult\b", signature[i:]) is not None
    return False


def check(root: pathlib.Path) -> tuple[int, list[str]]:
    """Return the number of public functions and one message for each incomplete one."""
    count = 0
    errors = []
    for path in sorted((root / "src").rglob("*.rs")):
        if path.parent.name == "generated":
            continue  # the tool writes the documentation of these forms from the plain function
        lines = path.read_text(encoding="utf-8").splitlines()
        for index, line in enumerate(lines):
            match = PUB_FN.match(line)
            if not match:
                continue
            count += 1
            required = REQUIRED + (("# Errors",) if returns_result(lines, index) else ())
            found = headings(doc_block(lines, index))
            missing = [h for h in required if h not in found]
            if missing:
                where = f"{path.relative_to(root).as_posix()}:{index + 1}"
                errors.append(f"{where}: pub fn {match[1]} is missing {', '.join(missing)}")
    return count, errors


def main() -> None:
    """Check the tree and exit 1 when a section is missing or no function is found."""
    default = pathlib.Path(__file__).resolve().parents[2]
    root = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else default
    count, errors = check(root)
    if not count:
        errors.append(f"no pub fn found under {root / 'src'}")
    for error in errors:
        print(f"check_fn_docs: {error}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_fn_docs: {count} public functions, all sections present")


if __name__ == "__main__":
    main()
