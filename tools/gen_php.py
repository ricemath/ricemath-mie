"""Generate the PHP package sources and the function table of its page from the C headers.

Run: python3 -I tools/gen_php.py          (write the files)
     python3 -I tools/gen_php.py --check  (compare the files with the headers)
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_mie.h", "capi/include/ricemath_mie_uncertain.h")
DECLARATIONS = "php/src/declarations.h"
WRAPPER = "php/src/Mie.php"
PAGE = "php/README.md"
SKIPPED = "php/not-in-this-package.tsv"
FUNCTIONS_PAGE = "docs/pages/functions.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
MEASURED_COMPLEX_OUT = "Support::measuredComplexOut($out[0])"
NOTICE = "DO NOT EDIT: written by tools/gen_php.py from the C headers."

PROTOTYPE = re.compile(
    r"^(?P<ret>[\w ]+?)\s*(?P<star>\*?)\s*(?P<name>rm_mie_\w+)\((?P<args>.*)\);$")
INOUT = re.compile(r"(\d+) inputs?, (\d+) outputs?")
UNITS = {
    "x": "size parameter (no unit)",
    "m": "relative refractive index (no unit)",
    "mu": "cosine of the angle (no unit)",
    "g": "asymmetry (no unit)",
    "u": "number from 0 to 1 (no unit)",
    "radius": "length (same unit as the wavelength)",
    "wavelength": "length (same unit as the radius)",
    "n_medium": "refractive index of the medium (no unit)",
    "q": "efficiency (no unit)",
    "q_ext": "efficiency (no unit)",
    "c": "cross section (area, the length unit squared)",
    "density": "mass density",
    "xs": "list of size parameters (no unit)",
    "weights": "list of weights (no unit)",
    "code": "status code of the C library (no unit)",
    "note": "note of a result (no unit)",
    "values": "list of input values (units of the function)",
    "std_devs": "list of standard deviations (units of the inputs)",
}
RESULT_UNITS = {
    "cross_section": "cross section (area, the length unit squared)",
    "size_parameter": "size parameter (no unit)",
    "radius_from_size_parameter": "length (same unit as the wavelength)",
    "wavelength_from_size_parameter": "length (same unit as the radius)",
    "mass_extinction_coefficient": "area per mass",
    "error_kind": "kind of the error (`ErrorKind`)",
    "error_kind_name": "name of the kind (text)",
    "version": "version of the library (text)",
    "note_text": "text of the note (text)",
    "relative_index": "relative refractive index (no unit)",
    "terms": "count (no unit)",
    "work_len": "count (no unit)",
}


@dataclass(frozen=True)
class Param:
    """One C parameter: the type text and the name."""

    ctype: str
    name: str


@dataclass(frozen=True)
class Func:
    """One C function of the headers."""

    cname: str
    ret: str
    params: tuple[Param, ...]
    doc: str
    shape: tuple[int, int]


def camel(text: str) -> str:
    """Turn a snake_case name into lowerCamelCase."""
    first, *rest = text.split("_")
    return first + "".join(p[:1].upper() + p[1:] for p in rest)


def strip_comments(text: str) -> str:
    """Remove block comments and preprocessor lines."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    return "\n".join(ln for ln in text.splitlines() if not ln.lstrip().startswith("#"))


def read_text(path: str) -> str:
    """Read one repository file."""
    return (ROOT / path).read_text(encoding="utf-8")


def typedefs() -> list[str]:
    """Collect each struct typedef once, in header order."""
    seen: dict[str, str] = {}
    for header in HEADERS:
        body = strip_comments(read_text(header))
        for block in re.findall(r"typedef struct[^{;]*\{.*?\}\s*\w+;", body, flags=re.DOTALL):
            name = re.search(r"(\w+);$", block)
            if name and name[1] not in seen:
                seen[name[1]] = " ".join(block.split())
    return list(seen.values())


