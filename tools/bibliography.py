"""Source register of the public functions (standard library only).

Run: python3 -I tools/bibliography.py --check [--root DIR] [--modules a,b]
     python3 -I tools/bibliography.py --write [--root DIR] [--modules a,b]

Data (see docs/bibliography/README.md): works.toml, functions.toml, docs/methods/<module>.md,
docs/missing-citations.txt (the gap list) and docs/bibliography/first-gaps.txt.
--write makes works.bib, docs/pages/bibliography.md, the `# References` part of each function's
rustdoc, a Sources line in docs/pages/functions.md and one README line.
--check fails, one line for each fault, when the data and the written files disagree.
"""

import pathlib
import re
import sys
import tomllib

# Modules whose public functions have entries. A later row adds a module here.
COVERED = ["amplitude", "asymmetry", "backscatter", "batch", "coefficients", "complex",
           "efficiency", "mueller", "phase", "physical", "rayleigh", "uncertain"]
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
PAGE_URL = "https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/bibliography.md"
README_START, README_END = "<!-- bibliography:start -->", "<!-- bibliography:end -->"
PUB_FN = re.compile(r"^(\s*)pub\s+(?:(?:const|async|unsafe)\s+)*fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*(?:where\b.*)?\{?\s*$")
SAME_AS_SUFFIX = ("_u", "_propagate", "_batch", "_into")


def slug(heading: str) -> str:
    """GitHub-style anchor of a heading text."""
    text = re.sub(r"[^a-z0-9_ -]", "", heading.strip().lower())
    return text.replace(" ", "-")


def public_functions(root: pathlib.Path, modules: list[str]) -> dict[str, tuple[str, str]]:
    """Return name -> (module, source path) of each public function of the modules."""
    found = {}
    for module in modules:
        path = root / "src" / f"{module}.rs"
        if not path.exists():
            continue
        owner = None
        for line in path.read_text(encoding="utf-8").splitlines():
            impl = IMPL.match(line)
            if impl and " for " not in line:
                owner = impl[1]
            elif line.startswith("}"):
                owner = None
            match = PUB_FN.match(line)
            if match:
                inner = len(match[1]) > 0
                name = f"{owner}::{match[2]}" if (owner and inner) else match[2]
                found[name] = (module, f"src/{module}.rs")
    return found


def load(root: pathlib.Path) -> dict:
    """Read the register files; a missing file reads as empty."""
    def toml(rel: str) -> dict:
        path = root / rel
        return tomllib.loads(path.read_text(encoding="utf-8")) if path.exists() else {}

    def lines(rel: str) -> list[str]:
        path = root / rel
        return path.read_text(encoding="utf-8").splitlines() if path.exists() else []

    gaps = {}
    for line in lines("docs/missing-citations.txt"):
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = {n.strip() for n in lines("docs/bibliography/first-gaps.txt") if n.strip()}
    return {"works": toml("docs/bibliography/works.toml"),
            "functions": toml("docs/bibliography/functions.toml"),
            "gaps": gaps, "first": first}


def headings(root: pathlib.Path, module: str) -> set[str]:
    """Anchors of the headings of docs/methods/<module>.md."""
    path = root / "docs" / "methods" / f"{module}.md"
    if not path.exists():
        return set()
    return {slug(m[1]) for m in re.finditer(r"^#{1,4} (.+)$", path.read_text(encoding="utf-8"), re.M)}


def entry_for(name: str, functions: dict) -> tuple[str, dict] | None:
    """Find the entry of a function: exact key, else the `Type::*` key."""
    if name in functions:
        return name, functions[name]
    if "::" in name and f"{name.split('::')[0]}::*" in functions:
        key = f"{name.split('::')[0]}::*"
        return key, functions[key]
    return None


def complete(name: str, data: dict, seen: frozenset = frozenset()) -> bool:
    """A function is complete as the register README says."""
    found = entry_for(name, data["functions"])
    if not found or name in seen:
        return False
    _, entry = found
    kind = entry.get("kind")
    if kind in ("definition", "derived"):
        return True
    if kind == "same-as":
        return complete(entry.get("of", ""), data, seen | {name})
    return any(r.get("locator", "missing") not in ("", "missing") and r.get("read") in ("direct", "via")
               for r in entry.get("refs", []))


