"""Generate the source inventory and seam measurements using mpmath at 50 digits.

No library calls are made. Formulas are transcribed from the named source bodies;
this is a seam survey, not an independent validation route for the library.
Run: python3 tools/oracle/gen_uncertainty_scope.py
"""

import re
from pathlib import Path
from typing import Any

import mpmath as mp

Val = Any  # Like formulas.py: mpmath real and complex values are duck-typed.

ROOT = Path(__file__).resolve().parents[2]


def public_functions() -> list[tuple[str, str, str]]:
    """Read public declarations and retain the source location and signature."""
    items = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        source = path.read_text(encoding="utf-8").split("\n#[cfg(test)]")[0]
        if path.stem == "float":
            source = source.split("pub(crate) fn")[0]
        pattern = r"^[ \t]*pub (?:const )?fn (\w+)([^\{;]*)"
        if path.stem == "float":
            pattern = r"^    fn (\w+)([^\{;]*)"
        for match in re.finditer(pattern, source, re.MULTILINE):
            line = source[: match.start()].count("\n") + 1
            module = path.stem
            if match[0].startswith("    pub "):
                parents = re.findall(r"^pub mod (\w+) \{", source[: match.start()], re.MULTILINE)
                if parents:
                    module += f"::{parents[-1]}"
            items.append((f"{module}::{match[1]}", f"../src/{path.name}#L{line}", match[2]))
    return items


def exclusion_reason(module: str, function: str, signature: str) -> tuple[str, str, str] | None:
    """Separate the shape exclusions from numeric domain classification."""
    exclusion = None
    if module in {"float", "complex"}:
        exclusion = "numeric helper", "See type contract", "Helper operations; no uncertainty API"
    elif module == "batch":
        exclusion = "batch/SIMD helper or arrays", "See batch contract", "Array or kernel control"
    elif function in {"terms", "work_len"}:
        exclusion = "integer result", "x in [2^-20, 1e4]", "Discrete work sizing"
    elif "[" in signature:
        exclusion = "arrays", "See function input checks", "Caller slices (including scratch work)"
    if exclusion:
        reason, domain, seam = exclusion
        return f"Out: {reason}", domain, seam
    return None


def classify(name: str, signature: str) -> tuple[str, str, str]:
    """Classify input shape and give source-derived domains and seam references."""
    module, function = name.split("::", 1)
    exclusion = exclusion_reason(module, function, signature)
    if exclusion:
        return exclusion
    if module == "rayleigh":
        extra = "; also S2" if function.endswith("second_order") else ""
        poles = "; excludes poles m²+2=0"
        if function.endswith("second_order"):
            poles += " and 2m²+3=0"
        return "In scope", "x > 0; index M" + poles, "S1" + extra
    if module == "physical":
        domains = {
            "size_parameter": "radius, wavelength, n_medium > 0",
            "relative_index": "m_particle: M; n_medium > 0",
            "cross_section": "q >= 0; radius > 0",
            "radius_from_size_parameter": "x, wavelength, n_medium > 0",
            "wavelength_from_size_parameter": "x, radius, n_medium > 0",
            "efficiency_from_cross_section": "c >= 0; radius > 0",
            "mass_extinction_coefficient": "q_ext >= 0; radius, density > 0",
        }
        return "In scope", domains[function], "None: one rational formula throughout valid interior"
    if module == "phase":
        domains = {
            "henyey_greenstein_phase": ("-1 < g < 1; -1 <= mu <= 1", "None: one formula"),
            "henyey_greenstein_sample": ("-1 < g < 1; 0 <= u <= 1", "S3; S4"),
            "rayleigh_phase": ("-1 <= mu <= 1", "None: one polynomial"),
            "rayleigh_phase_sample": ("0 <= u <= 1", "S5"),
        }
        domain, seams = domains[function]
        return "In scope", domain, seams
    if function.startswith("anomalous_diffraction"):
        return (
            "In scope",
            "x > 0; index M; accuracy requires x >> 1 and abs(m-1) << 1",
            "S6; S7; Smith division S1 with w or w²",
        )
    msg = f"unclassified public function: {name}"
    raise ValueError(msg)


def fmt(value: object) -> str:
    """Format measured high-precision results without implying float exactness."""
    return str(mp.nstr(value, 16))


