"""Mie scattering helpers: the pyo3 module when it is present, else the ctypes C interface.

`BACKEND` is `"pyo3"` when the public functions and error classes come from
`pyrmathmie._native_pyo3`, and `"ctypes"` when they come from the ctypes layer.
"""

from collections.abc import Callable
from types import ModuleType
from typing import Any

from ._forms_generated import _install
from ._uncertain import NearLimitWarning, UncertainComplex, wrap

_pyo3: ModuleType | None
try:
    from . import _native_pyo3 as _pyo3  # pyright: ignore[reportMissingModuleSource]
except ImportError:
    _pyo3 = None

BACKEND: str = "pyo3" if _pyo3 is not None else "ctypes"

if BACKEND == "pyo3" and _pyo3 is not None:
    InvalidInputError = _pyo3.InvalidInputError
    MieError = _pyo3.MieError
    NoValueError = _pyo3.NoValueError
    __version__: str = _pyo3.__version__

    class LibraryNotFoundError(OSError):
        """The requested C library could not be loaded (the ctypes layer only)."""

    _BINDINGS: dict[str, Callable[..., Any]] = {
        name: getattr(_pyo3, name)
        for name in dir(_pyo3)
        if not name.startswith(("_", "raise_")) and callable(getattr(_pyo3, name))
    }
else:
    from . import _basic, _series
    from ._errors import InvalidInputError, MieError, NoValueError
    from ._native import LIB, LibraryNotFoundError  # pyright: ignore[reportAssignmentType]

    __version__ = LIB.rm_mie_version().decode("utf-8")
    _BINDINGS = {
        name + suffix: getattr(module, name + suffix)
        for module in (_basic, _series)
        for name in module.FUNCTIONS
        for suffix in ("", "_f32")
    }

_install(_BINDINGS)

for _name in (
    "size_parameter",
    "relative_index",
    "cross_section",
    "rayleigh_q_sca",
    "rayleigh_q_abs",
    "rayleigh_q_ext",
):
    for _suffix in ("", "_f32"):
        _BINDINGS[_name + _suffix] = wrap(_name, _BINDINGS[_name + _suffix])

amplitude_s1 = _BINDINGS["amplitude_s1"]
amplitude_s1_f32 = _BINDINGS["amplitude_s1_f32"]
amplitude_s2 = _BINDINGS["amplitude_s2"]
amplitude_s2_f32 = _BINDINGS["amplitude_s2_f32"]
asymmetry = _BINDINGS["asymmetry"]
asymmetry_f32 = _BINDINGS["asymmetry_f32"]
coefficients = _BINDINGS["coefficients"]
coefficients_f32 = _BINDINGS["coefficients_f32"]
cross_section = _BINDINGS["cross_section"]
cross_section_f32 = _BINDINGS["cross_section_f32"]
linear_polarization = _BINDINGS["linear_polarization"]
linear_polarization_f32 = _BINDINGS["linear_polarization_f32"]
mueller_s11 = _BINDINGS["mueller_s11"]
mueller_s11_f32 = _BINDINGS["mueller_s11_f32"]
mueller_s12 = _BINDINGS["mueller_s12"]
mueller_s12_f32 = _BINDINGS["mueller_s12_f32"]
mueller_s33 = _BINDINGS["mueller_s33"]
mueller_s33_f32 = _BINDINGS["mueller_s33_f32"]
mueller_s34 = _BINDINGS["mueller_s34"]
mueller_s34_f32 = _BINDINGS["mueller_s34_f32"]
phase_function = _BINDINGS["phase_function"]
phase_function_f32 = _BINDINGS["phase_function_f32"]
q_abs = _BINDINGS["q_abs"]
q_abs_f32 = _BINDINGS["q_abs_f32"]
q_back = _BINDINGS["q_back"]
q_back_f32 = _BINDINGS["q_back_f32"]
q_ext = _BINDINGS["q_ext"]
q_ext_f32 = _BINDINGS["q_ext_f32"]
q_pr = _BINDINGS["q_pr"]
q_pr_f32 = _BINDINGS["q_pr_f32"]
q_sca = _BINDINGS["q_sca"]
q_sca_f32 = _BINDINGS["q_sca_f32"]
rayleigh_q_abs = _BINDINGS["rayleigh_q_abs"]
rayleigh_q_abs_f32 = _BINDINGS["rayleigh_q_abs_f32"]
rayleigh_q_ext = _BINDINGS["rayleigh_q_ext"]
rayleigh_q_ext_f32 = _BINDINGS["rayleigh_q_ext_f32"]
rayleigh_q_sca = _BINDINGS["rayleigh_q_sca"]
rayleigh_q_sca_f32 = _BINDINGS["rayleigh_q_sca_f32"]
relative_index = _BINDINGS["relative_index"]
relative_index_f32 = _BINDINGS["relative_index_f32"]
size_parameter = _BINDINGS["size_parameter"]
size_parameter_f32 = _BINDINGS["size_parameter_f32"]
terms = _BINDINGS["terms"]
terms_f32 = _BINDINGS["terms_f32"]
work_len = _BINDINGS["work_len"]
work_len_f32 = _BINDINGS["work_len_f32"]

__all__ = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "MieError",
    "NearLimitWarning",
    "NoValueError",
    "UncertainComplex",
    "__version__",
    "amplitude_s1",
    "amplitude_s1_f32",
    "amplitude_s2",
    "amplitude_s2_f32",
    "asymmetry",
    "asymmetry_f32",
    "coefficients",
    "coefficients_f32",
    "cross_section",
    "cross_section_f32",
    "linear_polarization",
    "linear_polarization_f32",
    "mueller_s11",
    "mueller_s11_f32",
    "mueller_s12",
    "mueller_s12_f32",
    "mueller_s33",
    "mueller_s33_f32",
    "mueller_s34",
    "mueller_s34_f32",
    "phase_function",
    "phase_function_f32",
    "q_abs",
    "q_abs_f32",
    "q_back",
    "q_back_f32",
    "q_ext",
    "q_ext_f32",
    "q_pr",
    "q_pr_f32",
    "q_sca",
    "q_sca_f32",
    "rayleigh_q_abs",
    "rayleigh_q_abs_f32",
    "rayleigh_q_ext",
    "rayleigh_q_ext_f32",
    "rayleigh_q_sca",
    "rayleigh_q_sca_f32",
    "relative_index",
    "relative_index_f32",
    "size_parameter",
    "size_parameter_f32",
    "terms",
    "terms_f32",
    "work_len",
    "work_len_f32",
]