def check(root: pathlib.Path, modules: list[str]) -> list[str]:
    """Return one message for each fault."""
    data = load(root)
    public = public_functions(root, modules)
    errors = []
    for name, (module, _) in sorted(public.items()):
        found = entry_for(name, data["functions"])
        listed = name in data["gaps"]
        if not found and not listed:
            errors.append(f"{name}: no entry in docs/bibliography/functions.toml and not in "
                          f"docs/missing-citations.txt; write [\"{name}\"] with its method section")
            continue
        if not found:
            continue
        key, entry = found
        if entry.get("kind") not in KINDS:
            errors.append(f"{name}: kind must be one of {sorted(KINDS)}")
            continue
        if complete(name, data) and listed:
            errors.append(f"{name}: complete but in docs/missing-citations.txt; remove that line")
        if not complete(name, data) and not listed:
            errors.append(f"{name}: incomplete; add `{name}<TAB>reason` to docs/missing-citations.txt "
                          "or give a ref with a locator and read direct or via")
        if entry["kind"] == "same-as":
            if entry_for(entry.get("of", ""), data["functions"]) is None and entry.get("of") not in public:
                errors.append(f"{name}: same-as needs `of` = a function with an entry")
            if entry.get("refs"):
                errors.append(f"{name}: a same-as entry has no refs")
        else:
            method = entry.get("method", "")
            path, _, anchor = method.partition("#")
            if not path.startswith("docs/methods/") or not anchor:
                errors.append(f"{name}: method must be docs/methods/<module>.md#<heading>")
            elif anchor not in headings(root, pathlib.PurePosixPath(path).stem):
                errors.append(f"{name}: heading #{anchor} is missing in {path}; write the section")
        for ref in entry.get("refs", []):
            work = ref.get("work")
            if work not in data["works"]:
                errors.append(f"{name}: ref names no work in works.toml: {work!r}")
            if ref.get("read") not in READS:
                errors.append(f"{name}: ref read must be direct, via or none")
            if ref.get("role") not in ROLES:
                errors.append(f"{name}: ref role must be one of {sorted(ROLES)}")
            if ref.get("read") == "via" and ref.get("via") not in data["works"]:
                errors.append(f"{name}: a via ref needs `via` = the key of the work that was read")
            if ref.get("read") in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
                errors.append(f"{name}: a direct or via ref needs a locator")
    for name in sorted(data["gaps"]):
        if name not in public:
            errors.append(f"{name}: in docs/missing-citations.txt but not a public function of the modules")
        if name not in data["first"]:
            errors.append(f"{name}: not in docs/bibliography/first-gaps.txt; the gap list may only shrink")
    for name in sorted(data["functions"]):
        if name not in public and not name.endswith("::*"):
            errors.append(f"{name}: entry for a function that does not exist in src/")
    for key, work in sorted(data["works"].items()):
        if work.get("kind") not in WORK_KINDS:
            errors.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        for need in ("authors", "title", "year", "checked"):
            if need not in work:
                errors.append(f"work {key}: missing {need}")
    errors.extend(spec_errors(root, data))
    for rel, text in sorted(render(root, data, modules, public).items()):
        path = root / rel
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            errors.append(f"{rel}: differs from what --write gives; run tools/bibliography.py --write")
    return errors


def spec_errors(root: pathlib.Path, data: dict) -> list[str]:
    """A spec citation with `work:` names a work, and its read says no more than the register."""
    rank = {"none": 0, "via": 1, "direct": 2}
    best = {}
    for entry in data["functions"].values():
        for ref in entry.get("refs", []):
            best[ref.get("work")] = max(best.get(ref.get("work"), 0), rank.get(ref.get("read"), 0))
    errors = []
    for path in sorted((root / "spec").glob("*.yaml")):
        block = None
        for line in path.read_text(encoding="utf-8").splitlines():
            if re.match(r"^\s+- source:", line):
                block = {}
            match = re.match(r"^\s+(work|read):\s*(\S+)", line)
            if match and block is not None:
                block[match[1]] = match[2]
                if "work" in block and "read" in block:
                    work = block["work"]
                    if work not in data["works"]:
                        errors.append(f"spec/{path.name}: citation names no work: {work}")
                    elif rank.get(block["read"], 0) > best.get(work, 0):
                        errors.append(f"spec/{path.name}: read {block['read']} of {work} says more than "
                                      "the register")
                    block = None
    return errors


