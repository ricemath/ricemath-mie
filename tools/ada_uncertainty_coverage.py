"""List C uncertainty functions that have no Measured overload in the Ada package specs.

No option: print the missing names, one per line, sorted, exit 0.
--check: print the same names, exit 1 when a name is missing and not in REASONED.
--include-dir / --ada-dir: replace the input directories (tests use a changed copy).
The missing names are calculated at each run; none is stored.
"""

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# function name -> technical reason why it cannot have an Ada form. Keep it short.
REASONED = {}

C_U = re.compile(r"\brm_mie_([a-z0-9_]+?)(?:_f32)?_u\s*\(")
C_PROP = re.compile(r"\brm_mie_([a-z0-9_]+?)(?:_f32)?_propagate\s*\(")
ADA_SUB = re.compile(
    r"\b(?:procedure|function)\s+(\w+)\s*(\(.*?\))?\s*(?:return\b[^;]*)?(?=;|\bis\b)",
    re.DOTALL | re.IGNORECASE,
)
ADA_MEASURED = re.compile(
    r":\s*(?:in\s+)?(?:\w+\.)?Measured(?:_Complex)?\b", re.IGNORECASE
)


def c_functions(include_dir: str) -> set[str]:
    """Return the names that have a _u or _propagate form in the headers."""
    names = set()
    for header in sorted(Path(include_dir).glob("*.h")):
        text = header.read_text(encoding="utf-8", errors="replace")
        names.update(C_U.findall(text))
        names.update(C_PROP.findall(text))
    return names


def ada_functions(ada_dir: str) -> set[str]:
    """Return the names that have an overload taking Measured inputs."""
    names = set()
    for spec in sorted(Path(ada_dir).rglob("*.ads")):
        text = re.sub(
            r"--[^\n]*", "", spec.read_text(encoding="utf-8", errors="replace")
        )
        for m in ADA_SUB.finditer(text):
            if m.group(2) and ADA_MEASURED.search(m.group(2)):
                sub = m.group(1).lower()
                # the C name is the bare name, or the package name plus the name (rayleigh_q_sca)
                pkg = spec.stem.rsplit("-", 1)[-1].lower()
                names.update((sub, pkg + "_" + sub))
    return names


def missing(include_dir: str, ada_dir: str) -> list[str]:
    """Return the sorted C names with no Ada form."""
    have = ada_functions(ada_dir)
    return sorted(n for n in c_functions(include_dir) if n not in have)


def main(argv: list[str] | None = None) -> int:
    """Run the program and return the exit status."""
    p = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0] if __doc__ else None)
    p.add_argument("--check", action="store_true")
    p.add_argument("--include-dir", default=str(ROOT / "capi" / "include"))
    p.add_argument("--ada-dir", default=str(ROOT / "ada"))
    a = p.parse_args(argv)
    names = missing(a.include_dir, a.ada_dir)
    for n in names:
        print(n)
    if a.check and any(n not in REASONED for n in names):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
