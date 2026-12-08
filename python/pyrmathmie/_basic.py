"""Generate scalar and complex helpers from their argument descriptions."""

import ctypes as ct
import inspect
from collections.abc import Callable

from ._errors import check
from ._native import COMPLEX, COMPLEX_F32, ERROR_DETAIL, LIB

FUNCTIONS = {
    "terms": ("x", "s", "n"),
    "work_len": ("x", "s", "n"),
    "size_parameter": ("radius wavelength n_medium", "sss", "s"),
    "relative_index": ("m n_medium", "cs", "c"),
    "cross_section": ("q radius", "ss", "s"),
    **dict.fromkeys(("rayleigh_q_sca", "rayleigh_q_abs", "rayleigh_q_ext"), ("x m", "sc", "s")),
}


def make_function(name: str, description: tuple[str, str, str], suffix: str) -> Callable:
    """Build a typed helper with C argument names and Python keyword binding."""
    names, kinds, result = description
    scalar, pair = (ct.c_float, COMPLEX_F32) if suffix else (ct.c_double, COMPLEX)
    annotations = {"s": float, "c": complex | float, "n": int}
    signature = inspect.Signature(
        [
            inspect.Parameter(
                key, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=annotations[kind]
            )
            for key, kind in zip(names.split(), kinds, strict=True)
        ],
        return_annotation=complex if result == "c" else annotations[result],
    )
    native = getattr(LIB, "rm_mie_" + name + suffix)

    def function(*args: complex, **kwargs: complex) -> int | float | complex:
        bound = signature.bind(*args, **kwargs)
        converted = [
            pair(complex(value).real, complex(value).imag) if kind == "c" else scalar(value)
            for value, kind in zip(bound.arguments.values(), kinds, strict=True)
        ]
        output = {"s": scalar, "c": pair, "n": ct.c_size_t}[result]()
        detail = ERROR_DETAIL()
        check(native(*converted, ct.byref(output), ct.byref(detail)), detail)
        return complex(output.re, output.im) if result == "c" else output.value

    function.__name__ = name + suffix
    function.__doc__ = f"Compute {name} through the C library ({'f32' if suffix else 'f64'})."
    function.__annotations__ = {p.name: p.annotation for p in signature.parameters.values()}
    function.__annotations__["return"] = signature.return_annotation
    vars(function)["__signature__"] = signature
    return function


for _name, _description in FUNCTIONS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = make_function(_name, _description, _suffix)
