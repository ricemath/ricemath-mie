"""Build README.md from docs/pages/functions.md, src/ signatures, CHANGELOG.md and real example output.

Run from the repository root after `cargo build`: python3 -I docs/worker-notes/gen_readme.py
Printed results in the README come from running each example. No result is typed by hand.
"""

import importlib.util
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
BASE = "https://github.com/ricemath/ricemath-mie/blob/main/"
spec = importlib.util.spec_from_file_location("check_pages", ROOT / "tools/check_pages.py")
cp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cp)

FUNCTIONS = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
ITEMS = {h.strip("` "): b for h, b in cp.sections(FUNCTIONS)}
ORDER = [h.strip("` ") for h, _ in cp.sections(FUNCTIONS)]

# ---------------------------------------------------------------- signatures


def signatures() -> dict[str, str]:
    out = {}
    for path in sorted((ROOT / "src").glob("*.rs")):
        text = path.read_text(encoding="utf-8").split("\n#[cfg(test)]")[0]
        owner = {"complex": "Complex::", "float": "Float::"}.get(path.stem, "")
        pattern = r"^( *)((?:pub )?(?:const )?fn (\w+)[^{;]*?)\s*[{;]"
        for m in re.finditer(pattern, text, re.MULTILINE | re.DOTALL):
            indent, sig, name = m[1], m[2], m[3]
            if owner == "" and indent:
                continue
            if owner and not indent:
                continue
            lines = [ln[len(indent):] if ln.startswith(indent) else ln for ln in sig.split("\n")]
            sig = "\n".join(lines)
            if owner == "Float::" and not sig.startswith("pub"):
                sig = "fn" + sig[2:] if sig.startswith("fn") else sig
            if owner == "" and not sig.startswith("pub fn"):
                continue
            out.setdefault(owner + name, sig)
    return out


SIGS = signatures()


def params(sig: str) -> dict[str, str]:
    inner = sig[sig.index("(") + 1:]
    depth, cur, parts = 1, "", []
    for ch in inner:
        if ch in "(<[":
            depth += 1
        elif ch in ")>]":
            depth -= 1
            if depth == 0:
                break
        if ch == "," and depth == 1:
            parts.append(cur)
            cur = ""
        else:
            cur += ch
    parts.append(cur)
    result = {}
    for part in parts:
        part = " ".join(part.split())
        if ":" in part:
            n, t = part.split(":", 1)
            result[n.strip()] = t.strip()
    return result


def unit_of(main: str) -> str:
    low = main.lower()
    if "dimensionless" in low:
        return "dimensionless"
    if "weights" in low or "any one common unit" in low:
        return "any one unit, the same for all"
    if "length unit squared" in low:
        return "length unit squared"
    if "length unit" in low or "same length unit" in low:
        return "length (one unit for all lengths)"
    if "kg" in low or "density" in low:
        return "see meaning"
    if "same unit" in low:
        return "any one unit, the same for both"
    if "any unit" in low:
        return "any unit"
    if "complex" in low:
        return "dimensionless"
    return "none"


def inputs_table(name: str, body: str) -> str:
    sig = SIGS.get(name, "")
    types = params(sig) if sig else {}
    block = re.search(r"\*\*Inputs:\*\*\n\n((?:- .*\n?)+)", body)
    rows = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for line in block[1].strip().split("\n"):
        names_part, text = line[2:].split(": ", 1)
        main, _, limits = text.partition(";")
        main, limits = main.strip(), limits.strip() or "none stated"
        for n in re.findall(r"`([^`]+)`", names_part):
            t = types.get(n, "")
            rows.append(f"| `{n}` | `{t}` | {unit_of(text)} | {main} | {limits} |")
    return "\n".join(rows)


def field(body: str, label: str) -> str:
    m = re.search(rf"\*\*{label}:\*\* (.*?)(?=\n\n\*\*|\Z)", body, re.DOTALL)
    return " ".join(m[1].split())


# ---------------------------------------------------------------- examples

W = ["q_ext", "q_sca", "q_abs", "q_back", "q_pr", "asymmetry", "lidar_ratio",
     "single_scattering_albedo", "forward_amplitude", "back_amplitude", "q_ext_optical_theorem"]
MU = ["amplitude_s1", "amplitude_s2", "mueller_s11", "mueller_s12", "mueller_s33",
      "mueller_s34", "phase_function", "linear_polarization"]
PREFIX = ("let x = 1.0_f64; // size parameter\n"
          "let m = Complex::new(1.5, 0.01); // relative index\n")