def cite(work: dict) -> str:
    """One plain line for a work."""
    authors = "; ".join(work["authors"])
    parts = [f"{authors} ({work['year']}). {work['title']}."]
    if work.get("container"):
        vol = f" {work['volume']}" if work.get("volume") else ""
        iss = f"({work['issue']})" if work.get("issue") else ""
        pg = f", {work['pages']}" if work.get("pages") else ""
        parts.append(f"{work['container']}{vol}{iss}{pg}.")
    if work.get("publisher"):
        parts.append(f"{work['publisher']}.")
    if work.get("doi"):
        parts.append(f"DOI {work['doi']}.")
    return " ".join(parts)


READ_WORDS = {"none": "not read", "direct": "read directly", "via": "read through another work"}


def sources_text(name: str, data: dict) -> list[str]:
    """Plain lines (no markup) that say where a function's method comes from."""
    found = entry_for(name, data["functions"])
    if not found:
        return [f"No entry yet; gap: {data['gaps'].get(name, 'no reason given')}."]
    _, entry = found
    out = []
    if entry["kind"] == "same-as":
        out.append(f"Same method as {entry['of']}; see its sources.")
    else:
        method = entry["method"]
        out.append(f"Method: {method.split('#')[0]}, section {method.split('#')[1]} (kind: {entry['kind']}).")
    for ref in entry.get("refs", []):
        work = data["works"].get(ref.get("work"), {})
        short = f"{work.get('authors', ['?'])[0]} ({work.get('year', '?')})"
        loc = ref.get("locator", "missing")
        out.append(f"{short}, {ref.get('role', '?')}; locator: {loc}; {READ_WORDS.get(ref.get('read'), '?')}.")
    if name in data["gaps"]:
        out.append(f"Gap: {data['gaps'][name]}.")
    return out


def rustdoc_texts(root: pathlib.Path, data: dict, public: dict) -> dict[str, str]:
    """New text of each src file with its `# References` blocks."""
    new = {}
    for module in sorted({m for m, _ in public.values()}):
        rel = f"src/{module}.rs"
        lines = (root / rel).read_text(encoding="utf-8").splitlines()
        owner = None
        targets = []
        for i, line in enumerate(lines):
            impl = IMPL.match(line)
            if impl and " for " not in line:
                owner = impl[1]
            elif line.startswith("}"):
                owner = None
            match = PUB_FN.match(line)
            if match:
                name = f"{owner}::{match[2]}" if (owner and match[1]) else match[2]
                targets.append((i, match[1], name))
        for i, indent, name in reversed(targets):
            j = i - 1
            while j >= 0 and not lines[j].strip().startswith("///"):
                if lines[j].strip().startswith("//") and not lines[j].strip().startswith("///"):
                    j -= 1
                elif lines[j].strip().startswith("#[") or lines[j].strip().endswith(("]", ")]", "),")):
                    j -= 1
                else:
                    break
            if j < 0 or not lines[j].strip().startswith("///"):
                continue
            end = j
            start = j
            while start > 0 and lines[start - 1].strip().startswith("///"):
                start -= 1
            ref_at = next((k for k in range(start, end + 1) if lines[k].strip() == "/// # References"), None)
            cut = ref_at if ref_at is not None else end + 1
            if ref_at is not None and cut > start and lines[cut - 1].strip() == "///":
                cut -= 1
            block = [f"{indent}///", f"{indent}/// # References", f"{indent}///"]
            block += [f"{indent}/// - {t}" for t in sources_text(name, data)]
            lines[cut:end + 1] = block
        new[rel] = "\n".join(lines) + "\n"
    return new


def bib_key(work: dict) -> str:
    return work["title"]