def hg(g: Val, u: Val) -> Val:
    """Evaluate the closed-form inverse used outside the small-g branch."""
    return (1 + g * g - ((1 - g * g) / (1 - g + 2 * g * u)) ** 2) / (2 * g)


def small(g: Val, u: Val) -> Val:
    """Evaluate the first-order branch, including its truncation error."""
    v = 2 * u - 1
    return v + mp.mpf("1.5") * g * (1 - v * v)


def k_closed(w: Val) -> Val:
    """Evaluate the complex closed form used by anomalous diffraction."""
    return mp.mpf("0.5") + mp.exp(-w) / w + (mp.exp(-w) - 1) / (w * w)


def k_series(w: Val, n: int) -> Val:
    """Sum the first n terms of the implemented analytic series."""
    return mp.fsum((-1) ** (j + 1) * (j + 1) * w**j / mp.factorial(j + 2) for j in range(1, n + 1))


def stopping_order(w: Val, epsilon: Val) -> int:
    """Apply the source stopping condition using high-precision arithmetic."""
    for n in range(2, 61):
        term = (-1) ** (n + 1) * (n + 1) * w**n / mp.factorial(n + 2)
        if abs(term) <= epsilon * abs(k_series(w, n)):
            return n
    return 60


def measurements() -> list[str]:
    """Calculate branch steps and derivatives along stated scalar paths."""
    lines = [
        "## Seam measurements",
        "",
        "Computed by mpmath 1.3.0 at 50 decimal digits from the source formulas. Slopes",
        "are derivatives with respect to the path variable stated in each row. Step is",
        "right limit minus left limit. Values below are formula limits, before IEEE rounding.",
        "A typical caller output standard deviation is assumed to be 0.001 (dimensionless)",
        "for phase samples and efficiencies. This is an explicit survey assumption, not a",
        "promise about caller measurements. The corner threshold is 0.00001, or 1% of that",
        "standard deviation. A larger absolute step is a jump. A smooth join also falls",
        "in the corner class by this rule. Smaller uncertainties require reassessment.",
        "",
        "| Seam and path | Value step | Left slope | Right slope | Result |",
        "|---|---:|---:|---:|---|",
    ]
    for boundary in (mp.mpf("-0.001"), mp.mpf("0.001")):
        u = mp.mpf("0.25")
        left, right = (hg, small) if boundary < 0 else (small, hg)
        step = right(boundary, u) - left(boundary, u)
        dl = mp.diff(lambda g, left=left, u=u: left(g, u), boundary)
        dr = mp.diff(lambda g, right=right, u=u: right(g, u), boundary)
        lines.append(f"| S3: g={boundary}, u=0.25 | {fmt(step)} | {fmt(dl)} | {fmt(dr)} | corner |")
    slope = mp.diff(lambda u: hg(mp.mpf("0.5"), u), 0)
    slope1 = mp.diff(lambda u: hg(mp.mpf("0.5"), u), 1)
    median_slope = fmt(mp.diff(lambda u: 2 * mp.sinh(mp.asinh(4 * u - 2) / 3), mp.mpf("0.5")))
    lines.extend(
        [
            (
                f"| S4: u=0 at g=0.5, valid-side derivative | 0 "
                f"| unavailable (domain) | {fmt(slope)} | boundary |"
            ),
            (
                f"| S4: u=1 at g=0.5, valid-side derivative | 0 | {fmt(slope1)} "
                f"| unavailable (domain) | boundary |"
            ),
            (
                f"| S5: u=0.5 (zero/sign branch) | 0 | {median_slope} "
                f"| {median_slope} | corner (smooth) |"
            ),
        ]
    )
    return lines


def diffraction_measurements() -> list[str]:
    """Measure the radial series-to-closed-form transition."""
    lines = []
    w = mp.mpf("0.5")
    for precision, epsilon in (("f32", mp.mpf(2) ** -23), ("f64", mp.mpf(2) ** -52)):
        n = stopping_order(w, epsilon)
        for label, factor in (("extinction", 4), ("absorption", 2)):
            step = factor * (k_closed(w) - k_series(w, n))
            dl = factor * mp.diff(lambda z, n=n: k_series(z, n), w)
            dr = factor * mp.diff(k_closed, w)
            lines.append(
                f"| S6: {label} {precision}, real w=0.5, d/dw (n={n}) "
                f"| {fmt(step)} | {fmt(dl)} | {fmt(dr)} | corner |"
            )
    return lines