WORK = "let mut work = vec![Complex::default(); work_len(x).unwrap()];\n"
EXAMPLES: dict[str, str] = {}
for f in W:
    EXAMPLES[f] = PREFIX + WORK + f"let value = {f}(x, m, &mut work).unwrap();\nprintln!(\"{{value:?}}\");"
for f in MU:
    EXAMPLES[f] = (PREFIX + "let mu = 0.0; // cos(theta): scattering at 90 degrees\n" + WORK +
                   f"let value = {f}(x, m, mu, &mut work).unwrap();\nprintln!(\"{{value:?}}\");")
for f in ("rayleigh_q_sca", "rayleigh_q_abs", "rayleigh_q_ext", "rayleigh_q_back",
          "rayleigh_q_ext_second_order"):
    EXAMPLES[f] = ("let x = 0.01_f64; // size parameter\nlet m = Complex::new(1.5, 0.01);\n"
                   f"let value = {f}(x, m).unwrap();\nprintln!(\"{{value:?}}\");")
for f in ("anomalous_diffraction_q_ext", "anomalous_diffraction_q_abs"):
    EXAMPLES[f] = ("let x = 5.0_f64; // size parameter\nlet m = Complex::new(1.05, 0.001);\n"
                   f"let value = {f}(x, m).unwrap();\nprintln!(\"{{value:?}}\");")
EXAMPLES.update({
    "terms": "let n = terms(1.0_f64).unwrap();\nprintln!(\"{n}\");",
    "work_len": "let n = work_len(1.0_f64).unwrap();\nprintln!(\"{n}\");",
    "coefficients": (PREFIX + "let n = terms(x).unwrap();\nlet mut a = vec![Complex::default(); n];\n"
                     "let mut b = vec![Complex::default(); n];\n"
                     "let count = coefficients(x, m, &mut a, &mut b).unwrap();\n"
                     "println!(\"{count} {:?} {:?}\", a[0], b[0]);"),
    "internal_coefficients": (PREFIX + "let n = terms(x).unwrap();\nlet mut c = vec![Complex::default(); n];\n"
                              "let mut d = vec![Complex::default(); n];\n"
                              "let count = internal_coefficients(x, m, &mut c, &mut d).unwrap();\n"
                              "println!(\"{count} {:?} {:?}\", c[0], d[0]);"),
    "henyey_greenstein_phase": "let value = henyey_greenstein_phase(0.5_f64, 0.0).unwrap();\nprintln!(\"{value:?}\");",
    "henyey_greenstein_sample": "let mu = henyey_greenstein_sample(0.5_f64, 0.5).unwrap();\nprintln!(\"{mu:?}\");",
    "rayleigh_phase": "let value = rayleigh_phase(0.0_f64).unwrap();\nprintln!(\"{value:?}\");",
    "rayleigh_phase_sample": "let mu = rayleigh_phase_sample(0.5_f64).unwrap();\nprintln!(\"{mu:?}\");",
    "size_parameter": ("let radius = 100e-9_f64; // metres\nlet wavelength = 550e-9; // metres, in vacuum\n"
                       "let x = size_parameter(radius, wavelength, 1.0).unwrap();\nprintln!(\"{x:?}\");"),
    "relative_index": ("let m = relative_index(Complex::new(1.5, 0.01), 1.33_f64).unwrap();\n"
                       "println!(\"{m:?}\");"),
    "cross_section": ("let area = cross_section(2.0_f64, 100e-9).unwrap(); // square metres\n"
                      "println!(\"{area:?}\");"),
    "radius_from_size_parameter": ("let radius = radius_from_size_parameter(1.0_f64, 550e-9, 1.0).unwrap();\n"
                                   "println!(\"{radius:?}\"); // metres"),
    "wavelength_from_size_parameter": ("let wavelength = wavelength_from_size_parameter(1.0_f64, 100e-9, 1.0).unwrap();\n"
                                       "println!(\"{wavelength:?}\"); // metres"),
    "efficiency_from_cross_section": ("let q = efficiency_from_cross_section(6.0e-14_f64, 100e-9).unwrap();\n"
                                      "println!(\"{q:?}\");"),
    "mass_extinction_coefficient": ("let k = mass_extinction_coefficient(2.0_f64, 100e-9, 1000.0).unwrap();\n"
                                    "println!(\"{k:?}\");"),
    "Complex::new": "let z = Complex::new(1.5_f64, 0.01);\nprintln!(\"{z:?}\");",
    "Complex::real": "let z = Complex::real(1.5_f64);\nprintln!(\"{z:?}\");",
    "Complex::conj": "let z = Complex::new(1.5_f64, 0.01).conj();\nprintln!(\"{z:?}\");",
    "Complex::norm_sqr": "let n = Complex::new(3.0_f64, 4.0).norm_sqr();\nprintln!(\"{n:?}\");",
    "Complex::abs": "let n = Complex::new(3.0_f64, 4.0).abs();\nprintln!(\"{n:?}\");",
    "Complex::scale": "let z = Complex::new(3.0_f64, 4.0).scale(0.5);\nprintln!(\"{z:?}\");",
    "Complex::is_finite": "let ok = Complex::new(3.0_f64, 4.0).is_finite();\nprintln!(\"{ok}\");",
    "Float::from_f64": "let v: f32 = Float::from_f64(0.1);\nprintln!(\"{v:?}\");",
    "Float::to_f64": "let v = Float::to_f64(0.5_f32);\nprintln!(\"{v:?}\");",
    "Float::abs": "let v = Float::abs(-2.5_f64);\nprintln!(\"{v:?}\");",
    "Float::min": "let v = Float::min(1.0_f64, 2.0);\nprintln!(\"{v:?}\");",
    "Float::max": "let v = Float::max(1.0_f64, 2.0);\nprintln!(\"{v:?}\");",
    "Float::sqrt": "let v = Float::sqrt(2.0_f64);\nprintln!(\"{v:?}\");",
    "Float::cbrt": "let v = Float::cbrt(27.0_f64);\nprintln!(\"{v:?}\");",
    "Float::sin": "let v = Float::sin(1.0_f64);\nprintln!(\"{v:?}\");",
    "Float::cos": "let v = Float::cos(1.0_f64);\nprintln!(\"{v:?}\");",
    "Float::hypot": "let v = Float::hypot(3.0_f64, 4.0);\nprintln!(\"{v:?}\");",
    "Float::is_nan": "let v = Float::is_nan(f64::NAN);\nprintln!(\"{v}\");",
    "Float::is_finite": "let v = Float::is_finite(1.0_f64);\nprintln!(\"{v}\");",
})
EXAMPLES["mean_q_ext"] = EXAMPLES["mean_q_sca"] = EXAMPLES["mean_q_abs"] = ""
for f in ("mean_q_ext", "mean_q_sca", "mean_q_abs"):
    EXAMPLES[f] = ("let xs = [0.8_f64, 1.0, 1.2]; // size parameters\nlet weights = [1.0, 2.0, 1.0];\n"
                   "let m = Complex::new(1.5, 0.01);\n"
                   "let mut work = vec![Complex::default(); work_len(1.2_f64).unwrap()];\n"
                   f"let value = {f}(&xs, &weights, m, &mut work).unwrap();\nprintln!(\"{{value:?}}\");")

