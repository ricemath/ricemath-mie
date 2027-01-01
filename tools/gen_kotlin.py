"""Write the Kotlin wrapper files and the function table of the Kotlin page."""

import re
import sys
from dataclasses import dataclass, field
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/mie/Mie.java"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/mie/kotlin"
PAGE = ROOT / "kotlin/README.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
REFERENCE = ROOT / "docs/pages/functions.md"
HEADERS = (ROOT / "capi/include/ricemath_mie.h", ROOT / "capi/include/ricemath_mie_uncertain.h")
BEGIN = "<!-- kotlin-functions:begin -->"
END = "<!-- kotlin-functions:end -->"
BANNER = (
    "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java classes.\n"
    "// Run `python3 tools/gen_kotlin.py` to write this file again.\n"
)
TYPES = {
    "double": "Double", "float": "Float", "long": "Long", "int": "Int", "String": "String",
    "double[]": "DoubleArray", "float[]": "FloatArray", "double[][]": "Array<DoubleArray>?",
    "Complex": "Complex", "ComplexF32": "ComplexF32", "Measured": "Measured",
    "MeasuredComplex": "MeasuredComplex", "MeasuredResult": "MeasuredResult",
    "MeasuredResult[]": "Array<MeasuredResult>",
    "MieException.Kind": "com.ricemath.mie.MieException.Kind",
}
FIXED_C = {
    "version": "rm_mie_version", "errorKind": "rm_mie_error_kind",
    "errorKindName": "rm_mie_error_kind_name",
}
DEFAULTS = {"Double": "1.0", "Float": "1.0f", "Measured": "exact(1.0)"}
METHOD = re.compile(
    r"/\*\*(?P<doc>(?:(?!\*/).)*)\*/\s*public static (?P<ret>[\w.\[\]]+) (?P<name>\w+)"
    r"\((?P<args>[^)]*)\)(?P<body>.*?)(?=\n    /\*\*|\n    private|\n}\s*$)",
    re.DOTALL,
)
HEADER_NAME = re.compile(r"\b(rm_[a-z0-9_]+)\s*\(")
PROPAGATE_CALL = re.compile(r'(?:propagateAll|propagate|xm|one)\("(\w+)"')
NATIVE_CALL = re.compile(r'"(rm_mie_\w+)"')