def split_params(text: str) -> tuple[Param, ...]:
    """Split the argument text of a prototype."""
    if text.strip() in ("", "void"):
        return ()
    out = []
    for part in text.split(","):
        match = re.match(r"^\s*(.*?)(\w+)\s*$", part)
        if match is None:
            message = f"cannot read parameter: {part}"
            raise ValueError(message)
        out.append(Param(" ".join(match[1].split()), match[2]))
    return tuple(out)


def functions() -> list[Func]:
    """Read every function prototype with the comment line before it."""
    found: dict[str, Func] = {}
    for header in HEADERS:
        doc = ""
        for line in read_text(header).splitlines():
            single = re.match(r"^/\* (.*) \*/$", line)
            if single:
                doc = single[1]
                continue
            match = PROTOTYPE.match(line)
            if match and match["name"] not in found:
                ret = (match["ret"] + (" *" if match["star"] else "")).strip()
                shape = INOUT.search(doc)
                dims = (int(shape[1]), int(shape[2])) if shape else (0, 0)
                found[match["name"]] = Func(
                    match["name"], ret, split_params(match["args"]), doc, dims)
            doc = ""
    return list(found.values())


def declarations(funcs: list[Func]) -> str:
    """Write the C text for FFI::cdef: types first, then functions, no preprocessor lines."""
    lines = [f"/* {NOTICE} */", "/* C declarations for FFI::cdef. */", *typedefs()]
    skip = skipped()
    for func in funcs:
        if func.cname in skip:
            continue
        args = ", ".join(f"{p.ctype}{'' if p.ctype.endswith('*') else ' '}{p.name}"
                         for p in func.params) or "void"
        sep = "" if func.ret.endswith("*") else " "
        lines.append(f"{func.ret}{sep}{func.cname}({args});")
    return "\n".join(lines) + "\n"


def skipped() -> dict[str, str]:
    """Read the functions that this package does not wrap."""
    path = ROOT / SKIPPED
    if not path.exists():
        return {}
    out = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            out[name] = reason
    return out


def split_name(cname: str) -> tuple[str, str]:
    """Return the base name and the form: plain, f32, u, f32_u or propagate."""
    base = cname.removeprefix("rm_mie_")
    for suffix, form in (("_f32_u", "f32_u"), ("_u", "u"), ("_propagate", "propagate"),
                         ("_f32", "f32")):
        if base.endswith(suffix):
            return base.removesuffix(suffix), form
    return base, "plain"


def method_name(func: Func) -> str:
    """Give the PHP method name of a C function."""
    base, form = split_name(func.cname)
    suffix = {"plain": "", "f32": "F32", "u": "U", "f32_u": "F32U", "propagate": "Propagate"}
    return camel(base) + suffix[form]


def is_f32(func: Func) -> bool:
    """Tell whether the function takes single precision numbers."""
    return split_name(func.cname)[1] in ("f32", "f32_u")


def php_type(param: Param) -> str:
    """Give the PHP parameter type of a C parameter."""
    kinds = {"rm_measured": "Measured", "rm_measured_f32": "Measured",
             "rm_measured_complex": "MeasuredComplex", "rm_measured_complex_f32": "MeasuredComplex",
             "rm_mie_complex": "Complex", "rm_mie_complex_f32": "Complex"}
    if param.ctype in kinds:
        return kinds[param.ctype]
    if param.ctype.startswith("const ") and param.ctype.endswith("*"):
        return "array"
    return "float"


def unsupported(func: Func) -> NoReturn:
    """Stop with a clear message for a signature that has no template."""
    message = (f"gen_php: no template for {func.cname}; add a template or a line in "
              f"{SKIPPED}")
    raise SystemExit(message)


@dataclass
class Body:
    """The pieces of one wrapper method."""

    params: list[str]
    prep: list[str]
    args: list[str]
    out_type: str = ""
    ret_type: str = ""
    ret_expr: str = ""