ROOT_FUNCS = sorted(n for n in SIGS if "::" not in n)
_LIB = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
REEXPORTED = {n for line in _LIB.split("Root-level re-exports", 1)[1].splitlines()
              if line.startswith("pub use ")
              for n in re.findall(r"\w+", line.split("::", 1)[1])}
MODULE = {}
for _path in (ROOT / "src").glob("*.rs"):
    for _n in re.findall(r"^pub fn (\w+)", _path.read_text(encoding="utf-8"), re.MULTILINE):
        MODULE[_n] = _path.stem


def with_imports(body: str) -> str:
    names = [n for n in ROOT_FUNCS if re.search(rf"\b{n}\(", body)]
    lines = []
    for n in list(names):
        if n not in REEXPORTED:
            names.remove(n)
            lines.append(f"use ricemath_mie::{MODULE[n]}::{n};\n")
    for t in ("Complex", "Float"):
        if re.search(rf"\b{t}\b", body):
            names.append(t)
    root = "use ricemath_mie::{" + ", ".join(sorted(set(names))) + "};\n" if names else ""
    return root + "".join(sorted(lines)) + body


QUICK_RESULT = '''use ricemath_mie::{Complex, cross_section, q_ext, size_parameter, work_len};

fn main() {
    let radius = 100e-9_f64; // metres
    let wavelength = 550e-9; // vacuum wavelength, metres
    let x = size_parameter(radius, wavelength, 1.0).unwrap();
    let m = Complex::new(1.5, 0.0); // sphere index relative to the medium
    let mut work = vec![Complex::default(); work_len(x).unwrap()];
    let extinction = q_ext(x, m, &mut work).unwrap();
    let area = cross_section(extinction, radius).unwrap();
    println!("Q_ext = {extinction}, extinction cross section = {area} m^2");
}'''
QUICK_ERROR = '''use ricemath_mie::{Error, size_parameter};

fn main() {
    // A negative radius is not valid input.
    match size_parameter(-100e-9_f64, 550e-9, 1.0) {
        Ok(x) => println!("x = {x}"),
        Err(Error::InvalidInput { name, reason }) => println!("correct {name}: {reason}"),
        Err(error) => println!("no value: {error}"),
    }
}'''

