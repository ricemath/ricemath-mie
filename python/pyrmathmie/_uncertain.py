"""Accept measured numbers in the plain helpers; plain calls keep their own fast path.

A measured number is any object with numeric `nominal` and `std_dev` attributes. These
attributes are read only after an argument is found that is not a plain number. A plain
call goes straight to the wrapped function.
"""

import ctypes as ct
import functools
import math
import warnings
from collections.abc import Callable
from typing import Any

from ._native_types import ERROR_DETAIL

_PLAIN = frozenset({int, float, complex, bool})

# Input names of the C propagation call; a complex input counts twice (real, imaginary).
_INPUTS = {
    "size_parameter": ("radius", "wavelength", "n_medium"),
    "relative_index": ("m_re", "m_im", "n_medium"),
    "cross_section": ("q", "radius"),
    "rayleigh_q_sca": ("x", "m_re", "m_im"),
    "rayleigh_q_abs": ("x", "m_re", "m_im"),
    "rayleigh_q_ext": ("x", "m_re", "m_im"),
}
_ARGS = {
    "size_parameter": ("radius", "wavelength", "n_medium"),
    "relative_index": ("m", "n_medium"),
    "cross_section": ("q", "radius"),
    "rayleigh_q_sca": ("x", "m"),
    "rayleigh_q_abs": ("x", "m"),
    "rayleigh_q_ext": ("x", "m"),
}
_COMPLEX_OUT = frozenset({"relative_index"})
_NOTE_NEAR_LIMIT, _NOTE_UNAVAILABLE = 1, 2


class NearLimitWarning(UserWarning):
    """An input is near a limit or a seam; the result keeps its value and uncertainty."""


class UncertainComplex:
    """A complex result of measured inputs: `real` and `imag` are measured or None."""

    def __init__(self, real: Any, imag: Any, unavailable: dict[str, str]) -> None:
        """Keep the parts and the printable reason of each unavailable part."""
        self.real, self.imag, self.unavailable = real, imag, unavailable

    def __repr__(self) -> str:
        """Show both parts and the unavailable reasons."""
        return f"UncertainComplex(real={self.real!r}, imag={self.imag!r}, unavailable={self.unavailable!r})"


def make_errors(base: type) -> dict[str, type]:
    """Build the propagation error classes over the binding's MieError class."""

    def init(self: Any, status: int, field: str, reason: str) -> None:
        self.code, self.status, self.field, self.reason = status, status, field, reason
        self.kind_name = type(self).__name__
        Exception.__init__(self, f"{type(self).__name__}: {field}: {reason}")

    def make(name: str, other: type, doc: str) -> type:
        return type(name, (base, other), {"__init__": init, "__doc__": doc})

    return {
        6: make("BadStdDevError", ValueError, "A std_dev is negative, infinite or NaN."),
        7: make("BadCorrelationError", ValueError, "The correlation matrix is not valid."),
        8: make("UnavailableError", ArithmeticError, "Every output is unavailable."),
    }


def _is_measured(value: object) -> bool:
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _correlation(measured: list[Any], sds: list[float], n_in: int, slots: list[int]) -> Any:
    """Build the C correlation matrix from the caller type's covariance function, if any."""
    cov = getattr(type(measured[0]), "covariance", None) if measured else None
    if not callable(cov):
        return None
    matrix = [0.0] * (n_in * n_in)
    for i in range(n_in):
        matrix[i * n_in + i] = 1.0
    for a, ia in zip(measured, slots, strict=True):
        for b, ib in zip(measured, slots, strict=True):
            if ia != ib and sds[ia] > 0 and sds[ib] > 0:
                r = float(cov(a, b)) / (sds[ia] * sds[ib])
                matrix[ia * n_in + ib] = max(-1.0, min(1.0, r))
    return (ct.c_double * len(matrix))(*matrix)


