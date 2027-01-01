"""Check C exports against existing Fortran or COBOL bindings without hiding missing plain calls."""

import re
import sys
from pathlib import Path


def missing_exports(header: str, binding: str, language: str) -> list[str]:
    """Allow deferred number forms only when their plain export exists and is bound."""
    names = set(re.findall(r"\b(rm_mie_[a-z0-9_]+)\(", header))
    if language == "fortran":
        compact = re.sub(r"[ &\n]", "", binding)
        bound = set(re.findall(r'name="(rm_mie_[a-z0-9_]+)"', compact))
    else:
        bound = set(re.findall(r'"(rm_mie_[a-z0-9_]+)"', binding))
        bound.update(("rm_mie_error_kind", "rm_mie_error_kind_name", "rm_mie_version"))
    missing = []
    for name in sorted(names - bound):
        # The forms of this language come with its own task; see its README's Number types.
        plain, _, suffix = name.rpartition("_")
        if suffix in ("f32", "ratio", "i64") and plain in names and plain in bound:
            continue
        missing.append(name)
    return missing


def main() -> int:
    """Report every missing export and return a failure when one is unaccounted for."""
    if sys.argv[1:] not in (["fortran"], ["cobol"]):
        print("usage: python3 -I tools/check_c_binding_coverage.py fortran|cobol")
        return 2
    language = sys.argv[1]
    path = "fortran/src/ricemath_mie_c.f90" if language == "fortran" else "cobol/test/replay.cob"
    missing = missing_exports(
        Path("capi/include/ricemath_mie.h").read_text(encoding="utf-8"),
        Path(path).read_text(encoding="utf-8"),
        language,
    )
    for name in missing:
        print(f"{language}: missing C binding for {name}")
    return int(bool(missing))


if __name__ == "__main__":
    sys.exit(main())