# ---------------------------------------------------------------- running


def find_rlib() -> tuple[Path, Path]:
    target = ROOT / "target"
    rlibs = sorted(target.rglob("libricemath_mie*.rlib"), key=lambda p: p.stat().st_mtime)
    libm_dirs = sorted({str(p.parent) for p in target.rglob("liblibm-*.rlib")})
    return rlibs[-1], libm_dirs


def run_blocks(blocks: list[str]) -> list[str]:
    mods, calls = "", ""
    for i, b in enumerate(blocks):
        code = b.replace("fn main()", "pub fn run()") if "fn main()" in b else "pub fn run() {\n" + b + "\n}"
        mods += f"mod e{i} {{\n{code}\n}}\n"
        calls += f'    println!("@@{i}");\n    e{i}::run();\n'
    source = mods + "fn main() {\n" + calls + "}\n"
    rlib, deps = find_rlib()
    with tempfile.TemporaryDirectory() as tmp:
        src, exe = Path(tmp) / "all.rs", Path(tmp) / "all"
        src.write_text(source, encoding="utf-8")
        links = [a for d in deps for a in ("-L", f"dependency={d}")]
        subprocess.run(["rustc", "--edition", "2024", "-A", "warnings", "--extern",
                        f"ricemath_mie={rlib}", *links, "-o", str(exe), str(src)],
                       check=True)
        done = subprocess.run([str(exe)], check=True, capture_output=True, text=True)
    outputs: list[str] = []
    for line in done.stdout.split("\n"):
        if line.startswith("@@"):
            outputs.append("")
        elif outputs:
            outputs[-1] += line + "\n"
    return [o.rstrip("\n") for o in outputs]


# ---------------------------------------------------------------- sections


def first_sentence(text: str) -> str:
    return text.split(". ")[0].rstrip(".") + "."


def anchor(name: str) -> str:
    return name.replace("::", "").lower()


TYPE_NOTE = {
    "terms": ("**Types used:** `Error` is a non-exhaustive enum. `Error::InvalidInput { name: &'static str, "
              "reason: &'static str }` names the first bad argument and says what is wrong. "
              "`Error::NoValue { reason: &'static str }` says that the result is not a finite number. "
              "`Float` is the sealed trait for `f32` and `f64`; its methods have their own sections below."),
    "coefficients": ("**Types used:** `Complex<T>` has two public fields, `re` (real part, type `T`) and "
                     "`im` (imaginary part, type `T`). Its methods have their own sections below."),
}


def section(name: str) -> tuple[str, str]:
    body = ITEMS[name]
    sig = SIGS[name]
    returns_result = "Result<" in sig
    plain = cp.paragraph(body)
    ret = sig.split("->")[1].strip() if "->" in sig else "()"
    result_text = field(body, "Result")
    errors = field(body, "It fails when")
    if returns_result:
        errors += (" The error is `Error::InvalidInput { name, reason }`: correct the argument in `name`."
                   " Or the error is `Error::NoValue { reason }`: the inputs pass the checks,"
                   " but the result is not finite, so use less extreme values.")
    example = with_imports(EXAMPLES[name])
    parts = [f"### `{name}`", f"**In plain words:** {plain}",
             f"**Call:**\n\n```rust,ignore\n{sig}\n```",
             f"**Inputs:**\n\n{inputs_table(name, body)}"]
    if name in TYPE_NOTE:
        parts.append(TYPE_NOTE[name])
    parts += [f"**Result:** type `{ret}` (`T` is `f32` or `f64`). {result_text}",
              f"**Errors:** {errors}",
              "**Example:**\n\n```rust\n" + example + "\n```\n\n```text\n@@OUT:" + name + "\n```",
              f"**Method:** {field(body, 'Method')}"]
    return name, "\n\n".join(parts)