def rayleigh_index_path(b: Val, name: str) -> Val:
    """Evaluate each Rayleigh result on the stated m=1.5+i b, x=0.1 path."""
    x = mp.mpf("0.1")
    m2 = (mp.mpf("1.5") + 1j * b) ** 2
    k = (m2 - 1) / (m2 + 2)
    scattering = mp.mpf(8) / 3 * x**4 * abs(k) ** 2
    absorption = 4 * x * mp.im(k)
    correction = 1 + k * (m2 * m2 + 27 * m2 + 38) / (2 * m2 + 3) * x * x / 15
    values = {
        "rayleigh_q_sca": scattering,
        "rayleigh_q_abs": absorption,
        "rayleigh_q_ext": scattering + absorption,
        "rayleigh_q_back": 4 * x**4 * abs(k) ** 2,
        "rayleigh_q_ext_second_order": 4 * x * mp.im(k * correction)
        + mp.mpf(8) / 3 * x**4 * mp.re(k * k),
    }
    return values[name]


def smith_measurements() -> list[str]:
    """Measure the two rational-division seams."""
    lines = []
    lines.extend(
        [
            "",
            "S1: Smith division chooses its branch at abs(den.re)=abs(den.im).",
            "Both expressions reduce to the same rational function; step is exactly 0 and",
            "the slopes agree wherever the denominator is nonzero. For Rayleigh K,",
            "den=m²+2. Along m=1.5+i b the positive crossing is b=sqrt(6.5)-1.5.",
            "S2 adds den=2m²+3, crossing at b=sqrt(6)-1.5. These are arithmetic",
            "seams rather than changes in the mathematical model. The same identity covers",
            "the w and w² division seams of the anomalous diffraction closed form.",
            "",
            (
                "| Smith seam path, output | Value step | Left slope d/db "
                "| Right slope d/db | Result |"
            ),
            "|---|---:|---:|---:|---|",
        ]
    )
    a, x = mp.mpf("1.5"), mp.mpf("0.1")
    for label, b in (("S1", mp.sqrt(mp.mpf("6.5")) - a), ("S2", mp.sqrt(6) - a)):
        names = (
            [
                "rayleigh_q_sca",
                "rayleigh_q_abs",
                "rayleigh_q_ext",
                "rayleigh_q_back",
                "rayleigh_q_ext_second_order",
            ]
            if label == "S1"
            else ["rayleigh_q_ext_second_order"]
        )
        for name in names:
            derivative = fmt(mp.diff(lambda z, name=name: rayleigh_index_path(z, name), b))
            lines.append(
                f"| {label}, {name}, x={x}, b={fmt(b)} | 0 "
                f"| {derivative} | {derivative} | corner (smooth) |"
            )
    for angle in (-3, -2, -1, 1, 2, 3):
        theta = angle * mp.pi / 8
        derivative = fmt(mp.diff(lambda t: 4 * mp.re(k_closed(mp.exp(1j * t))), theta))
        lines.append(
            f"| S1, diffraction extinction, w=exp(i theta), theta={angle} pi/8 | 0 "
            f"| {derivative} | {derivative} | corner (smooth) |"
        )
    return lines