def ffi_type(param: Param) -> str:
    """Name the C type of an array of the elements that param points to."""
    return param.ctype.removeprefix("const ").rstrip(" *")


def add_input(body: Body, param: Param, *, f32: bool) -> None:
    """Add one plain input parameter to the body."""
    kind = php_type(param)
    var = "$" + camel(param.name)
    body.params.append(f"{kind} {var}")
    if kind == "Complex":
        body.args.append(f"Support::complex($ffi, {var}, {str(f32).lower()})")
    elif kind == "array":
        body.prep.append(f"{var}C = Support::reals($ffi, {var}, {str(f32).lower()});")
        body.args.extend([f"{var}C", f"count({var})"])
    elif kind in ("Measured", "MeasuredComplex"):
        method = "measured" if kind == "Measured" else "measuredComplex"
        body.args.append(f"Support::{method}($ffi, '{param.ctype}', {var})")
    else:
        body.args.append(var)


def out_info(param: Param) -> tuple[str, str, str]:
    """Return the C element type, the PHP return type and the return expression."""
    ctype = ffi_type(param)
    table = {
        "double": ("float", "$out[0]"), "float": ("float", "$out[0]"),
        "size_t": ("int", "$out[0]"),
        "rm_mie_complex": ("Complex", "Support::complexOut($out[0])"),
        "rm_mie_complex_f32": ("Complex", "Support::complexOut($out[0])"),
        "rm_measured_out": ("MeasuredResult", "Support::measuredOut($out[0])"),
        "rm_measured_out_f32": ("MeasuredResult", "Support::measuredOut($out[0])"),
        "rm_measured_complex_out": ("MeasuredComplexResult", MEASURED_COMPLEX_OUT),
        "rm_measured_complex_out_f32": ("MeasuredComplexResult", MEASURED_COMPLEX_OUT),
    }
    if ctype not in table:
        message = f"gen_php: unknown output type {ctype}"
        raise SystemExit(message)
    return ctype, *table[ctype]


def scalar_body(func: Func) -> Body:
    """Build the body of a call with plain inputs, one optional work buffer and one output."""
    body = Body([], [], [])
    f32 = is_f32(func)
    params = list(func.params[:-1])
    names = [p.name for p in params]
    work_from = ""
    for param in params:
        if param.name == "out":
            body.out_type, body.ret_type, body.ret_expr = out_info(param)
            body.args.append("$out")
        elif param.name == "work":
            body.args.extend(["$work", "$workLen"])
        elif param.name.endswith("_len"):
            continue
        else:
            add_input(body, param, f32=f32)
            if not work_from and php_type(param) in ("float", "array"):
                work_from = "$" + camel(param.name)
    if "work" in names:
        source = f"Support::maxOf({work_from})" if work_from.endswith("xs") else work_from
        body.prep.append(f"[$work, $workLen] = Support::work($ffi, {source}, {str(f32).lower()});")
    return body


METHOD = """    /** {doc} */
    public static function {name}({params}): {ret}
    {{
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
{prep}        $code = $ffi->{cname}({args});
        Support::check($ffi, $code, $detail);
{tail}    }}
"""


def render(func: Func, body: Body, tail: str) -> str:
    """Fill the method template."""
    prep = "".join(f"        {line}\n" for line in body.prep)
    return METHOD.format(
        doc=func.doc or func.cname, name=method_name(func), params=", ".join(body.params),
        ret=body.ret_type, prep=prep, cname=func.cname, args=", ".join([*body.args, "$detail"]),
        tail=tail)


def scalar_method(func: Func) -> str:
    """Write a method that returns one number, one complex number or one measured result."""
    body = scalar_body(func)
    body.prep.insert(0, f"$out = $ffi->new('{body.out_type}[1]');")
    return render(func, body, f"        return {body.ret_expr};\n")