def render(root: pathlib.Path, data: dict, modules: list[str], public: dict) -> dict[str, str]:
    """Return rel path -> full text of each written file that applies."""
    out = {}
    works = data["works"]
    uses = {k: [] for k in works}
    for name in sorted(public):
        found = entry_for(name, data["functions"])
        for ref in (found[1].get("refs", []) if found else []):
            if ref.get("work") in uses:
                uses[ref["work"]].append((name, ref))
    bib = []
    for key, w in sorted(works.items()):
        bib.append(f"@misc{{{key},\n  author = {{{' and '.join(w['authors'])}}},\n  title = {{{w['title']}}},\n"
                   f"  year = {{{w['year']}}},\n" + (f"  doi = {{{w['doi']}}},\n" if w.get("doi") else "")
                   + "}\n")
    out["docs/bibliography/works.bib"] = "\n".join(bib)
    total = len(public)
    done = sum(1 for n in public if complete(n, data))
    page = ["# Sources of the public functions", "",
            f"{done} of {total} public functions of the checked modules show a complete source or "
            f"derivation. {total - done} are in the gap list (docs/missing-citations.txt); a gap stays "
            "visible until it is closed.", "", "Each work below has its publication data and the way it was "
            "checked. A check of the publication data proves that the work exists; it does not prove that "
            "the work was read.", ""]
    for key, w in sorted(works.items()):
        reads = {r.get("read") for _, r in uses[key]}
        state = ("read directly" if "direct" in reads else "read through another work" if "via" in reads
                 else "not read: it is named by the specs, no reader has checked the text")
        page += [f"## {key}", "", cite(w), "", f"Kind: {w['kind']}. Data checked: {w['checked']}.",
                 f"Read state: {state}.", "", "Functions that use it:", ""]
        page += [f"- {n} ({r.get('role')}, locator: {r.get('locator', 'missing')})" for n, r in uses[key]] or ["- none"]
        page.append("")
    out["docs/pages/bibliography.md"] = "\n".join(page)
    if (root / "README.md").exists():
        text = (root / "README.md").read_text(encoding="utf-8")
        line = (f"Sources: {done} of {total} public functions of the checked modules show a complete source "
                f"or derivation; {total - done} are in the gap list. See "
                f"[the bibliography page]({PAGE_URL}).")
        block = f"{README_START}\n{line}\n{README_END}"
        if README_START in text and README_END in text:
            text = re.sub(re.escape(README_START) + ".*?" + re.escape(README_END), lambda _: block, text, flags=re.S)
        else:
            rule = text.find("\n---\n**[")
            if rule < 0:
                text = text.rstrip("\n") + "\n\n" + block + "\n"
            else:
                text = text[:rule].rstrip("\n") + "\n\n" + block + "\n" + text[rule:]
        out["README.md"] = text
    pages = root / "docs/pages/functions.md"
    if pages.exists():
        out["docs/pages/functions.md"] = functions_page(pages.read_text(encoding="utf-8"), data, public)
    for rel, text in rustdoc_texts(root, data, public).items():
        out[rel] = text
    return out


def functions_page(text: str, data: dict, public: dict) -> str:
    """Put a Sources line after the Method line of each covered section."""
    text = re.sub(r"\n\n\*\*Sources:\*\*[^\n]*", "", text)
    parts = re.split(r"(?m)^(### .+)$", text)
    result = [parts[0]]
    for i in range(1, len(parts), 2):
        head, body = parts[i], parts[i + 1]
        name = head[4:].strip("` ")
        if name in public:
            sources = " ".join(sources_text(name, data))
            body = re.sub(r"(?m)^(\*\*Method:\*\*[^\n]*)$", lambda m: f"{m[1]}\n\n**Sources:** {sources}", body, count=1)
        result += [head, body]
    return "".join(result)


def main() -> None:
    """Run --check or --write."""
    args = sys.argv[1:]
    root = pathlib.Path(__file__).resolve().parents[1]
    modules = COVERED
    if "--root" in args:
        root = pathlib.Path(args[args.index("--root") + 1])
    if "--modules" in args:
        modules = args[args.index("--modules") + 1].split(",")
    if "--write" in args:
        data = load(root)
        public = public_functions(root, modules)
        for rel, text in render(root, data, modules, public).items():
            path = root / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        print("bibliography: written")
    elif "--check" in args:
        errors = check(root, modules)
        for error in errors:
            print(f"bibliography: {error}", file=sys.stderr)
        if errors:
            sys.exit(1)
        print(f"bibliography: {len(public_functions(root, modules))} public functions, register consistent")
    else:
        print(__doc__)
        sys.exit(2)


if __name__ == "__main__":
    main()
