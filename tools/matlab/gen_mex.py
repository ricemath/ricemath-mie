"""Writes matlab/generated/ (the MEX gateway table and the ricemath.mie wrappers) from the C header.

python3 -I tools/matlab/gen_mex.py           write the files
python3 -I tools/matlab/gen_mex.py --check   regenerate in memory; fail with a diff
python3 -I tools/matlab/gen_mex.py --list    print the bound functions
python3 -I tools/matlab/gen_mex.py --list-skipped   print the functions left out, with the reason
"""

import difflib
import re
import sys
from pathlib import Path
from typing import TypedDict

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_mie.h"
UNCERTAIN_HEADER = ROOT / "capi" / "include" / "ricemath_mie_uncertain.h"
PROPAGATE = re.compile(r"/\* (\w+): (\d+) inputs, (\d+) outputs?\. \*/")
OUT = ROOT / "matlab" / "generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
DECL = re.compile(r"/\* (.*) \*/\nint32_t rm_mie_(\w+)\((.*)\);")
UNITS = {
    "x": "dimensionless size parameter, 2*pi*radius*n_medium/wavelength",
    "m": "complex refractive index of the particle relative to the medium, dimensionless",
    "mu": "cosine of the scattering angle, dimensionless, in [-1, 1]",
    "g": "asymmetry parameter, dimensionless, in (-1, 1)",
    "u": "uniform sample, dimensionless, in [0, 1]",
    "radius": "particle radius, in the unit of wavelength",
    "wavelength": "wavelength in vacuum, in the unit of radius",
    "n_medium": "refractive index of the medium, dimensionless",
    "q": "efficiency, dimensionless",
    "q_ext": "extinction efficiency, dimensionless",
    "c": "cross section, in the square of the unit of radius",
    "density": "particle density, in the unit that the result needs",
}
ARG = re.compile(r"^(?:const )?(\w+) (\*?)(\w+)$")


class Function(TypedDict):
    """A C export and the arguments needed by its MATLAB wrapper."""

    name: str
    doc: str
    args: list[list[str]]
    out: str
    mode: str


def arguments(params: str) -> tuple[str, str, str | None]:
    """Classify parameters, retaining the reason for any unsupported argument."""
    kinds, reason, out = "", "", None
    for raw in params.split(", "):
        kind = ARG.match(raw)
        if raw.startswith("const "):
            kinds += "v:" + kind.group(3) + ","
        elif ("_len" in raw or raw == "rm_mie_error_detail *detail"
              or (kind and kind.group(2) == "*" and kind.group(3) in {"a", "b", "work"})):
            continue
        elif kind and kind.group(2) == "*" and kind.group(3) == "out":
            out = kind.group(1)
        elif kind and kind.group(1) in {"double", "rm_mie_complex"}:
            kinds += ("r:" if kind.group(1) == "double" else "c:") + kind.group(3) + ","
        else:
            reason = "argument form " + raw
    return kinds, reason, out


def parse() -> tuple[list[Function], list[tuple[str, str]]]:
    """Return (bound, skipped): bound is a list of dicts, skipped a list of (name, reason)."""
    text = HEADER.read_text(encoding="utf-8")
    decls = {name: (doc, params) for doc, name, params in DECL.findall(text)}
    bound, skipped = [], []
    for name, (doc, params) in decls.items():
        if name.endswith("_f32") or name == "error_kind":
            continue
        if name + "_f32" not in decls:
            skipped.append((name, "no _f32 twin"))
            continue
        kinds, reason, out = arguments(params)
        if reason:
            skipped.append((name, reason))
        elif out is None:
            skipped.append((name, "no out argument"))
        else:
            args = [k.split(":") for k in kinds.rstrip(",").split(",")]
            bound.append({"name": name, "doc": doc, "args": args, "out": out,
                          "mode": "pair" if "*a," in params else
                          "mean" if "const " in params else
                          "work" if "*work," in params else "scalar"})
    return bound, skipped