def coefficient_method(func: Func) -> str:
    """Write the method of the four coefficient functions."""
    f32 = is_f32(func)
    flag = str(f32).lower()
    ctype = "rm_mie_complex_f32" if f32 else "rm_mie_complex"
    body = Body(["float $x", "Complex $m"], [], ["$x", f"Support::complex($ffi, $m, {flag})",
                                                  "$a", "$count", "$b", "$count", "$out"])
    body.ret_type = "Coefficients"
    body.prep = [f"$count = Support::termCount($ffi, $x, {flag});",
                 f"$a = $ffi->new('{ctype}[' . max(1, $count) . ']');",
                 f"$b = $ffi->new('{ctype}[' . max(1, $count) . ']');",
                 "$out = $ffi->new('size_t[1]');"]
    return render(func, body, "        return Support::coefficients($out[0], $a, $b);\n")


PROPAGATE = """    /** {doc} */
    public static function {name}(array $values, array $stdDevs, ?array $correlation = null): array
    {{
        $ffi = Library::ffi();
        $detail = $ffi->new('rm_mie_error_detail[1]');
        Support::propagateInputs($values, $stdDevs, {n_in});
        $v = Support::reals($ffi, $values, false);
        $s = Support::reals($ffi, $stdDevs, false);
        $corr = Support::correlation($ffi, $correlation, {n_in});
        $ov = $ffi->new('double[{n_out}]');
        $os = $ffi->new('double[{n_out}]');
        $on = $ffi->new('int32_t[{n_out}]');
        $og = $ffi->new('double[{n_grad}]');
        $code = $ffi->{cname}($v, $s, $corr, $ov, $os, $on, $og, $detail);
        Support::check($ffi, $code, $detail);
        return Support::propagated($ov, $os, $on, $og, {n_in});
    }}
"""


def propagate_method(func: Func) -> str:
    """Write the method of a propagate function."""
    n_in, n_out = func.shape
    return PROPAGATE.format(doc=func.doc or func.cname, name=method_name(func), n_in=n_in,
                            n_out=n_out, n_grad=n_in * n_out, cname=func.cname)


def special_method(func: Func) -> str | None:
    """Write the methods that have no error detail."""
    name = method_name(func)
    templates = {
        "errorKind": ("int $code", "ErrorKind",
                      "return ErrorKind::fromCode(Library::ffi()->rm_mie_error_kind($code));"),
        "errorKindName": ("int $code", "string",
                          "return Support::text(Library::ffi()->rm_mie_error_kind_name($code));"),
        "version": ("", "string", "return Support::text(Library::ffi()->rm_mie_version());"),
        "noteText": ("int $note", "string",
                     "return Support::text(Library::ffi()->rm_mie_note_text($note));"),
    }
    if name not in templates:
        return None
    params, ret, line = templates[name]
    return (f"    /** {func.doc} */\n    public static function {name}({params}): {ret}\n"
            f"    {{\n        {line}\n    }}\n")


def method(func: Func) -> str:
    """Pick the template for a function."""
    special = special_method(func)
    if special:
        return special
    form = split_name(func.cname)[1]
    base = split_name(func.cname)[0]
    if form == "propagate":
        return propagate_method(func)
    if base in ("coefficients", "internal_coefficients"):
        return coefficient_method(func)
    names = [p.name for p in func.params]
    if names[-1] != "detail" or "out" not in names:
        unsupported(func)
    return scalar_method(func)


def wrapper(funcs: list[Func]) -> str:
    """Write the generated wrapper class."""
    skip = skipped()
    parts = [method(f) for f in funcs if f.cname not in skip]
    head = (f"<?php\n// {NOTICE}\n\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Mie;\n\n"
            "/** Static wrapper of every function of the C library. */\nfinal class Mie\n{\n")
    return head + "\n".join(parts) + "}\n"


def signature(func: Func) -> str:
    """Write the PHP call of a function for the page."""
    text = method(func)
    match = re.search(r"public static function (\w+\(.*\): \w+)", text)
    return f"Mie::{match[1]}" if match else method_name(func)


