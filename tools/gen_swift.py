"""Generate the Swift wrapper files and the function table of the Swift page from the C headers."""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (ROOT / "capi/include/ricemath_mie.h", ROOT / "capi/include/ricemath_mie_uncertain.h")
OUT = ROOT / "swift/Sources/RiceMathMie"
PAGE = ROOT / "swift/README.md"
REFERENCE = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- swift-functions:begin -->"
END = "<!-- swift-functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
HAND_WRITTEN = {"rm_mie_error_kind", "rm_mie_error_kind_name", "rm_mie_version", "rm_mie_note_text"}

IN_TYPES = {
    "double": "Double",
    "float": "Float",
    "rm_mie_complex": "Complex",
    "rm_mie_complex_f32": "ComplexF32",
    "rm_measured": "Measured",
    "rm_measured_f32": "MeasuredF32",
    "rm_measured_complex": "MeasuredComplex",
    "rm_measured_complex_f32": "MeasuredComplexF32",
}
NEEDS_C = {"rm_mie_complex", "rm_mie_complex_f32"} | {k for k in IN_TYPES if "measured" in k}
# C pointer type: (Swift result type, Swift expression of the result from the variable out).
OUT_TYPES = {
    "size_t *": ("Int", "out"),
    "double *": ("Double", "out"),
    "float *": ("Float", "out"),
    "rm_mie_complex *": ("Complex", "Complex(out)"),
    "rm_mie_complex_f32 *": ("ComplexF32", "ComplexF32(out)"),
    "rm_measured_out *": ("MeasuredResult", "MeasuredResult(out)"),
    "rm_measured_out_f32 *": ("MeasuredResultF32", "MeasuredResultF32(out)"),
    "rm_measured_complex_out *": ("MeasuredComplexResult", "MeasuredComplexResult(out)"),
    "rm_measured_complex_out_f32 *": (
        "MeasuredComplexResultF32",
        "MeasuredComplexResultF32(out)",
    ),
}
EXTRA_ROWS = (
    ("version", "Function", "none", "A string with the library version."),
    ("noteText", "Function", "`note`: the note code", "The text of the note, or nil for 0."),
)
RESULT_OVERRIDES = {
    "coefficients": "A `Coefficients` value: the arrays `a` and `b`, from order 1.",
    "internal_coefficients": "A `Coefficients` value: the arrays `a` and `b` of the internal "
    "field, from order 1.",
}
FUNCTION = re.compile(r"^(?:const char \*|int32_t )(rm_mie_\w+)\((.*)\);$")
SECTION = re.compile(r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", re.MULTILINE | re.DOTALL)
COUNTS = re.compile(r": (\d+) inputs?, (\d+) outputs?")


@dataclass
class Func:
    """One C function: its name, its typed arguments and its header comment."""

    name: str
    params: list[tuple[str, str]]
    doc: str
    swift: str = field(default="")
    signature: str = field(default="")
    names: list[str] = field(default_factory=list)


def camel(snake: str) -> str:
    """Return the lower camel case form of a snake case name."""
    head, *tail = snake.split("_")
    return head + "".join(part.capitalize() for part in tail)


def norm_type(ctype: str) -> str:
    """Return a C type without const and with one space before a star."""
    return re.sub(r"\s*\*", " *", ctype.replace("const ", "")).strip()


def parse_headers() -> list[Func]:
    """Read every function declaration of the two headers."""
    funcs: list[Func] = []
    for header in HEADERS:
        lines = header.read_text(encoding="utf-8").splitlines()
        for number, line in enumerate(lines):
            match = FUNCTION.match(line)
            if not match:
                continue
            raw = match[2]
            items = [] if raw == "void" else raw.split(", ")
            params = []
            for item in items:
                parts = re.match(r"^(.*?[\s*])(\w+)$", item.strip())
                if parts is None:
                    message = f"cannot parse parameter: {item!r}"
                    raise ValueError(message)
                params.append((norm_type(parts[1]), parts[2]))
            doc = ""
            before = lines[number - 1].strip() if number else ""
            if before.startswith("/*") and before.endswith("*/"):
                doc = before[2:-2].strip()
            funcs.append(Func(match[1], params, doc))
    names = {f.name for f in funcs}
    return [f for f in funcs if not number_form(f.name, names)]


def number_form(name: str, names: set[str]) -> bool:
    """Tell whether a C name is a `_ratio` or `_i64` form of another C function."""
    return name.endswith(("_ratio", "_i64")) and name.rsplit("_", 1)[0] in names


def split_name(cname: str) -> tuple[str, str]:
    """Return the base name of a C function and its form: plain, f32, u or propagate."""
    base = cname.removeprefix("rm_mie_")
    for suffix, form in (("_f32_u", "f32u"), ("_propagate", "propagate"), ("_f32", "f32"),
                         ("_u", "u")):
        if base.endswith(suffix):
            return base.removesuffix(suffix), form
    return base, "plain"


def swift_name(base: str, form: str) -> str:
    """Return the Swift function name of a base name and a form."""
    suffix = {"u": "U", "f32u": "U", "propagate": "Propagate"}.get(form, "")
    return camel(base) + suffix


def work_expression(names: list[str]) -> str:
    """Return the Swift call that gives the length of the work buffer."""
    return "workLen(xs.max() ?? 1)" if "xs" in names else "workLen(x)"


def body_parts(fn: Func) -> tuple[list[str], list[str], list[str]]:
    """Return the Swift parameters, the setup lines and the C arguments of a call."""
    names = [n for _, n in fn.params]
    sig: list[str] = []
    pre: list[str] = []
    args: list[str] = []
    index = 0
    while index < len(fn.params):
        ctype, name = fn.params[index]
        step = 1
        if name == "detail":
            args.append("&detail")
        elif name == "out":
            args.append("&out")
        elif name == "work":
            elem = ctype.removesuffix(" *")
            pre += [f"let workCount = try {work_expression(names)}",
                    f"var work = [{elem}](repeating: {elem}(), count: workCount)"]
            args += ["&work", "work.count"]
            step = 2
        elif name == "a":
            elem = ctype.removesuffix(" *")
            pre += ["let termCount = try terms(x)"]
            pre += [f"var {v} = [{elem}](repeating: {elem}(), count: termCount)" for v in "ab"]
            args += ["&a", "a.count", "&b", "b.count"]
            step = 4
        elif ctype in ("double *", "float *") and name in ("xs", "weights"):
            sig.append(f"_ {name}: [{'Double' if ctype[0] == 'd' else 'Float'}]")
            args += [name, f"{name}.count"]
            step = 2
        else:
            sig.append(f"_ {camel(name)}: {IN_TYPES[ctype]}")
            args.append(f"{camel(name)}.c" if ctype in NEEDS_C else camel(name))
        index += step
    return sig, pre, args


def emit_call(fn: Func) -> Func:
    """Write the Swift function for one scalar or measured C function."""
    base, form = split_name(fn.name)
    fn.swift = swift_name(base, form)
    sig, pre, args = body_parts(fn)
    out_type = next(t for t, n in fn.params if n == "out")
    result, expr = OUT_TYPES[out_type]
    names = [n for _, n in fn.params]
    if "a" in names:
        single = "f32" in out_type or "f32" in fn.name
        kind, elem = ("CoefficientsF32", "ComplexF32") if single else ("Coefficients", "Complex")
        result = kind
        expr = (f"{kind}(a: a.prefix(out).map {{ {elem}($0) }}, "
                f"b: b.prefix(out).map {{ {elem}($0) }})")
        out_type = "size_t *"
    init = f"{result}()" if result in ("Int", "Double", "Float") else (
        f"{out_type.removesuffix(' *')}()")
    head = f"public func {fn.swift}({', '.join(sig)}) throws -> {result}"
    body = ["    var detail = rm_mie_error_detail()", *(f"    {p}" for p in pre),
            f"    var out = {init}",
            f"    let code = {fn.name}({', '.join(args)})",
            "    try check(code, detail)",
            f"    return {expr}"]
    fn.signature = head.removeprefix("public func ")
    fn.names = [item.split(":")[0].removeprefix("_ ") for item in sig]
    doc = f"/// {fn.doc}\n" if fn.doc else ""
    fn.doc = doc + head + " {\n" + "\n".join(body) + "\n}\n"
    return fn


def emit_propagate(fn: Func, counts: tuple[int, int]) -> Func:
    """Write the Swift function for one propagate call."""
    inputs, outputs = counts
    fn.swift = swift_name(*split_name(fn.name))
    head = (f"public func {fn.swift}(_ values: [Double], _ stdDevs: [Double], "
            "correlation: [Double]? = nil) throws -> PropagateResult")
    fn.signature = head.removeprefix("public func ")
    call = [f"code = {fn.name}(values, stdDevs, {{}}, &outValues, &outStdDevs,",
            "    &outNotes, &gradient, &detail)"]
    lines = [f"/// {fn.doc}", head + " {",
             f"    try checkPropagate(values, stdDevs, correlation, inputs: {inputs})",
             "    var detail = rm_mie_error_detail()",
             f"    var outValues = [Double](repeating: 0, count: {outputs})",
             f"    var outStdDevs = [Double](repeating: 0, count: {outputs})",
             f"    var outNotes = [Int32](repeating: 0, count: {outputs})",
             f"    var gradient = [Double](repeating: 0, count: {outputs * inputs})",
             "    let code: Int32",
             "    if let correlation {",
             "        " + call[0].format("correlation"), "    " + call[1],
             "    } else {",
             "        " + call[0].format("nil"), "    " + call[1],
             "    }",
             "    try check(code, detail)",
             "    return PropagateResult(values: outValues, stdDevs: outStdDevs,",
             "                           notes: outNotes, gradient: gradient)",
             "}"]
    fn.doc = "\n".join(lines) + "\n"
    return fn


def propagate_counts(text: str) -> dict[str, tuple[int, int]]:
    """Read the input and output counts from the comments of the propagate functions."""
    counts: dict[str, tuple[int, int]] = {}
    lines = text.splitlines()
    for number, line in enumerate(lines):
        match = FUNCTION.match(line)
        found = COUNTS.search(lines[number - 1]) if match and number else None
        if match and found:
            counts[match[1]] = (int(found[1]), int(found[2]))
    return counts


def reference_sections() -> dict[str, str]:
    """Read the sections of the shared function reference by name."""
    text = REFERENCE.read_text(encoding="utf-8")
    return {name.strip("` "): body for name, body in SECTION.findall(text)}


def plain_words(body: str) -> str:
    """Return the plain-words paragraph of a section."""
    match = re.search(r"\*\*In plain words:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*|#)[^\n]+)*)", body)
    return match[1].strip() if match else ""


def input_cells(body: str, names: list[str]) -> str:
    """Return the inputs of a section as one table cell, with the Swift argument names."""
    part = body.split("**Inputs:**", 1)[-1].split("**Result:**", 1)[0]
    texts = []
    for line in part.splitlines():
        match = re.match(r"- `(\w+)`: ([^;.]*)", line)
        if match and match[1] != "work":
            texts.append(match[2].strip())
    items = [f"`{name}`: {text}" for name, text in zip(names, texts, strict=False)]
    return rust_words("; ".join(items)) if items else "none"


def rust_words(text: str) -> str:
    """Replace the names of Rust types with the Swift types."""
    pairs = (("A `usize`", "An `Int`"), ("`usize`", "`Int`"), ("`f64`", "`Double`"),
             ("`f32`", "`Float`"), (" No work slice is needed.", ""), ("slices", "arrays"),
             ("slice", "array"))
    for rust, swift in pairs:
        text = text.replace(rust, swift)
    return re.sub(r"\b([a-z]+(?:_[a-z0-9]+)+)\b", lambda m: camel(m[1]), text)


def result_cell(body: str, base: str) -> str:
    """Return the result of a section as one table cell."""
    part = body.split("**Result:**", 1)[-1].strip().split("\n\n", 1)[0]
    cell = RESULT_OVERRIDES.get(base, " ".join(part.split()).replace("|", "/"))
    return rust_words(cell)


def build_functions() -> list[Func]:
    """Parse the headers and write the Swift text of each function."""
    counts: dict[str, tuple[int, int]] = {}
    for header in HEADERS:
        counts.update(propagate_counts(header.read_text(encoding="utf-8")))
    result = []
    for fn in parse_headers():
        if fn.name in HAND_WRITTEN:
            continue
        if split_name(fn.name)[1] == "propagate":
            result.append(emit_propagate(fn, counts[fn.name]))
        else:
            result.append(emit_call(fn))
    return result


def source_files(funcs: list[Func]) -> dict[Path, str]:
    """Return the generated Swift files."""
    plain = [f for f in funcs if split_name(f.name)[1] in ("plain", "f32")]
    measured = [f for f in funcs if f not in plain]
    files = {}
    for name, group in (("Functions.swift", plain), ("Measured.swift", measured)):
        files[OUT / name] = (BANNER + "\nimport CRiceMathMie\n\n"
                             + "\n".join(f.doc for f in group))
    return files


def page_block(funcs: list[Func]) -> str:
    """Return the table, the omission line and the reference sections of the page."""
    ref = reference_sections()
    rows: dict[str, dict[str, Func]] = {}
    for fn in funcs:
        base, form = split_name(fn.name)
        rows.setdefault(base, {})[form] = fn
    table = ["| Function | Forms | Inputs | Result |", "|---|---|---|---|"]
    sections: list[str] = []
    used: set[str] = set()
    for base, forms in rows.items():
        body = ref[base]
        names = ["Double", "Float"] if "f32" in forms else ["Double"]
        names += ["Measured (`U`)"] if "u" in forms else []
        names += ["Propagate"] if "propagate" in forms else []
        cells = input_cells(body, forms["plain"].names)
        result = result_cell(body, base)
        table.append(f"| `{camel(base)}` | {', '.join(names)} | {cells} | {result} |")
        for form, suffix in (("plain", ""), ("u", "_u"), ("propagate", "_propagate")):
            if form in forms:
                used.add(base + suffix)
                sections.append(f"### {swift_name(base, form)}\n\n**In plain words:** "
                                f"{plain_words(ref[base + suffix])}\n\n"
                                f"**Swift:** `{forms[form].signature}`\n")
    table += [f"| `{n}` | {f} | {i} | {o} |" for n, f, i, o in EXTRA_ROWS]
    omitted = [name for name in ref if name not in used]
    missing = ("Not in this language: " + ", ".join(omitted)
               + "\n\nThese names are generic Rust helpers or Rust batch calls. "
               "The C library has no function for them.")
    return "\n".join([BEGIN, *table, "", missing, "", *sections, END])


def page_text(funcs: list[Func]) -> str:
    """Return the page with the generated block in place."""
    text = PAGE.read_text(encoding="utf-8")
    start, _, rest = text.partition(BEGIN)
    _, _, tail = rest.partition(END)
    if not tail:
        error = f"{PAGE} has no pair of markers {BEGIN} and {END}"
        raise SystemExit(error)
    return start + page_block(funcs) + tail


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check report each file that differs."""
    funcs = build_functions()
    files = source_files(funcs)
    files[PAGE] = page_text(funcs)
    stale = [p for p, text in files.items() if not p.exists()
             or p.read_text(encoding="utf-8") != text]
    if argv == ["--check"]:
        for path in stale:
            print(f"gen_swift: {path.relative_to(ROOT)} differs; run python3 -I tools/gen_swift.py")
        return int(bool(stale))
    for path in stale:
        path.write_text(files[path], encoding="utf-8")
        print(f"gen_swift: wrote {path.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
