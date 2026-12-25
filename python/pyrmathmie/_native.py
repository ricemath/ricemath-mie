"""ctypes layouts and complete C ABI declarations."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class COMPLEX(ct.Structure):
    """The f64 complex value of the C interface."""

    _fields_ = (("re", ct.c_double), ("im", ct.c_double))


class ComplexF32(ct.Structure):
    """The f32 complex value of the C interface."""

    _fields_ = (("re", ct.c_float), ("im", ct.c_float))


COMPLEX_F32 = ComplexF32


ERROR_DETAIL = type(
    "ERROR_DETAIL",
    (ct.Structure,),
    {
        "_fields_": [("code", ct.c_int32), ("set", ct.c_uint32)]
        + [(name, ct.c_uint64) for name in ("expected", "found", "index")]
        + [(name, ct.c_double) for name in ("expected_value", "found_value")]
        + [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]
    },
)
assert ct.sizeof(ERROR_DETAIL) == 208

# Argument letters: scalar, complex, count; uppercase letters denote pointers.
_ARGUMENTS = {
    "terms": "sN",
    "work_len": "sN",
    "coefficients": "scCnCnN",
    "size_parameter": "sssS",
    "relative_index": "csC",
    "cross_section": "ssS",
    "internal_coefficients": "scCnCnN",
    **dict.fromkeys(("forward_amplitude", "back_amplitude"), "scCnC"),
    **dict.fromkeys(("q_ext_optical_theorem", "lidar_ratio", "single_scattering_albedo"), "scCnS"),
    **dict.fromkeys(("anomalous_diffraction_q_ext", "anomalous_diffraction_q_abs"), "scS"),
    **dict.fromkeys(("mean_q_ext", "mean_q_sca", "mean_q_abs"), "SnSncCnS"),
    **dict.fromkeys(
        ("rayleigh_q_sca", "rayleigh_q_abs", "rayleigh_q_ext", "rayleigh_q_back"), "scS"
    ),
    "rayleigh_q_ext_second_order": "scS",
    **dict.fromkeys(("henyey_greenstein_phase", "henyey_greenstein_sample"), "ssS"),
    **dict.fromkeys(("rayleigh_phase", "rayleigh_phase_sample"), "sS"),
    **dict.fromkeys(
        (
            "radius_from_size_parameter",
            "wavelength_from_size_parameter",
            "mass_extinction_coefficient",
        ),
        "sssS",
    ),
    "efficiency_from_cross_section": "ssS",
    **dict.fromkeys(("q_ext", "q_sca", "q_abs", "asymmetry", "q_pr", "q_back"), "scCnS"),
    **dict.fromkeys(("amplitude_s1", "amplitude_s2"), "scsCnC"),
    **dict.fromkeys(
        [
            "mueller_s11",
            "mueller_s12",
            "mueller_s33",
            "mueller_s34",
            "phase_function",
            "linear_polarization",
        ],
        "scsCnS",
    ),
}

PROTOTYPES = {}
for _suffix, _scalar, _pair in (("", ct.c_double, COMPLEX), ("_f32", ct.c_float, COMPLEX_F32)):
    _types = {"s": _scalar, "c": _pair, "n": ct.c_size_t}
    _types.update({key.upper(): ct.POINTER(value) for key, value in list(_types.items())})
    for _name, _args in _ARGUMENTS.items():
        PROTOTYPES["rm_mie_" + _name + _suffix] = (
            [_types[key] for key in _args] + [ct.POINTER(ERROR_DETAIL)],
            ct.c_int32,
        )
PROTOTYPES.update(
    {
        "rm_mie_error_kind": ([ct.c_int32], ct.c_int32),
        "rm_mie_error_kind_name": ([ct.c_int32], ct.c_char_p),
        "rm_mie_version": ([], ct.c_char_p),
    }
)


class LibraryNotFoundError(OSError):
    """The requested C library could not be loaded."""


def load() -> ct.CDLL:
    """Load RICEMATH_MIE_LIB, else _lib/, else the repository library, else the pyo3 module file.

    The pyo3 module keeps the exported C functions, so its file works as a C library. It is
    found with importlib.util.find_spec and is not imported.

    An explicit RICEMATH_MIE_LIB takes precedence: if it is set and cannot be loaded, the
    other places are not tried.
    """
    filename = {"darwin": "libricemath_mie_capi.dylib", "win32": "ricemath_mie_capi.dll"}.get(
        sys.platform, "libricemath_mie_capi.so"
    )
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    fallback = here.parents[1] / "target" / "release" / filename
    requested = os.environ.get("RICEMATH_MIE_LIB")
    candidates = [Path(requested).resolve()] if requested else [bundled, fallback]
    module_file = None
    if not requested:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
        module_file = spec.origin if spec is not None else None
        if module_file:
            candidates.append(Path(module_file))
    library = None
    error = None
    for candidate in candidates:
        try:
            library = ct.CDLL(str(candidate))
            break
        except OSError as failure:
            error = failure
    if library is None:
        message = (
            f"Cannot load RICEMATH_MIE_LIB={requested!r}; wheel library: {bundled}; "
            f"repository library: {fallback}; pyo3 module file: {module_file}"
        )
        raise LibraryNotFoundError(message) from error
    for name, (arguments, result) in PROTOTYPES.items():
        function = getattr(library, name)
        function.argtypes, function.restype = arguments, result
    return library


LIB = load()