def adapter(fn: Function, suffix: str) -> str:
    """C adapter with one calling form for both precisions: it reads and writes doubles."""
    single = suffix == "_f32"
    real, cpx = ("float", "rm_mie_complex_f32") if single else ("double", "rm_mie_complex")
    call, k = [], 0
    setup = ["    (void)v;", "    (void)buffers;"]
    cleanup = []
    for kind, name in fn["args"]:
        if kind == "r":
            call.append(f"({real})a[{k}]")
            k += 1
        elif kind == "v":
            setup += [f"    const size_t {name}_len = mxGetNumberOfElements(v[{len(call) // 2}]);",
                      f"    {real} *{name} = rmx_vector(v[{len(call) // 2}], sizeof({real}));"]
            cleanup.append(f"    mxFree({name});")
            call.extend([name, name + "_len"])
        else:
            call.append(f"({cpx}){{({real})a[{k}], ({real})a[{k + 1}]}}")
            k += 2
    if fn["mode"] != "scalar":
        count_fn = "terms" if fn["mode"] == "pair" else "work_len"
        x = f"({real})a[0]"
        if fn["mode"] == "mean":
            setup += [f"    {real} largest = 0;",
                      "    for (size_t j = 0; j < xs_len; j++) {",
                      "        if (xs[j] > largest) { largest = xs[j]; }", "    }"]
            x = "largest"
        setup += ["    size_t n = 0;",
                  f"    const int32_t sized = rm_mie_{count_fn}{suffix}({x}, &n, d);"]
        if fn["mode"] == "mean":
            # Let the core validate slices before reporting a size-parameter error.
            setup += ["    if (sized != 0) { n = 0; }"]
        else:
            setup += ["    if (sized != 0) {", *["    " + c for c in cleanup],
                      "        return sized;", "    }"]
        for name in (["a_buf", "b_buf"] if fn["mode"] == "pair" else ["work"]):
            setup.append(f"    {cpx} *{name} = mxCalloc(n ? n : 1U, sizeof({cpx}));")
            call.extend([name, "n"])
            cleanup.append(f"    mxFree({name});")
    out_type = {"size_t": "size_t", "double": real, "rm_mie_complex": cpx}[fn["out"]]
    init = "{0.0, 0.0}" if fn["out"] == "rm_mie_complex" else "0"
    cast = "(double)" if single else ""
    store = {
        "size_t": "o[0] = (double)r;",
        "double": "o[0] = (double)r;",
        "rm_mie_complex": f"o[0] = {cast}r.re;\n        o[1] = {cast}r.im;",
    }[fn["out"]]
    if fn["mode"] == "pair":
        store += (f"\n        buffers[0] = rmx_column(a_buf, r, {int(single)});"
                  f"\n        buffers[1] = rmx_column(b_buf, r, {int(single)});")
    args = ", ".join([*call, "&r", "d"])
    return (
        f"static int32_t rmx_{fn['name']}{suffix}(const double *a, double *o, "
        "const mxArray *const *v, mxArray **buffers, rm_mie_error_detail *d)\n{\n"
        + "\n".join(setup) + "\n"
        f"    {out_type} r = {init};\n"
        f"    const int32_t c = rm_mie_{fn['name']}{suffix}({args});\n"
        f"    if (c == 0) {{\n        {store}\n    }}\n"
        + "\n".join(cleanup) + "\n    return c;\n}\n"
    )


def propagated() -> dict[str, tuple[int, int]]:
    """Return {name: (input slots, outputs)} of the C propagation exports."""
    text = UNCERTAIN_HEADER.read_text(encoding="utf-8")
    return {n: (int(i), int(o)) for n, i, o in PROPAGATE.findall(text)}


def slot_names(fn: Function) -> list[str]:
    """Names of the real input slots in call order; a complex input takes two."""
    names: list[str] = []
    for kind, arg in fn["args"]:
        names += [arg] if kind == "r" else [arg + "_re", arg + "_im"]
    return names


def measured_table(bound: list[Function]) -> list[str]:
    """Render the measured-input table for the functions that have a propagation export."""
    known = propagated()
    lines: list[str] = []
    rows: list[str] = []
    for fn in bound:
        n = fn["name"]
        if n not in known:
            continue
        names = slot_names(fn)
        if known[n][0] != len(names):
            raise SystemExit(f"{n}: propagation slots differ from the plain arguments")
        quoted = ", ".join(f'"{x}"' for x in names)
        lines.append(f"static const char *const rmx_names_{n}[] = {{{quoted}}};")
        rows.append(f'    {{"{n}", {len(names)}, {known[n][1]}, rmx_names_{n}, '
                    f"rm_mie_{n}_propagate}},")
    return [*lines, "static const rmx_mentry rmx_mtable[] = {", *rows, "};",
            "#define RMX_MCOUNT (sizeof rmx_mtable / sizeof rmx_mtable[0])"]


def table(bound: list[Function]) -> str:
    """Render the adapters and dispatch table for all bound exports."""
    lines = ["/* Generated by tools/matlab/gen_mex.py from capi/include/ricemath_mie.h. */",
             "/* Do not edit by hand. Include after the rmx_entry and rmx_mentry types. */"]
    for fn in bound:
        lines.extend((adapter(fn, ""), adapter(fn, "_f32")))
    lines.append("static const rmx_entry rmx_table[] = {")
    for fn in bound:
        kinds = "".join(a[0] for a in fn["args"])
        cplx = 1 if fn["out"] == "rm_mie_complex" else 0
        n = fn["name"]
        pair = int(fn["mode"] == "pair")
        lines.append(f'    {{"{n}", "{kinds}", {cplx}, {pair}, rmx_{n}, rmx_{n}_f32}},')
    lines.extend(("};", "#define RMX_COUNT (sizeof rmx_table / sizeof rmx_table[0])"))
    lines.extend(measured_table(bound))
    return "\n".join(lines) + "\n"


