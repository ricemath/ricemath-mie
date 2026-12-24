"""Accept measured numbers in the plain helpers; plain calls keep their own fast path.

A measured number is any object with numeric `nominal` and `std_dev` attributes. These
attributes are read only after an argument is found that is not a plain number. A plain
call goes straight to the wrapped function.
"""

import ctypes as ct
import functools
import importlib
import math
import warnings
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Any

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
_NOTE_NEAR_LIMIT, _NOTE_UNAVAILABLE = 1, 2


class NearLimitWarning(UserWarning):
    """An input is near a limit or a seam; the result keeps its value and uncertainty."""


@dataclass
class UncertainComplex:
    """A complex result of measured inputs: `real` and `imag` are measured or None."""

    real: object
    imag: object
    unavailable: dict[str, str] = field(default_factory=dict)


def make_errors(base: type) -> dict[int, type]:
    """Build the propagation error classes over the binding's MieError class."""

    def init(self: Exception, status: int, name: str, reason: str) -> None:
        vars(self).update(code=status, status=status, field=name, reason=reason)
        vars(self)["kind_name"] = type(self).__name__
        Exception.__init__(self, f"{type(self).__name__}: {name}: {reason}")

    def make(name: str, other: type, doc: str) -> type:
        return type(name, (base, other), {"__init__": init, "__doc__": doc})

    return {
        6: make("BadStdDevError", ValueError, "A std_dev is negative, infinite or NaN."),
        7: make("BadCorrelationError", ValueError, "The correlation matrix is not valid."),
        8: make("UnavailableError", ArithmeticError, "Every output is unavailable."),
    }


def _is_measured(value: object) -> bool:
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _is_array(value: object) -> bool:
    return isinstance(value, list | tuple) or type(value).__name__ == "ndarray"


def _correlation(measured: list, sds: list[float], slots: list[int]) -> ct.Array | None:
    """Build the C correlation matrix from the caller type's covariance function, if any."""
    cov: Callable[..., Any] | None = getattr(type(measured[0]), "covariance", None)
    if cov is None or not callable(cov):
        return None
    n = len(sds)
    matrix = [0.0] * (n * n)
    for i in range(n):
        matrix[i * n + i] = 1.0
    for a, ia in zip(measured, slots, strict=True):
        for b, ib in zip(measured, slots, strict=True):
            if ia != ib and sds[ia] > 0 and sds[ib] > 0:
                matrix[ia * n + ib] = max(-1.0, min(1.0, float(cov(a, b)) / (sds[ia] * sds[ib])))
    return (ct.c_double * len(matrix))(*matrix)


def _inputs(name: str, args: tuple, kwargs: dict) -> tuple:
    """Split the call into nominal arguments, measured objects, slots and C inputs."""
    values = dict(zip(_ARGS[name], args, strict=False))
    values.update(kwargs)
    for key, value in values.items():
        if _is_array(value) and any(_is_measured(v) for v in value):
            message = f"{name}: {key} must be a scalar; measured array elements are not accepted"
            raise TypeError(message)
    nominal_args: dict = {}
    measured: list = []
    slots: list[int] = []
    flat: list[float] = []
    sds: list[float] = []
    for key in _ARGS[name]:
        if key not in values:
            continue
        v = values[key]
        sd = float(v.std_dev) if _is_measured(v) else 0.0
        nominal_args[key] = v.nominal if _is_measured(v) else v
        if _is_measured(v):
            measured.append(v)
            slots.append(len(flat))
        point = complex(nominal_args[key])
        flat += [point.real, point.imag] if key == "m" else [point.real]
        sds += [sd, 0.0] if key == "m" else [sd]
    return nominal_args, measured, slots, flat, sds


def _call_c(name: str, flat: list[float], sds: list[float], extra: tuple) -> tuple:
    """Run the C propagation; return the notes, the gradient and the library."""
    native_module = importlib.import_module("._native", __package__)
    lib = native_module.LIB
    n_in, n_out = len(flat), 2 if name == "relative_index" else 1
    out = [(ct.c_double * n_out)(), (ct.c_double * n_out)(), (ct.c_int32 * n_out)()]
    out_grad = (ct.c_double * (n_out * n_in))()
    detail = native_module.ERROR_DETAIL()
    native = getattr(lib, f"rm_mie_{name}_propagate")
    dp = ct.POINTER(ct.c_double)
    sig = [dp, dp, dp, dp, dp, ct.POINTER(ct.c_int32), dp, ct.POINTER(type(detail))]
    for attr, val in ("argtypes", sig), ("restype", ct.c_int32):
        setattr(native, attr, val)
    code = native(
        (ct.c_double * n_in)(*flat),
        (ct.c_double * n_in)(*sds),
        _correlation(*extra),
        *out,
        out_grad,
        ct.byref(detail),
    )
    if code:
        kind = lib.rm_mie_error_kind(code)
        errors = make_errors(importlib.import_module(__package__ or "pyrmathmie").MieError)
        raise errors.get(kind, errors[8])(kind, detail.field.decode(), detail.reason.decode())
    return out[2], out_grad, lib


def _propagate(name: str, plain: Callable, args: tuple, kwargs: dict) -> object:
    nominal_args, measured, slots, flat, sds = _inputs(name, args, kwargs)
    result = plain(**nominal_args)  # plain errors name the invalid nominal input
    notes, out_grad, lib = _call_c(name, flat, sds, (measured, sds, slots))
    n_in = len(flat)
    deltas = [v - v.nominal for v in measured]
    complex_out = name == "relative_index"
    parts = [result.real, result.imag] if complex_out else [result]
    labels = ("real", "imag") if complex_out else (name,)
    fields: list = []
    unavailable: dict[str, str] = {}
    for k, (part, label) in enumerate(zip(parts, labels, strict=True)):
        kind, position = notes[k] & 255, notes[k] >> 8
        grads = [out_grad[k * n_in + s] for s in slots]
        if kind == _NOTE_UNAVAILABLE or not all(math.isfinite(g) for g in grads):
            fields.append(None)
            unavailable[label] = (lib.rm_mie_note_text(notes[k]) or b"unavailable").decode()
            continue
        if kind == _NOTE_NEAR_LIMIT:
            names = _INPUTS[name]
            who = names[position - 1] if 0 < position <= len(names) else "an input"
            who = "m" if who.startswith("m_") else who
            warnings.warn(NearLimitWarning(f"near_limit: {who}"), stacklevel=4)
        total = part
        for g, delta in zip(grads, deltas, strict=True):
            total = total + g * delta
        fields.append(total)
    return UncertainComplex(fields[0], fields[1], unavailable) if complex_out else fields[0]


def wrap(name: str, plain: Callable) -> Callable:
    """Return `plain` with a measured-input path behind an unchanged plain fast path."""

    @functools.wraps(plain)
    def function(*args: object, **kwargs: object) -> object:
        for value in args:
            if type(value) not in _PLAIN:
                break
        else:
            for value in kwargs.values():
                if type(value) not in _PLAIN:
                    break
            else:
                return plain(*args, **kwargs)
        every: list[Any] = [*args, *kwargs.values()]
        if any(_is_measured(v) or (_is_array(v) and any(map(_is_measured, v))) for v in every):
            return _propagate(name, plain, args, kwargs)
        return plain(*args, **kwargs)

    function.__annotations__ = dict(getattr(plain, "__annotations__", {}))
    return function