def plain_words() -> dict[str, str]:
    """Read the shared In plain words paragraph of each function."""
    text = read_text(FUNCTIONS_PAGE)
    found = {}
    for heading, body in re.findall(r"^### ([^\n]+)\n(.*?)(?=^#{1,3} |\Z)", text,
                                    flags=re.MULTILINE | re.DOTALL):
        match = re.search(r"\*\*In plain words:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*|#)[^\n]+)*)",
                          body)
        if match:
            found[heading.strip("` ")] = match[1].strip()
    return found


def unit_text(names: list[str], table: dict[str, str]) -> str:
    """Join the units of the inputs for one table line."""
    return ", ".join(f"`{camel(n)}`: {table.get(n, 'number (no unit)')}" for n in names)


def table_line(base: str, group: list[Func]) -> str:
    """Write one table line for a base function and its related forms."""
    first = next(f for f in group if split_name(f.cname)[1] in ("plain", "f32", "u", "propagate"))
    inputs = [p.name for p in first.params
              if p.name not in ("out", "detail", "work", "work_len", "a", "b", "a_len", "b_len",
                                "xs_len", "weights_len", "values", "std_devs", "correlation")
              and not p.name.startswith("out_")]
    if split_name(first.cname)[1] == "propagate":
        inputs = ["values", "std_devs"]
    forms = ", ".join(f"`{method_name(f)}`" for f in group)
    result = RESULT_UNITS.get(base, "number (no unit)")
    return f"| `{camel(base)}` | {unit_text(inputs, UNITS)} | {result} | {forms} |"


def page_region(funcs: list[Func]) -> str:
    """Write the generated part of the page: the table and the reference sections."""
    skip = skipped()
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        groups.setdefault(split_name(func.cname)[0], []).append(func)
    lines = ["| Function | Inputs (units) | Result (unit) | PHP methods |", "|---|---|---|---|"]
    for base, group in groups.items():
        live = [f for f in group if f.cname not in skip]
        if live:
            lines.append(table_line(base, live))
        lines.extend(f"| `{camel(base)}` | | not in this package: {skip[f.cname]} | |"
                     for f in group if f.cname in skip)
    return "\n".join(lines) + "\n\n" + sections(funcs, skip)


def sections(funcs: list[Func], skip: dict[str, str]) -> str:
    """Write one reference section for each shared function name that PHP has."""
    words = plain_words()
    keyed = {n.replace("_", "").lower(): n for n in words}
    out = []
    done = set()
    for func in funcs:
        form = split_name(func.cname)[1]
        if form in ("f32", "f32_u") or func.cname in skip:
            continue
        name = method_name(func)
        key = name.lower()
        if key in keyed:
            done.add(keyed[key])
            out.append(f"### {name}\n\n**In plain words:** {words[keyed[key]]}\n\n"
                       f"**PHP:** `{signature(func)}`\n")
    missing = [n for n in words if n not in done]
    out.append("Not in this language: " + ", ".join(missing) + "\n")
    return "\n".join(out)


def update_page(region: str) -> str:
    """Return the page text with the generated region in place."""
    text = read_text(PAGE)
    head, _, rest = text.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n{region}{END}{tail}"


def outputs() -> dict[str, str]:
    """Compute every generated file."""
    funcs = functions()
    files = {DECLARATIONS: declarations(funcs), WRAPPER: wrapper(funcs)}
    if BEGIN in read_text(PAGE):
        files[PAGE] = update_page(page_region(funcs))
    return files


def main(argv: list[str]) -> int:
    """Write the generated files, or compare them with --check."""
    files = outputs()
    if argv == ["--check"]:
        stale = [p for p, t in files.items() if read_text(p) != t]
        if stale:
            print("gen_php: stale generated files: " + ", ".join(stale))
            return 1
        print("gen_php: OK")
        return 0
    for path, text in files.items():
        (ROOT / path).write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
