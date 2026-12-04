"""Generate series bindings with caller-local work and coefficient arrays."""

import ctypes as ct
import inspect
from collections.abc import Callable

from ._errors import check
from ._native import COMPLEX, COMPLEX_F32, ERROR_DETAIL, LIB

FUNCTIONS = {
    **dict.fromkeys(("q_ext", "q_sca", "q_abs", "asymmetry", "q_pr", "q_back"), ("x m", "s")),
    **dict.fromkeys(("amplitude_s1", "amplitude_s2"), ("x m mu", "c")),
    **dict.fromkeys(
        (
            "mueller_s11",
            "mueller_s12",
            "mueller_s33",
            "mueller_s34",
            "phase_function",
            "linear_polarization",
        ),
        ("x m mu", "s"),
    ),
    "coefficients": ("x m", "n"),
}


def make_function(name: str, description: tuple[str, str], suffix: str) -> Callable:
    """Build a binding with C parameter names and independent call storage."""
    names, result = description
    scalar, pair = (ct.c_float, COMPLEX_F32) if suffix else (ct.c_double, COMPLEX)
    signature = inspect.Signature(
        [
            inspect.Parameter(
                key,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=complex | float if key == "m" else float,
            )
            for key in names.split()
        ],
        return_annotation={"s": float, "c": complex, "n": tuple[list[complex], list[complex]]}[
            result
        ],
    )
    native = getattr(LIB, "rm_mie_" + name + suffix)
    count = getattr(LIB, "rm_mie_" + ("terms" if result == "n" else "work_len") + suffix)

    def function(
        *args: complex, **kwargs: complex
    ) -> float | complex | tuple[list[complex], list[complex]]:
        bound = signature.bind(*args, **kwargs)
        converted = [
            pair(complex(value).real, complex(value).imag) if key == "m" else scalar(value)
            for key, value in bound.arguments.items()
        ]
        length, length_detail = ct.c_size_t(), ERROR_DETAIL()
        code = count(converted[0], ct.byref(length), ct.byref(length_detail))
        # Let the requested function report its own input error after a failed count.
        n = 1 if code else length.value
        work = (pair * n)()
        output = {"s": scalar, "c": pair, "n": ct.c_size_t}[result]()
        buffers = [work, n]
        if result == "n":
            other = (pair * n)()
            buffers += [other, n]
        detail = ERROR_DETAIL()
        check(native(*converted, *buffers, ct.byref(output), ct.byref(detail)), detail)
        if result == "n":
            return (
                [complex(z.re, z.im) for z in work[: output.value]],
                [complex(z.re, z.im) for z in other[: output.value]],
            )
        return complex(output.re, output.im) if result == "c" else output.value

    function.__name__ = name + suffix
    function.__doc__ = f"Compute {name} through the C library ({'f32' if suffix else 'f64'})."
    function.__annotations__ = {p.name: p.annotation for p in signature.parameters.values()}
    function.__annotations__["return"] = signature.return_annotation
    function.__signature__ = signature
    return function


for _name, _description in FUNCTIONS.items():
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = make_function(_name, _description, _suffix)
