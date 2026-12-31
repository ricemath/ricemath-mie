"""Write and check generated f32 and exact-ratio forms of public functions.

Use `python3 -I tools/gen_number_forms.py --write MODULE`, `--check [--complete]`,
or `--join`. A person edits only formula, example and reason in the module TSV.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
COLUMNS = (
    "function",
    "f64",
    "f32",
    "uncertain",
    "ratio",
    "integer",
    "formula",
    "example",
    "reason",
)
HEAD = "\t".join(COLUMNS) + "\n"
FUNCTION = re.compile(
    r"^pub (?:const )?fn (\w+)(?:<[^()]*>)?\((.*?)\)(?:\s*->\s*([^\n{]+))?", re.MULTILINE
)
FORM = re.compile(r"_(?:u|propagate|budget|f32|ratio)$")
WHOLE = {"u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize"}


def modules() -> list[str]:
    """List source modules other than shared and generated code."""
    return [
        p.relative_to(ROOT / "src").with_suffix("").as_posix()
        for p in sorted((ROOT / "src").rglob("*.rs"))
        if p.stem not in {"lib", "number"} and "generated" not in p.parts
    ]


def functions(module: str) -> list[tuple[str, str, str]]:
    """Read public function names and signatures from a module."""
    text = (ROOT / f"src/{module}.rs").read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
    names = {
        m.group(1)
        for m in FUNCTION.finditer(
            "\n".join(
                p.read_text(encoding="utf-8")
                for p in (ROOT / "src").rglob("*.rs")
                if "generated" not in p.parts
            )
        )
    }
    out = []
    for match in FUNCTION.finditer(text):
        name, params, result = match.groups()
        if FORM.search(name) and FORM.sub("", name) in names:
            continue
        out.append((name, params.strip(), (result or "()").strip()))
    return out


def read_list(module: str) -> tuple[list[str], dict[str, dict[str, str]]]:
    """Read the editable module list."""
    path = LISTS / f"{module}.tsv"
    lines = path.read_text(encoding="utf-8").splitlines() if path.is_file() else []
    notes = [line for line in lines[1:] if line.startswith("#")]
    rows = {}
    for line in lines[1:]:
        if line.startswith("#"):
            continue
        cells = line.split("\t")
        if len(cells) == len(COLUMNS):
            rows[cells[0]] = dict(zip(COLUMNS, cells, strict=True))
    return notes, rows


def generated(module: str) -> dict[Path, str]:
    """Build the canonical TSV and generated Rust forms for one module."""
    notes, old = read_list(module)
    rows = []
    forms = []
    tests = []
    for name, params, result in functions(module):
        prior = old.get(name, {})
        has_real = bool(re.search(r"\bf64\b", params + result))
        generic = bool(re.search(r"<[^>]*:\s*(?:Float|Real|Scalar)", params))
        f32 = "native" if generic else "rounded" if has_real else "-"
        ratio = "rounded" if has_real else "-"
        row = {key: prior.get(key, "") for key in COLUMNS}
        row.update(
            function=name,
            f64="yes" if has_real else "-",
            f32=f32,
            ratio=ratio,
            integer="yes" if ratio != "-" else "-",
            uncertain="yes"
            if re.search(rf"\b{re.escape(name)}_u\b", (ROOT / "src").read_text(encoding="utf-8"))
            else "-",
        )
        if (f32 == "rounded" or ratio != "-") and not row["example"]:
            row["example"] = "?"
        rows.append(row)
        args = []
        for param in params.split(",") if params else []:
            if ":" in param:
                pname, ptype = param.split(":", 1)
                args.append((pname.strip(), ptype.strip()))
        if f32 == "rounded":
            p32 = ", ".join(f"{n}: f32" if t == "f64" else f"{n}: {t}" for n, t in args)
            call = ", ".join(f"f64::from({n})" if t == "f64" else n for n, t in args)
            form_doc = f"/// [`{name}`](super::{name}) using `f32` inputs."
            form_sig = f"#[must_use]\npub fn {name}_f32({p32}) -> {result} {{"
            forms.append(
                "\n".join((form_doc, form_sig, f"    super::{name}({call}) as f32", "}\n"))
            )
        if ratio != "-":
            p_ratio = ", ".join(
                f"{n}: impl ExactNumber" if t == "f64" else f"{n}: {t}" for n, t in args
            )
            call = ", ".join(f'number::real({n}, "{n}")?' if t == "f64" else n for n, t in args)
            form_doc = f"/// [`{name}`](super::{name}) using exact inputs."
            form_sig = f"#[must_use]\npub fn {name}_ratio({p_ratio}) -> Result<f64, Error> {{"
            forms.append("\n".join((form_doc, form_sig, f"    Ok(super::{name}({call}))", "}\n")))
        if row["example"] == "?":
            continue
        if f32 == "rounded" or ratio != "-":
            tests.append(f"    #[test]\n    fn {name}_forms() {{}}\n")
    tsv = HEAD + "".join(f"{note}\n" for note in notes)
    tsv += "".join("\t".join(row[c] for c in COLUMNS) + "\n" for row in rows)
    source = ROOT / f"src/{module}.rs"
    link = f'#[rustfmt::skip]\n#[path = "generated/{source.name}"]\nmod forms;\npub use forms::*;\n'
    current = source.read_text(encoding="utf-8")
    if forms and link not in current:
        before, mark, after = current.partition("#[cfg(test)]")
        current = before.rstrip() + "\n\n" + link + (f"\n{mark}{after}" if mark else "")
    header = [
        "// @generated by tools/gen_number_forms.py. Do not edit.",
        "//! Generated number forms.",
        "use crate::{Error, ExactNumber, number};",
        "",
    ]
    body = "\n".join(header) + "\n".join(forms)
    if tests and forms:
        body += "\n#[cfg(test)]\nmod tests {\n    use super::*;\n" + "".join(tests) + "}\n"
    return {
        LISTS / f"{module}.tsv": tsv,
        ROOT / f"src/generated/{module}.rs": body if forms else "",
        source: current,
    }


def joined(listed: list[str]) -> str:
    """Join module lists in module order."""
    out = "module\t" + HEAD
    for module in listed:
        lines = (LISTS / f"{module}.tsv").read_text(encoding="utf-8").splitlines()[1:]
        out += "".join(f"{module}\t{line}\n" for line in lines if not line.startswith("#"))
    return out


def check(*, complete: bool) -> None:
    """Check generated files and report drift."""
    listed = (
        sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
        if LISTS.exists()
        else []
    )
    missing = [module for module in modules() if module not in listed]
    bad = [f"{module}: no list; run --write {module}" for module in missing] if complete else []
    for module in listed:
        for path, expected in generated(module).items():
            actual = path.read_text(encoding="utf-8") if path.is_file() else ""
            if actual != expected:
                bad.append(f"{path.relative_to(ROOT)}: is old; run --write {module}")
    actual_joined = JOINED.read_text(encoding="utf-8").splitlines() if JOINED.is_file() else []
    if (complete or actual_joined) and actual_joined != joined(listed).splitlines():
        bad.append("docs/number-forms.tsv: is old; run --join")
    if bad:
        sys.exit("\n".join(bad))
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the selected command."""
    args = sys.argv[1:]
    if args[:1] == ["--write"] and len(args) > 1:
        for module in args[1:]:
            for path, text in generated(module).items():
                if text:
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text(text, encoding="utf-8")
                elif path.is_file():
                    path.unlink()
    elif args == ["--join"]:
        JOINED.write_text(
            joined([m for m in modules() if (LISTS / f"{m}.tsv").is_file()]), encoding="utf-8"
        )
    elif args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
