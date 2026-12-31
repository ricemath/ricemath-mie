# Exact fractions use integer operands; unmarked decimals must be dyadic.
# cited: / cited-begin: SOURCE identify measured, fitted or chosen values; cited-end closes.
# exact-ok: REASON is for limits/tolerances; exact-ok-begin: FORMULA/GENERATOR is for
# mathematical constant tables only; exact-ok-end closes. Constants round once.
"""Check scoped Rust literals without changing existing arithmetic."""

import argparse
import re
import sys
from dataclasses import dataclass
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RAW = re.compile(r'(?:br|cr|r)(\#*)"')
CHAR = re.compile(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|[^\n])|[^'\\\n])'")
NUMBER = (
    r"(?:0[xX][0-9a-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+)[a-zA-Z0-9_]*"
    r"|[0-9][0-9_]*(?:\.(?!\.|[a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[a-zA-Z][a-zA-Z0-9_]*)?"
)
TOKEN = re.compile(rf"(?P<number>{NUMBER})|[a-zA-Z_][a-zA-Z0-9_]*|[^\s]")
FLOAT_SUFFIX = re.compile(r"_?f(?:32|64)$")
INTEGER_SUFFIX = re.compile(r"_?[ui](?:8|16|32|64|128|size)$")


def quoted_end(text: str, start: int) -> int:
    """Find the end of an ordinary Rust string, respecting escaped quotes."""
    pos = start + 1
    while pos < len(text):
        if text[pos] == "\\":
            pos += 2
        elif text[pos] == '"':
            return pos + 1
        else:
            pos += 1
    return len(text)


def block_end(text: str, start: int) -> int:
    """Skip a possibly nested Rust block comment."""
    pos, depth = start + 2, 1
    while pos < len(text) and depth:
        pair = text[pos : pos + 2]
        if pair == "/*":
            depth += 1
            pos += 2
        elif pair == "*/":
            depth -= 1
            pos += 2
        else:
            pos += 1
    return pos


def hidden_end(text: str, pos: int) -> int:
    """Return the end of a comment or literal, or the unchanged code position."""
    if text.startswith("/*", pos):
        return block_end(text, pos)
    raw = RAW.match(text, pos)
    if raw:
        closing = '"' + raw[1]
        end = text.find(closing, raw.end())
        return len(text) if end < 0 else end + len(closing)
    if text[pos] == '"':
        return quoted_end(text, pos)
    char = CHAR.match(text, pos)
    return char.end() if char else pos


def code_and_comments(text: str) -> tuple[str, dict[int, str]]:
    """Mask non-code with spaces and retain genuine line comments by line number."""
    code, comments = list(text), {}
    pos, line = 0, 1
    while pos < len(text):
        if text.startswith("//", pos):
            end = text.find("\n", pos)
            end = len(text) if end < 0 else end
            comments[line] = text[pos + 2 : end].strip()
        elif text[pos].isalpha() or text[pos] == "_":
            # Consume identifiers whole so their final r cannot open a raw string.
            end = hidden_end(text, pos)
            if end == pos:
                pos += 1
                while pos < len(text) and (text[pos].isalnum() or text[pos] == "_"):
                    pos += 1
                continue
        else:
            end = hidden_end(text, pos)
        if end == pos:
            line += text[pos] == "\n"
            pos += 1
            continue
        for index in range(pos, end):
            if text[index] != "\n":
                code[index] = " "
        line += text[pos:end].count("\n")
        pos = end
    return "".join(code), comments


@dataclass
class Marks:
    """Track the two explicit exemption blocks independently."""

    cited: bool = False
    exact: bool = False

    def apply(self, comment: str) -> tuple[bool, str]:
        """Apply one comment and return its exemption and any malformed-mark error."""
        marks = ("cited", "exact-ok", "cited-begin", "exact-ok-begin")
        for mark in marks:
            if comment.startswith(mark + ":"):
                if not comment[len(mark) + 1 :].strip():
                    return False, f"mark {mark}: requires text"
                if mark == "cited-begin":
                    self.cited = True
                elif mark == "exact-ok-begin":
                    self.exact = True
                return True, ""
        if comment == "cited-end":
            self.cited = False
        elif comment == "exact-ok-end":
            self.exact = False
        return self.cited or self.exact, ""


def is_decimal(literal: str) -> bool:
    """Distinguish float syntax from integers, including base-prefixed integers."""
    if literal.lower().startswith(("0x", "0o", "0b")):
        return False
    integer = INTEGER_SUFFIX.sub("", literal)
    return bool(FLOAT_SUFFIX.search(literal)) or any(c in integer for c in ".eE")


def is_exact(literal: str) -> bool:
    """Test the reduced decimal denominator using exact integer arithmetic."""
    value = FLOAT_SUFFIX.sub("", literal).replace("_", "")
    denominator = Fraction(Decimal(value)).denominator
    return denominator & (denominator - 1) == 0


def line_literals(code: str) -> list[str]:
    """Find float tokens, excluding tuple field indices and integer method calls."""
    literals = []
    previous, before = "", ""
    for token in TOKEN.finditer(code):
        literal = token[0]
        tuple_index = previous == "." and before != "."
        if token["number"] and not tuple_index and is_decimal(literal):
            literals.append(literal)
        before, previous = previous, literal
    return literals


def check_text(text: str, name: str) -> list[str]:
    """Return diagnostics for Rust code before the first standalone test attribute."""
    code, comments = code_and_comments(text)
    marks, errors = Marks(), []
    for line, source in enumerate(code.splitlines(), 1):
        if source.strip() == "#[cfg(test)]":
            break
        exempt, error = marks.apply(comments.get(line, ""))
        if error:
            errors.append(f"{name}:{line}: {error}")
        errors.extend(
            f"{name}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in line_literals(source)
            if not exempt and not is_exact(literal)
        )
    return errors


def self_test() -> None:
    """Exercise every required lexical form and exemption, entirely in memory."""
    passing = [
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.3 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "1usize + 2_isize + 3u128 + 4i64 + 0xDEADusize",
        "1. + 1e+3 + 1_0.2_5f64 + 5E0 + 125e-3",
        "1..=2; 1.foo(); pair . 0; pair.0.0; 1..2.0",
        "// exact-ok-begin: table generator\n0.3\n0.1\n// exact-ok-end",
        "// cited-begin: source\n// unrelated comment\n0.1\n// cited-end",
        "// exact-ok-begin: table\n// cited-begin: source\n// cited-end\n0.1",
        '\'x\'; b\'0\'; \'\\n\'; \'\\\'\'; \'\\u{30}\';',
        'r###"0.1 " 0.2"###; br##"0.3"##; cr#"0.4"#;',
        '"escaped \\" 0.1"; "0.2\\\\"; 0.5',
        'r#"\n#[cfg(test)]\n0.1"#; 0.5',
        "0.5 /* 0.1 /* nested */ 0.3 */ + 1.5",
        "1.0; // cited: source\n#[cfg(test)]\n// cited-begin:",
    ]
    failing = [
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.3",
        "// cited-begin: source\n0.1\n// cited-end\n0.2",
        '"// cited: fake"; 0.1',
        '/* // cited-begin: fake */ 0.1',
        'r#"// cited: fake"#; 0.1',
        '"#[cfg(test)]"; 0.1',
        "1..0.1",
        "1e-18; // exact-ok:   ",
    ]
    for text in passing:
        assert not check_text(text, "case.rs"), (text, check_text(text, "case.rs"))
    for text in failing:
        assert check_text(text, "case.rs"), text
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope() -> list[str]:
    """Read repository-relative scope paths and fail closed on missing files."""
    errors = []
    for name in (ROOT / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name:
            continue
        path = ROOT / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> None:
    """Run the in-memory tests or check the repository scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    try:
        errors = check_scope()
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        sys.exit(1)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        sys.exit(1)
    print("check_exact_numbers: ok")


if __name__ == "__main__":
    main()
