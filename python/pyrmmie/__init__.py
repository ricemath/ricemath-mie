"""Mie scattering helpers over the standard-library ctypes C interface."""

from . import _basic, _series
from ._errors import InvalidInputError, MieError, NoValueError
from ._native import LIB, LibraryNotFoundError

globals().update(
    {
        name + suffix: getattr(module, name + suffix)
        for module in (_basic, _series)
        for name in module.FUNCTIONS
        for suffix in ("", "_f32")
    }
)
__all__ = [  # noqa: F822 - the function names are bound by globals().update above
    "terms",
    "terms_f32",
    "work_len",
    "work_len_f32",
    "size_parameter",
    "size_parameter_f32",
    "relative_index",
    "relative_index_f32",
    "cross_section",
    "cross_section_f32",
    "rayleigh_q_sca",
    "rayleigh_q_sca_f32",
    "rayleigh_q_abs",
    "rayleigh_q_abs_f32",
    "rayleigh_q_ext",
    "rayleigh_q_ext_f32",
    "q_ext",
    "q_ext_f32",
    "q_sca",
    "q_sca_f32",
    "q_abs",
    "q_abs_f32",
    "asymmetry",
    "asymmetry_f32",
    "q_pr",
    "q_pr_f32",
    "q_back",
    "q_back_f32",
    "amplitude_s1",
    "amplitude_s1_f32",
    "amplitude_s2",
    "amplitude_s2_f32",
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
    "linear_polarization",
    "linear_polarization_f32",
    "coefficients",
    "coefficients_f32",
    "InvalidInputError",
    "LibraryNotFoundError",
    "MieError",
    "NoValueError",
    "__version__",
]
__version__: str = LIB.rm_mie_version().decode("utf-8")
