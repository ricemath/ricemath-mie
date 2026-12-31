"""Check shared user-page text with the Python standard library."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{label}](https://github.com/ricemath/ricemath-mie/blob/main/{path})"
    for label, path in (
        ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
        ("COBOL", "cobol/README.md")))
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]"
    "(https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the "
    "[Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
LANGUAGE_PAGES = (
    "README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
    "fortran/README.md", "java/README.md", "csharp/README.md", "cobol/README.md",
    "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
)
PREPARATION = "<!-- package: in preparation -->"
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard",
          "fixture", "route O", "route X", "not yet published", "names no overlap")
REGISTRY_ABSENCE_RE = re.compile(
    r"\bnot (?:yet )?(?:on|in)\b[^\n]*\b(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


def public_names(root: Path) -> list[str]:
    """Read exposed modules and the two public numeric types, excluding private helpers."""
    source = (root / "src/lib.rs").read_text(encoding="utf-8")
    names = []
    for module in re.findall(r"^pub mod (\w+);", source, re.MULTILINE):
        text = (root / f"src/{module}.rs").read_text(encoding="utf-8")
        names.extend(re.findall(r"^pub fn (\w+)", text, re.MULTILINE))
    for module, kind in (("complex", "Complex"), ("float", "Float")):
        text = (root / f"src/{module}.rs").read_text(encoding="utf-8").split("\n#[cfg(test)]")[0]
        pattern = r"^    pub (?:const )?fn (\w+)" if module == "complex" else r"^    fn (\w+)"
        names.extend(f"{kind}::{n}" for n in re.findall(pattern, text, re.MULTILINE))
    return names


def sections(text: str) -> list[tuple[str, str]]:
    """Retain each level-three heading and its text, including duplicate headings."""
    return re.findall(r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL)


def paragraph(body: str) -> str:
    """Read the single plain-words paragraph, with either inline or next-line text."""
    match = re.search(r"\*\*In plain words:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*|#)[^\n]+)*)", body)
    return match[1].strip() if match and not match[1].lstrip().startswith("**") else ""


def key(name: str, *, go: bool = False) -> str:
    """Compare Rust and language spellings without case or underscores."""
    value = name.strip("` ").replace("_", "").lower()
    return value.removeprefix("new") if go else value


def reference_errors(text: str, names: list[str]) -> list[str]:
    """Require exactly one complete reference section per public item."""
    parts = sections(text)
    errors = []
    for name in names:
        bodies = [body for heading, body in parts if heading.strip("` ") == name]
        if len(bodies) != 1:
            errors.append(f"{name}: expected one ### section")
        elif not paragraph(bodies[0]):
            errors.append(f"{name}: missing In plain words paragraph")
        elif any(label not in bodies[0] for label in
                 ("**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**")):
            errors.append(f"{name}: missing reference field")
    return errors


def page_errors(path: str, text: str, canonical: dict[str, str],
                rust_only: set[str] | None = None) -> list[str]:
    """Check marked user pages against the shared words and required structure."""
    if "<!-- user-page -->" not in text.splitlines():
        return []
    errors = []
    if LANGUAGES not in text.splitlines():
        errors.append("missing Languages line")
    if not text.rstrip().endswith(FOOTER):
        errors.append("missing exact footer")
    exempt = path in ("docs/pages/functions.md", "docs/pages/under-construction.md",
                      "docs/guide/numbers-with-an-uncertainty.md")
    if not exempt and "## Release notes" not in text.splitlines():
        errors.append("missing Release notes")
    public = text.split("\n## Technical notes\n", 1)[0]
    tail = text.partition("\n## Technical notes\n")[2]
    if re.search(r"^## ", tail, re.MULTILINE):
        errors.append("Technical notes must be the last section")
    errors.extend(f"banned text: {word}" for word in BANNED if word.lower() in public.lower())
    if any(REGISTRY_ABSENCE_RE.search(line) for line in public.splitlines()
           if not line.lstrip().startswith("|")):
        errors.append("banned text: registry absence")
    if exempt or PREPARATION in text.splitlines():
        return errors
    go = path in {"go/README.md", "docs/go.md"}
    documented = {key(h, go=go): paragraph(b) for h, b in sections(public)}
    if len(documented) != len(sections(public)):
        errors.append("duplicate function section")
    omitted = {key(n, go=go) for line in public.splitlines()
               if line.startswith("Not in this language: ")
               for n in re.split(r"[,\s]+", line.split(": ", 1)[1]) if n}
    if path != "README.md":
        omitted.update(key(n) for n in (rust_only or set()))
    errors.extend(function_errors(documented, omitted, canonical))
    return errors


def function_errors(documented: dict[str, str], omitted: set[str],
                    canonical: dict[str, str]) -> list[str]:
    """Require the shared paragraph or an explicit language omission for each function."""
    errors = []
    for name, words in canonical.items():
        normalized = key(name)
        if normalized in documented and documented[normalized] != words:
            errors.append(f"{name}: changed or missing In plain words paragraph")
        elif normalized not in documented and normalized not in omitted:
            errors.append(f"{name}: missing function section (or Not in this language line)")
    return errors


def self_test() -> None:
    """Given valid pages, when each required part changes, then the check names the fault."""
    canonical = {"q_ext": "Tells you how much light leaves the beam."}
    body = "### QExt\n\n**In plain words:** " + canonical["q_ext"] + "\n\n"
    good = LANGUAGES + "\n## Release notes\n\n" + body + FOOTER + "\n"
    assert not page_errors("README.md", good, canonical)
    for changed, fault in ((good.replace(body, ""), "missing function"),
                           (good.replace("leaves the beam", "is lost"), "changed"),
                           (good.replace(FOOTER, "<!-- user-page -->"), "footer"),
                           (good.replace(LANGUAGES, ""), "Languages"),
                           (good.replace("## Release notes", "## News"), "Release notes")):
        assert any(fault in e for e in page_errors("README.md", changed, canonical)), fault
    for word in BANNED:
        faults = page_errors("README.md", word + "\n" + good, canonical)
        assert any("banned text" in e for e in faults)
        technical = good.removesuffix(FOOTER + "\n") + "## Technical notes\n" + word + "\n" + FOOTER
        assert not page_errors("README.md", technical, canonical)
    faults = page_errors("README.md", "The package is not on NuGet yet.\n" + good, canonical)
    assert any("registry absence" in e for e in faults)
    omitted = good.replace(body, "Not in this language: q_ext\n")
    assert not page_errors("README.md", omitted, canonical)
    assert not page_errors("go/README.md", good.replace(body, ""), canonical, {"q_ext"})
    assert page_errors("README.md", good.replace(body, ""), canonical, {"q_ext"})
    assert not page_errors("go/README.md", good.replace("QExt", "NewQExt"), canonical)
    assert page_errors("README.md", good.replace("QExt", "NewQExt"), canonical)
    assert page_errors("README.md", good.replace(body, body + body), canonical)
    technical_only = good.replace("## Release notes", "## Technical notes")
    assert page_errors("README.md", technical_only, canonical)
    assert not paragraph("**In plain words:**\n**Inputs:** missing words")
    assert reference_errors("", ["q_ext"])
    assert reference_errors("### q_ext\n\n**Inputs:** none\n", ["q_ext"])
    assert reference_errors("### q_ext\n\n**In plain words:** Test.\n", ["q_ext"])
    assert "cobol/README.md" in LANGUAGE_PAGES
    cobol = good.replace(body, body.replace("### QExt", "### q_ext"))
    assert not page_errors("cobol/README.md", cobol, canonical)
    assert page_errors("cobol/README.md", good.replace(body, "### other\n\n"), canonical)
    prep = good.replace(body, PREPARATION + "\n\nThe Kotlin package is in preparation.\n\n")
    assert not page_errors("kotlin/README.md", prep, canonical)
    for lang in ("kotlin", "php", "swift", "vb"):
        assert f"{lang}/README.md" in LANGUAGE_PAGES
        assert page_errors(f"{lang}/README.md", prep.replace(PREPARATION, ""), canonical)
        assert page_errors(f"{lang}/README.md", prep.replace("## Release", "## Old"), canonical)
    print("check_pages self-test: OK")


def main() -> int:
    """Check the repository pages, or exercise malformed pages in memory."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    reference = ROOT / "docs/pages/functions.md"
    text = reference.read_text(encoding="utf-8")
    errors = [f"docs/pages/functions.md: {e}" for e in reference_errors(text, public_names(ROOT))]
    canonical = {h.strip("` "): paragraph(b) for h, b in sections(text)}
    rust_only = {h.strip("` ") for h, b in sections(text) if "**Languages:** Rust only." in b}
    paths = [ROOT / p for p in LANGUAGE_PAGES]
    paths.append(ROOT / "docs/guide/numbers-with-an-uncertainty.md")
    paths += sorted((ROOT / "docs").glob("*.md")) + sorted((ROOT / "docs/pages").glob("*.md"))
    for path in paths:
        relative = path.relative_to(ROOT).as_posix()
        faults = page_errors(relative, path.read_text(encoding="utf-8"), canonical, rust_only)
        errors.extend(f"{relative}: {e}" for e in faults)
    print("\n".join(errors) if errors else "check_pages: OK")
    return int(bool(errors))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except OSError as exc:
        sys.exit(f"check_pages: {exc}")