def _propagate(name: str, plain: Callable, args: tuple, kwargs: dict, errors: dict) -> Any:
    from ._native import LIB  # the C library is needed only for measured inputs

    arg_names = _ARGS[name]
    values = dict(zip(arg_names, args, strict=False))
    values.update(kwargs)
    for key, value in values.items():
        if isinstance(value, (list, tuple)) or type(value).__name__ == "ndarray":
            if any(_is_measured(v) for v in value):
                message = f"{name}: {key} must be a scalar; measured array elements are not accepted"
                raise TypeError(message)
    nominal_args, measured, slots, flat, sds, deltas = {}, [], [], [], [], []
    for key in arg_names:
        if key not in values:
            continue
        v = values[key]
        if _is_measured(v):
            nominal = v.nominal
            nominal_args[key] = nominal
            point = complex(nominal)
            sd = float(v.std_dev)
            measured.append(v)
            slots.append(len(flat))
            deltas.append(v - nominal)
        else:
            nominal_args[key] = v
            point, sd = complex(v), 0.0
        if key == "m":
            flat += [point.real, point.imag]
            sds += [sd, 0.0]
        else:
            flat.append(point.real)
            sds.append(sd)
    result = plain(**nominal_args)  # plain errors name the invalid nominal input
    n_in = len(flat)
    n_out = 2 if name in _COMPLEX_OUT else 1
    out_value = (ct.c_double * n_out)()
    out_sd = (ct.c_double * n_out)()
    out_note = (ct.c_int32 * n_out)()
    out_grad = (ct.c_double * (n_out * n_in))()
    detail = ERROR_DETAIL()
    native = getattr(LIB, f"rm_mie_{name}_propagate")
    dp = ct.POINTER(ct.c_double)
    native.argtypes = [dp, dp, dp, dp, dp, ct.POINTER(ct.c_int32), dp, ct.POINTER(ERROR_DETAIL)]
    native.restype = ct.c_int32
    correlation = _correlation(measured, sds, n_in, slots)
    code = native(
        (ct.c_double * n_in)(*flat),
        (ct.c_double * n_in)(*sds),
        correlation,
        out_value,
        out_sd,
        out_note,
        out_grad,
        ct.byref(detail),
    )
    if code:
        kind = LIB.rm_mie_error_kind(code)
        cls = errors.get(kind, errors[8])
        field = detail.field.decode("utf-8")
        reason = detail.reason.decode("utf-8")
        raise cls(kind, field, reason)
    names = _INPUTS[name]
    parts = [result.real, result.imag] if n_out == 2 else [result]
    fields: list[Any] = []
    unavailable: dict[str, str] = {}
    labels = ("real", "imag") if n_out == 2 else (name,)
    for k in range(n_out):
        note = out_note[k]
        kind, position = note & 255, note >> 8
        if kind == _NOTE_UNAVAILABLE:
            fields.append(None)
            unavailable[labels[k]] = bytes(LIB.rm_mie_note_text(note) or b"unavailable").decode()
            continue
        if kind == _NOTE_NEAR_LIMIT:
            who = names[position - 1].split("_")[0] if 0 < position <= len(names) else "an input"
            who = "m" if names[position - 1].startswith("m_") else names[position - 1]
            warnings.warn(NearLimitWarning(f"near_limit: {who}"), stacklevel=4)
        grads = [out_grad[k * n_in + s] for s in slots]
        if not all(math.isfinite(g) for g in grads):
            fields.append(None)
            unavailable[labels[k]] = "the derivative is not finite"
            continue
        total = parts[k]
        for g, x, delta in zip(grads, measured, deltas, strict=True):
            total = total + g * delta
        fields.append(total)
    if n_out == 2:
        return UncertainComplex(fields[0], fields[1], unavailable)
    return fields[0]


def wrap(name: str, plain: Callable) -> Callable:
    """Return `plain` with a measured-input path behind an unchanged plain fast path."""
    holder: dict[int, type] = {}

    @functools.wraps(plain)
    def function(*args: Any, **kwargs: Any) -> Any:
        for value in args:
            if type(value) not in _PLAIN:
                break
        else:
            for value in kwargs.values():
                if type(value) not in _PLAIN:
                    break
            else:
                return plain(*args, **kwargs)
        every = (*args, *kwargs.values())
        arrays = [
            v
            for v in every
            if isinstance(v, (list, tuple)) or type(v).__name__ == "ndarray"
        ]
        if not any(_is_measured(v) for v in every) and not any(
            _is_measured(e) for a in arrays for e in a
        ):
            return plain(*args, **kwargs)
        if not holder:
            from . import MieError

            holder[0] = make_errors(MieError)  # type: ignore[assignment]
        return _propagate(name, plain, args, kwargs, holder[0])  # type: ignore[arg-type]

    return function