def wrapper(fn: Function) -> str:
    """Render a namespace wrapper with argument units and error help."""
    names = [a[1] for a in fn["args"]]
    sig = ", ".join(names)
    path = f"ricemath.mie.{fn['name']}"
    doc = fn["doc"].replace("`", "")
    output = "[a, b]" if fn["mode"] == "pair" else "out"
    lines = [
        f"function varargout = {fn['name']}({sig})",
        f"    % {fn['name'].upper()} {doc}",
        f"    %   {output} = {path}({sig})",
        "    %",
        ("    %   Inputs: scalar x and m; outputs a and b are complex column vectors."
         if fn["mode"] == "pair" else
         "    %   Inputs: real vectors xs and weights, scalar m; output is a scalar."
         if fn["mode"] == "mean" else
         "    %   Inputs: double or single arrays; scalars broadcast, the shape is kept."),
    ]
    for kind, arg in fn["args"]:
        unit = UNITS.get(arg, "dimensionless")
        lines.append(f"    %     {arg}  {unit}" + (" (complex)" if kind == "c" else ""))
    result = "complex columns a and b" if fn["mode"] == "pair" else (
        "complex" if fn["out"] == "rm_mie_complex" else "real")
    lines += [
        f"    %   Output: out  {result}, double, or single when an input is single.",
        "    %   Errors: ricemath:mie:invalid_input, ricemath:mie:no_value; the message names",
        "    %   the argument and the reason.",
        *(["    %   Measured input: in place of a number give a scalar struct with fields value",
           "    %   and std_dev; the result is then a struct with value, std_dev, gradient and",
           "    %   unavailable. Plain numbers are exact; records are independent.",
           "    %   Warning ricemath:mie:near_limit names an input near a limit or seam."]
          if fn["name"] in propagated() else []),
        f"    %   {COPYRIGHT}",
        f"    [varargout{{1:max(1, nargout)}}] = ricemath_mie_call('{fn['name']}', {sig});",
        "end",
    ]
    return "\n".join(lines) + "\n"


def version_wrapper() -> str:
    """Render the version command wrapper."""
    return "\n".join([
        "function out = version()",
        "    % VERSION Version of the library, as a character vector.",
        "    %   out = ricemath.mie.version()",
        "    %",
        "    %   Output: out  character vector, the version of Cargo.toml.",
        "    %   Errors: none.",
        f"    %   {COPYRIGHT}",
        "    out = ricemath_mie_mex('version');",
        "end",
    ]) + "\n"


def build() -> tuple[dict[Path, str], list[Function], list[tuple[str, str]]]:
    """Generate the expected files in memory from the current C header."""
    bound, skipped = parse()
    files = {
        OUT / "ricemath_mie_mex_table.h": table(bound),
        OUT / "miss_hit.cfg": "enable: false\n",
        OUT / "+ricemath" / "+mie" / "version.m": version_wrapper(),
    }
    for fn in bound:
        files[OUT / "+ricemath" / "+mie" / (fn["name"] + ".m")] = wrapper(fn)
    return files, bound, skipped


def check(files: dict[Path, str]) -> int:
    """Print differences and return the count of changed or stale files."""
    bad = 0
    for path, text in sorted(files.items()):
        old = path.read_text(encoding="utf-8") if path.exists() else ""
        if old != text:
            bad += 1
            rel = path.relative_to(ROOT)
            sys.stdout.writelines(difflib.unified_diff(
                old.splitlines(keepends=True), text.splitlines(keepends=True),
                f"a/{rel}", f"b/{rel}"))
    if OUT.exists():
        for path in sorted(OUT.rglob("*")):
            if path.is_file() and path not in files:
                bad += 1
                rel = path.relative_to(ROOT)
                sys.stdout.writelines(difflib.unified_diff(
                    path.read_text(encoding="utf-8").splitlines(keepends=True), [],
                    f"a/{rel}", "/dev/null"))
                print(f"stale file: {rel}")
    return bad


def main(argv: list[str]) -> int:
    """List exports, verify generated files, or write them on request."""
    files, bound, skipped = build()
    if argv == ["--list"]:
        print("\n".join([fn["name"] for fn in bound] + ["version"]))
    elif argv == ["--list-skipped"]:
        if skipped:
            print("\n".join(f"{n}: {why}" for n, why in skipped))
    elif argv == ["--check"]:
        if check(files):
            print("matlab/generated/ differs from the C header: rerun tools/matlab/gen_mex.py")
            return 1
    elif not argv:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