def release_notes() -> str:
    text = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    out = []
    for m in re.finditer(r"^## Rust ([^\n]+)\n(.*?)(?=^## |\Z)", text, re.MULTILINE | re.DOTALL):
        out.append(f"### Rust {m[1]}\n\n{m[2].strip()}")
    return "\n\n".join(out)


def main() -> None:
    report = json.loads((ROOT / "docs/validation-report.json").read_text(encoding="utf-8"))
    rows = sum(e["rows"] for e in report)
    err_rows = sum(e["error_rows"] for e in report)
    x_rows = sum(e["x_rows"] for e in report)
    worst = max(e["worst"] for e in report)
    print("report:", len(report), rows, err_rows, x_rows, worst, file=sys.stderr)
    plain = FUNCTIONS.split("## In plain words\n\n", 1)[1].split("\n\n## ", 1)[0]
    names = [n for n in ORDER if n in SIGS]
    missing = [n for n in cp.public_names(ROOT) if n not in names]
    assert not missing, missing
    secs = [section(n) for n in names]
    index = ["| Function | What it does |", "|---|---|"]
    for n in names:
        index.append(f"| [`{n}`](#{anchor(n)}) | {first_sentence(cp.paragraph(ITEMS[n]))} |")
    guides = [("Extinction, scattering, absorption and backscattering efficiencies", "mie-scattering-efficiencies"),
              ("Asymmetry and radiation pressure efficiency", "asymmetry-and-radiation-pressure"),
              ("Mie coefficients and the size of work slices", "mie-coefficients-and-work-slices"),
              ("Amplitude functions S1 and S2 at a scattering angle", "scattering-amplitudes"),
              ("Mueller matrix elements", "mueller-matrix-elements"),
              ("Phase function and linear polarization", "phase-function-and-polarization"),
              ("Small-sphere efficiencies in the Rayleigh dipole limit", "rayleigh-small-sphere-efficiencies"),
              ("Mie inputs and cross sections from radius, wavelength and refractive index",
               "size-parameter-relative-index-and-cross-section")]
    guide_lines = "\n".join(f"- [{t}]({BASE}docs/guide/{s}.md)" for t, s in guides)
    page = f"""# ricemath-mie

{cp.LANGUAGES}

{plain}

`ricemath-mie` calculates Mie scattering by a homogeneous sphere.
It gives dimensionless efficiencies, scattering amplitudes, Mueller matrix elements and Rayleigh limits.
It is for engineers and scientists who use Rust.

- `no_std`: the crate works without the default feature `std`.
- No allocation: the caller supplies the work buffer.
- No unsafe code: the crate uses `#![forbid(unsafe_code)]`.
- `f32` and `f64`: all numerical functions accept the two types.
- Same bits on every platform: all transcendental operations use `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-mie
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-mie = "0.1"
```

- The package name is `ricemath-mie`. The Rust crate name is `ricemath_mie`.
- Supported Rust versions: 1.85 and newer (edition 2024).
- Supported platforms: every platform that the Rust standard toolchain supports. The crate gives the same bits on each platform.
- For `no_std`, add `default-features = false` to the dependency entry.
- Import what you need at the top of your file:

```rust,ignore
use ricemath_mie::{{Complex, cross_section, q_ext, size_parameter, work_len}};
```

The Languages line at the top of this page links to the pages for the other languages.

## Quick start

This program calculates the extinction efficiency and converts it to a cross section.
Both lengths are in metres, so the cross section is in square metres.
The program supplies the work buffer.

```rust
{QUICK_RESULT}
```

```text
@@OUT:quick_result
```

This program shows an error.
A function gives `Err` when an input breaks a rule.
The error names the input to correct.

```rust
{QUICK_ERROR}
```

```text
@@OUT:quick_error
```

## Functions

Every function returns `Result<_, Error>`, except the `Complex` and `Float` methods.
`T` stands for `f32` or `f64`.
`x` is the size parameter. `m` is the complex relative refractive index.
`mu = cos(theta)` is the cosine of the scattering angle.
`work` is a mutable slice of at least `work_len(x)` complex elements.
Inputs and outputs are dimensionless, except counts and the stated physical units.
The root of the crate re-exports every free function. The supporting root types are `Complex<T>`, `Float` and `Error`.

These guides explain how to choose a function:

{guide_lines}
- [Guide index and the "Which function do I need?" map]({BASE}docs/guide/index.md)

{chr(10).join(index)}

{chr(10).join(body for _, body in secs)}

## Errors

`Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.
`Error::InvalidInput {{ name, reason }}` names the first invalid argument.
`Error::NoValue {{ reason }}` means that valid inputs gave a nonfinite intermediate or result.

- Mie series functions, `terms` and `work_len` require finite `x` in `[2^-20, 1e4]`.
- Rayleigh functions require finite `x > 0`. Use them only where the dipole approximation applies.
- Refractive indices have finite, nonnegative real and imaginary parts and `0 < |m| <= 1000`.
- The time convention is `exp(-i omega t)`. Absorption has a positive imaginary index.
- `relative_index` checks this rule on `m_particle`. Its output must also obey the rule when you give it to a Mie function.
- Angular functions require finite `mu` in `[-1, 1]`.
- Slice errors name `work`, `a` or `b`.
- The checks run in argument order: `x`, `m`, `mu` when present, then slices.
- `size_parameter` requires finite, positive `radius`, `wavelength` and `n_medium`.
- `relative_index` checks the particle index (`name: "m"`), then finite, positive `n_medium`.
- `cross_section` checks finite `q >= 0`, then finite, positive `radius`.
- Overflow can return `NoValue`.
- Undefined phase or polarization at zero scattering or zero intensity also returns `NoValue`. A Rayleigh pole can do the same.

## Number types

All numerical functions support `f32` and `f64` through the sealed `Float` trait.
To select single precision, use an input suffix such as `1.0_f32`.
The crate allocates nothing. Callers can supply fixed arrays instead of the buffer in the examples.
Transcendental operations use `libm` with and without `std`.

Precision rule for `f32`: every operation runs in `f32`.
Constants are rounded once, sums are ascending and `libm` calls are `f32` calls.
Only the term count `terms(x)` is calculated in `f64`.
Each function states this in its `# Precision` rustdoc section and has a runnable example.

Extensions and their limits:

- `internal_coefficients` gives `c_n` and `d_n` for the same range as `coefficients`.
- `henyey_greenstein_sample` and `rayleigh_phase_sample` are closed-form inverse CDFs (inverse cumulative distribution functions). No closed form exists for the Mie phase function.
- `mean_q_ext`, `mean_q_sca` and `mean_q_abs` sum over nodes and weights that the caller gives. They do not make nodes and do not estimate the quadrature error.

## Accuracy

[The validation report]({BASE}docs/validation-report.json) covers 23 functions in `f64` and `f32`: {len(report)} entries.
It records {rows:,} test rows. {err_rows} of them check that bad input gives an error.
It compares {x_rows:,} results with scipy and numpy in float64, for both number types.
The main reference values come from mpmath at 50 digits. A second algorithm cross-checks them.
Other tests check identities and limits, for example the optical theorem and the normalization of the phase function.
The report does not count these tests.
The largest error is {worst} times `eps * scale`.
`eps` is the machine epsilon of the number type. `scale` is the size of the test value.
This is not a relative error.
The bounds for each test row give no universal accuracy guarantee.
There is no comparison with another Mie package.
For the formulas, see [the specifications]({BASE}spec/).

## Sources

The code is new. It follows the Mie series for a homogeneous sphere, the Riccati–Bessel recurrences and the Rayleigh dipole limit.
The term rule is a modified Wiscombe form with larger constants.
The text and code of these works were not read. No page or section locator is recorded for them:

- Bohren, C. F. and Huffman, D. R. (1983), *Absorption and Scattering of Light by Small Particles*: textbook form of the Mie series.
- Wiscombe, W. J. (1980), *Improved Mie scattering algorithms*: the source of the term rule form.
- miepython (MIT): not installed and not used for validation.
- The Rayleigh dipole limit: no source text was read.

The reference values come from mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 (all BSD-3-Clause). Their source code was not read.
`libm` is the only library dependency (MIT OR Apache-2.0).
For the details, see [PROVENANCE.md]({BASE}PROVENANCE.md) and [NOTICE]({BASE}NOTICE).

## Release notes

{release_notes()}

The full list is in [CHANGELOG.md]({BASE}CHANGELOG.md).

## Help

To ask a question or report a fault, open an issue on the [issues page](https://github.com/ricemath/ricemath-mie/issues).

{cp.FOOTER}
"""
    blocks = [QUICK_RESULT, QUICK_ERROR] + [with_imports(EXAMPLES[n]) for n in names]
    outs = run_blocks(blocks)
    labels = ["quick_result", "quick_error"] + names
    for label, out in zip(labels, outs):
        page = page.replace(f"@@OUT:{label}\n", out + "\n", 1)
    assert "@@OUT" not in page
    (ROOT / "README.md").write_text(page, encoding="utf-8")


main()