def stopping_measurements() -> list[str]:
    """Enumerate adaptive stopping seams on the positive real path."""
    lines = []
    lines.extend(
        [
            "",
            "S7: within abs(w)<0.5, each stopping surface is",
            "abs(t_n)=epsilon*abs(S_n), n=2..60, with",
            "t_n=(-1)^(n+1)(n+1)w^n/(n+2)! and S_n=sum(t_1..t_n).",
            "At the surface the alternatives are S_n and S_(n+1); step is t_(n+1),",
            "and the slopes on either side are S_n' and S_n'+t_(n+1)'.",
            "Multiply by 4 Re for extinction or 2 for real absorption. This equation",
            "specifies every stopping surface, including complex w; the fixed 60-term",
            "cap introduces no additional interior branch. The following positive-real",
            "crossings enumerate the stopping surfaces in that path. Other complex paths",
            "use the same surface equation and directional derivative, rather than one",
            "universal scalar slope. No tables or clamps occur in the in-scope functions.",
            "",
            "| S7 real w, extinction | Step | Left slope d/dw | Right slope d/dw | Result |",
            "|---|---:|---:|---:|---|",
        ]
    )
    for precision, epsilon in (("f32", mp.mpf(2) ** -23), ("f64", mp.mpf(2) ** -52)):
        for n in range(2, 20):

            def condition(w: Val, n: int = n, epsilon: Val = epsilon) -> Val:
                """Locate a stopping equality on the positive-real path."""
                term = abs((n + 1) * w**n / mp.factorial(n + 2))
                return term / abs(k_series(w, n)) - epsilon

            if condition(mp.mpf("0.5")) <= 0:
                break
            low, high = mp.mpf("1e-40"), mp.mpf("0.5")
            for _ in range(170):
                mid = (low + high) / 2
                if condition(mid) > 0:
                    high = mid
                else:
                    low = mid
            w = (low + high) / 2
            step = 4 * (k_series(w, n + 1) - k_series(w, n))
            dl = 4 * mp.diff(lambda z, n=n: k_series(z, n), w)
            dr = 4 * mp.diff(lambda z, n=n: k_series(z, n + 1), w)
            lines.append(
                f"| {precision}, n={n}, w={fmt(w)} | {fmt(step)} | {fmt(dl)} | {fmt(dr)} | corner |"
            )
    return lines


def main() -> None:
    """Write the complete inventory and high-precision seam report."""
    lines = [
        "# Uncertainty scope for the plain Rust API",
        "",
        "The plain API remains pinned by tests/plain_api_unchanged.rs. This survey",
        "defines candidates for a later uncertainty API; it adds no uncertainty behavior.",
        "Both f32 and f64 instantiations share this classification. Root re-exports refer",
        "to the same function and do not create a second entry. C wrappers follow these",
        "functions; their declarations are pinned separately in the plain API baseline.",
        "",
        "Generated by `python3 tools/oracle/gen_uncertainty_scope.py`; do not edit by hand.",
        "The generator reads declarations in src and calculates the seam report with mpmath.",
        "",
        "## Input limits and scope",
        "",
        "All real inputs must be finite. M means both index parts >= 0 and",
        "0 < abs(m) <= 1000. Every fallible numeric result must be finite or the call",
        "returns NoValue. A pole and an input limit are domain boundaries, not",
        "two-sided seams: the invalid side has no value or slope. Underflow and",
        "ordinary float rounding are not new formula regimes. Functions taking any",
        "array (even a work slice) are excluded by the scope rule. Numeric type",
        "helpers and exact/integer functions are excluded. There are no callback",
        "functions. The hidden scalar-kernel control is included as a helper.",
        "",
        "| Public function | Scope | Input limits | Seams or exclusion | Source |",
        "|---|---|---|---|---|",
    ]
    for name, location, signature in public_functions():
        scope, domain, seam = classify(name, signature)
        lines.append(f"| `{name}` | {scope} | {domain} | {seam} | [body]({location}) |")
    lines.extend(
        [
            "",
            "\n".join(
                measurements()
                + diffraction_measurements()
                + smith_measurements()
                + stopping_measurements()
            ),
            "",
            "## Boundary interpretation",
            "",
            "At g=0 the small-g branch has no switch; its g slope is 1.5(1-v²).",
            "At u=0 or 1 the HG endpoint branch matches the limiting value for all g.",
            "For the small-g branch the valid-side u slope is 2-6gv; for the closed",
            "form it is 2(1-g²)²/(1-g+2gu)³. The invalid side is unavailable.",
            "Rayleigh sampling has derivative 8/[3(1+mu²)] on both sides of its",
            "sign seam, hence 8/3 at the median. Singular Rayleigh denominators",
            "m²+2=0 (and 2m²+3=0 in second order) have no finite two-sided join.",
            "The x accuracy recommendations for the Rayleigh and diffraction",
            "approximations do not select another formula: callers choose the function.",
            "No library source is changed by this survey.",
            "",
        ]
    )
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(50):
        main()