@dataclass
class Function:
    """One public Java method with its Kotlin form."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str
    c_names: list[str] = field(default_factory=list)


def camel_key(name: str) -> str:
    """Return a spelling of a name that ignores case and underscores."""
    return name.replace("_", "").lower()


def kotlin_type(java: str) -> str:
    """Map a Java type name to a Kotlin type name."""
    if java not in TYPES:
        message = f"no Kotlin type for the Java type {java}"
        raise SystemExit(message)
    return TYPES[java]


def clean_doc(text: str) -> str:
    """Remove comment stars and turn Javadoc inline tags into Markdown."""
    lines = [re.sub(r"^\s*\*? ?", "", line) for line in text.strip().splitlines()]
    coded = re.sub(r"\{@code ([^}]*)\}", r"`\1`", "\n".join(lines))
    return re.sub(r"\{@link #?([^}()]*)(?:\(\))?\}", r"`\1`", coded).replace(
        "`MeasuredResult#", "`"
    )


def parse_params(args: str) -> list[tuple[str, str]]:
    """Read the parameter list of a Java method as pairs of type and name."""
    result = []
    for part in args.split(","):
        pieces = part.split()
        if pieces:
            result.append((pieces[0], pieces[1]))
    return result


def parse_functions(source: str) -> list[Function]:
    """Read every public static method of the Java class `Mie`."""
    found = []
    for match in METHOD.finditer(source):
        body = match["body"]
        c_names = NATIVE_CALL.findall(body)
        c_names += [f"rm_mie_{n}_propagate" for n in PROPAGATE_CALL.findall(body)]
        if match["name"] in FIXED_C:
            c_names = [FIXED_C[match["name"]]]
        found.append(Function(
            match["name"], match["ret"], parse_params(match["args"]),
            clean_doc(match["doc"]), sorted(set(c_names))))
    return found


def doc_parts(doc: str) -> tuple[str, dict[str, str], list[str]]:
    """Split a documentation text into the description, the parameters and the tag lines."""
    blocks: list[list[str]] = [[]]
    for line in doc.splitlines():
        if line.startswith("@"):
            blocks.append([])
        blocks[-1].append(line.strip())
    params: dict[str, str] = {}
    tags = []
    for block in blocks[1:]:
        text = " ".join(block)
        match = re.match(r"@param (\S+) (.*)", text)
        if match:
            params[match[1]] = match[2]
        else:
            tags.append(text)
    return " ".join(blocks[0]).strip(), params, tags


def kdoc(func: Function) -> str:
    """Write the KDoc comment of one wrapper."""
    description, params, tags = doc_parts(func.doc)
    lines = ["/**", f" * {description}"]
    lines += [" *", " * Calls the C function " + ", ".join(f"`{c}`" for c in func.c_names) + "."]
    lines += [f" * @param {k} {v}" for k, v in params.items()]
    for tag in tags:
        lines.append(f" * {tag}")
    return "\n".join([*lines, " */"])


def parameter(java: str, name: str) -> str:
    """Write one Kotlin parameter, with a default value where the name asks for one."""
    kotlin = kotlin_type(java)
    text = f"{name}: {kotlin}"
    if name == "nMedium":
        text += f" = {DEFAULTS[kotlin]}"
    if name == "correlation":
        text += " = null"
    return text


def wrapper(func: Function) -> str:
    """Write the Kotlin function that calls one Java method."""
    params = ", ".join(starmap(parameter, func.params))
    call = ", ".join(n for _, n in func.params)
    return (f"{kdoc(func)}\nfun {func.name}({params}): {kotlin_type(func.ret)} =\n"
            f"    Mie.{func.name}({call})\n")


def functions_file(funcs: list[Function]) -> str:
    """Write the file with all wrapper functions."""
    head = (BANNER + "\npackage com.ricemath.mie.kotlin\n\n"
            "import com.ricemath.mie.Mie\n\n")
    return head + "\n".join(wrapper(f) for f in funcs)


def types_file() -> str:
    """Write the file with the type names and the helper for exact inputs."""
    return (BANNER + "\npackage com.ricemath.mie.kotlin\n\n"
            "import com.ricemath.mie.Mie\n\n"
            "/** A complex number with `double` parts: fields `re` and `im`. */\n"
            "typealias Complex = Mie.Complex\n\n"
            "/** A complex number with `float` parts: fields `re` and `im`. */\n"
            "typealias ComplexF32 = Mie.ComplexF32\n\n"
            "/** A value with its standard deviation: fields `value` and `stdDev`. */\n"
            "typealias Measured = com.ricemath.mie.Measured\n\n"
            "/** A complex input with a standard deviation for each part. */\n"
            "typealias MeasuredComplex = com.ricemath.mie.MeasuredComplex\n\n"
            "/** The result of a call with measured inputs. */\n"
            "typealias MeasuredResult = com.ricemath.mie.MeasuredResult\n\n"
            "/** The error of a failed call: fields `kind`, `field` and `reason`. */\n"
            "typealias MieException = com.ricemath.mie.MieException\n\n"
            "/**\n * An exact input.\n *\n * @param x the value\n"
            " * @return the value with standard deviation zero\n */\n"
            "fun exact(x: Double): Measured = Measured.exact(x)\n\n"
            "/**\n * An exact complex input.\n *\n * @param value the value\n"
            " * @return the value with both standard deviations zero\n */\n"
            "fun exact(value: Complex): MeasuredComplex = MeasuredComplex.exact(value)\n")


def header_names() -> list[str]:
    """Read the function names of the C headers."""
    names: set[str] = set()
    for header in HEADERS:
        names.update(HEADER_NAME.findall(header.read_text(encoding="utf-8")))
    return sorted(names)


def tsv_text(funcs: list[Function]) -> str:
    """Write the lines for the C functions that no Kotlin wrapper calls."""
    covered = {c for f in funcs for c in f.c_names}
    reason = {
        "_f32_u": "The Java package reaches the measured form through its propagate function.",
        "_u": "The Java package reaches the measured form through its propagate function.",
        "note_text": "The Java package reads the note text itself for each warning.",
    }
    lines = []
    names = header_names()
    for name in names:
        if name in covered:
            continue
        if name.endswith(("_ratio", "_i64")) and name.rsplit("_", 1)[0] in names:
            lines.append(f"{name}\tThe forms of this language come with its own task.")
            continue
        key = next((k for k in ("_f32_u", "_u", "note_text") if name.endswith(k)), None)
        why = reason.get(key or "", "The Java package has no method for it.")
        lines.append(f"{name}\t{why}")
    return "\n".join(lines) + "\n"


def sections_of(text: str) -> dict[str, str]:
    """Read the sections of the reference page by name."""
    parts = re.findall(r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", text, re.MULTILINE | re.DOTALL)
    return {h.strip("` "): b for h, b in parts if "**Languages:** Rust only." not in b}


def field_of(body: str, label: str) -> str:
    """Read the text of one bold field of a reference section."""
    match = re.search(rf"\*\*{label}:\*\*[ \t]*\n?(.*?)(?=\n\n\*\*|\Z)", body, re.DOTALL)
    return match[1].strip() if match else ""


def inputs_text(body: str) -> str:
    """Write a short text for the inputs of a function: names with their units."""
    items = []
    for line in field_of(body, "Inputs").splitlines():
        match = re.match(r"- (`[^:]*`): ([^;.]*)", line)
        if match:
            items.append(f"{match[1]} ({match[2].strip()})")
    return ", ".join(items).replace("|", "/")


def result_text(body: str) -> str:
    """Write a short text for the result of a function with its unit."""
    text = field_of(body, "Result").replace("\n", " ")
    return re.split(r"(?<=[a-z\]`)])\. ", text)[0].rstrip(".").replace("|", "/")


def plain_words(body: str) -> str:
    """Read the plain-words paragraph of a section."""
    match = re.search(r"\*\*In plain words:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*|#)[^\n]+)*)", body)
    return match[1].strip() if match else ""


def forms_of(group: list[Function]) -> str:
    """Name the forms of a function: double, float, measured."""
    forms = []
    for func in group:
        first = func.params[0][0] if func.params else ""
        label = "`Double`" if first in ("double", "double[]", "Complex") else "`Float`"
        if first == "int":
            label = "`Int`"
        if first.startswith("Measured"):
            label = "`Measured`"
        if func.name.endswith("Propagate"):
            label = "arrays"
        if not func.params:
            label = "no input"
        forms.append(label)
    return ", ".join(dict.fromkeys(forms))


def kotlin_words(text: str) -> str:
    """Change the Rust words of a reference text to the Kotlin words."""
    for old, new in (("`usize`", "`Long`"), ("slices", "arrays"), ("slice", "array")):
        text = text.replace(old, new)
    return text


SPECIAL = {
    "version": ("none", "The version of the C library, text"),
    "errorKind": ("`code` (error code, whole number)", "The error kind, an enum"),
    "errorKindName": ("`code` (error code, whole number)", "The name of the error kind, text"),
}


def table_and_sections(funcs: list[Function], reference: dict[str, str]) -> str:
    """Write the function table and one section for each function name."""
    groups: dict[str, list[Function]] = {}
    for func in funcs:
        groups.setdefault(func.name, []).append(func)
    by_key = {camel_key(k): v for k, v in reference.items()}
    rows = ["| Function | Forms | Inputs and units | Result and unit |", "|---|---|---|---|"]
    blocks = []
    for name, group in groups.items():
        body = by_key.get(camel_key(name)) or by_key.get(camel_key(name.removesuffix("Propagate")))
        words = plain_words(body) if body else group[0].doc.split("\n")[0]
        text_in, text_out = SPECIAL.get(name) or (
            inputs_text(body or ""), result_text(body or ""))
        rows.append(f"| `{name}` | {forms_of(group)} | {kotlin_words(text_in)} | "
                    f"{kotlin_words(text_out)} |")
        c_list = ", ".join(f"`{c}`" for c in sorted({c for f in group for c in f.c_names}))
        blocks.append(f"### {name}\n\n**In plain words:** {words}\n\n"
                      f"**Forms:** {forms_of(group)}. **C function:** {c_list}.\n")
    omitted = sorted({k for k in reference if camel_key(k) not in {camel_key(n) for n in groups}})
    text = "\n".join(rows) + "\n\n" + "\n".join(blocks)
    return text + "\nNot in this language: " + ", ".join(omitted) + "\n"


def not_in_package(tsv: str) -> str:
    """Write the page text for the C functions that this package does not have."""
    rows = [line.split("\t") for line in tsv.splitlines() if line]
    lines = ["### C functions that this package does not have", ""]
    lines += [f"- `{n}`: {r}" for n, r in rows]
    return "\n".join(lines) + "\n"


def page_text(funcs: list[Function], tsv: str) -> str:
    """Write the page with the generated block between the two marker comments."""
    old = PAGE.read_text(encoding="utf-8")
    reference = sections_of(REFERENCE.read_text(encoding="utf-8"))
    block = table_and_sections(funcs, reference) + "\n" + not_in_package(tsv)
    start, stop = old.index(BEGIN), old.index(END)
    return old[: start + len(BEGIN)] + "\n\n" + block + "\n" + old[stop:]


def outputs() -> dict[Path, str]:
    """Build the text of every file that this tool writes."""
    funcs = parse_functions(JAVA.read_text(encoding="utf-8"))
    tsv = tsv_text(funcs)
    files = {OUT / "Functions.kt": functions_file(funcs), OUT / "Types.kt": types_file(),
             TSV: tsv}
    if PAGE.exists() and BEGIN in PAGE.read_text(encoding="utf-8"):
        files[PAGE] = page_text(funcs, tsv)
    return files


def main() -> int:
    """Write the files, or with `--check` compare them and report a difference."""
    files = outputs()
    if sys.argv[1:] == ["--check"]:
        bad = [p for p, t in files.items() if not p.exists() or p.read_text("utf-8") != t]
        for path in bad:
            sys.stderr.write(f"gen_kotlin: {path.relative_to(ROOT)} differs\n")
        return int(bool(bad))
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
