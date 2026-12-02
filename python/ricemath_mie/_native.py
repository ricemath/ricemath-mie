"""ctypes layouts and complete C ABI declarations."""

import ctypes as ct
import os
import sys
from pathlib import Path

COMPLEX = type("COMPLEX", (ct.Structure,), {"_fields_": [("re", ct.c_double), ("im", ct.c_double)]})
COMPLEX_F32 = type(
    "COMPLEX_F32", (ct.Structure,), {"_fields_": [("re", ct.c_float), ("im", ct.c_float)]}
)
ERROR_DETAIL = type(
    "ERROR_DETAIL",
    (ct.Structure,),
    {
        "_fields_": [
            ("code", ct.c_int32),
            ("set", ct.c_uint32),
            ("expected", ct.c_uint64),
            ("found", ct.c_uint64),
            ("index", ct.c_uint64),
            ("expected_value", ct.c_double),
            ("found_value", ct.c_double),
            ("field", ct.c_char * 32),
            ("reason", ct.c_char * 128),
        ]
    },
)
assert ct.sizeof(ERROR_DETAIL) == 208

# Argument letters: scalar, complex, count; uppercase letters denote pointers.
PROTOTYPES = {
    "terms": "sN",
    "work_len": "sN",
    "coefficients": "scCnCnN",
    "size_parameter": "sssS",
    "relative_index": "csC",
    "cross_section": "ssS",
    **dict.fromkeys(("rayleigh_q_sca", "rayleigh_q_abs", "rayleigh_q_ext"), "scS"),
    **dict.fromkeys(("q_ext", "q_sca", "q_abs", "asymmetry", "q_pr", "q_back"), "scCnS"),
    **dict.fromkeys(("amplitude_s1", "amplitude_s2"), "scsCnC"),
    **dict.fromkeys(
        (
            "mueller_s11",
            "mueller_s12",
            "mueller_s33",
            "mueller_s34",
            "phase_function",
            "linear_polarization",
        ),
        "scsCnS",
    ),
}


class LibraryNotFoundError(OSError):
    """The requested C library could not be loaded."""


def load() -> ct.CDLL:
    """Load the explicit environment path or the repository release library."""
    filename = {"darwin": "libricemath_mie_capi.dylib", "win32": "ricemath_mie_capi.dll"}.get(
        sys.platform, "libricemath_mie_capi.so"
    )
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    requested = os.environ.get("RICEMATH_MIE_LIB")
    try:
        library = ct.CDLL(str(Path(requested).resolve() if requested else fallback))
    except OSError as error:
        message = f"Cannot load RICEMATH_MIE_LIB={requested!r}; repository library: {fallback}"
        raise LibraryNotFoundError(message) from error
    for suffix, scalar, pair in (("", ct.c_double, COMPLEX), ("_f32", ct.c_float, COMPLEX_F32)):
        types = {"s": scalar, "c": pair, "n": ct.c_size_t}
        types.update({key.upper(): ct.POINTER(value) for key, value in list(types.items())})
        for name, arguments in PROTOTYPES.items():
            function = getattr(library, "rm_mie_" + name + suffix)
            function.argtypes = [types[key] for key in arguments] + [ct.POINTER(ERROR_DETAIL)]
            function.restype = ct.c_int32
    for name, arguments, result in (
        ("error_kind", [ct.c_int32], ct.c_int32),
        ("error_kind_name", [ct.c_int32], ct.c_char_p),
        ("version", [], ct.c_char_p),
    ):
        function = getattr(library, "rm_mie_" + name)
        function.argtypes, function.restype = arguments, result
    return library


LIB = load()
