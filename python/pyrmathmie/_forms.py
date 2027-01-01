"""Shared type dispatch for the generated Python number forms."""

import ctypes as ct
import functools
import importlib
import inspect
import sys
from collections.abc import Callable
from fractions import Fraction
from typing import Any

from ._forms_generated import FORMS


class _Ratio(ct.Structure):
    """The caller-owned exact input and output of the C ratio ABI."""

    _fields_ = (("num", ct.c_int64), ("den", ct.c_int64))


def _is_float32(value: object) -> bool:
    """Recognize numpy's scalar only when its module is already loaded."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and type(value) is getattr(numpy, "float32", None)


def _checked(value: object) -> object:
    """Refuse integer rounding, including in mixed float calls."""
    if isinstance(value, bool):
        msg = "bool is not a real argument"
        raise TypeError(msg)
    if isinstance(value, int) and (not -(2**63) <= value < 2**63 or int(float(value)) != value):
        msg = "integer must fit int64 and be exactly representable as a float"
        raise ValueError(msg)
    return float(value) if isinstance(value, int | Fraction) else value


def _ratio(value: int | Fraction) -> _Ratio:
    """Build a ratio without ctypes silently wrapping a large integer."""
    value = Fraction(value)
    if not (-(2**63) <= value.numerator < 2**63 and 0 < value.denominator < 2**63):
        msg = "ratio numerator and denominator must fit int64"
        raise ValueError(msg)
    return _Ratio(value.numerator, value.denominator)


def _call_ratio(name: str, values: list, description: dict) -> object:
    """Call a generated C ratio form with call-local output and work storage."""
    native = importlib.import_module("._native", __package__)
    package = importlib.import_module(__package__)
    pair, detail = native.COMPLEX, native.ERROR_DETAIL()
    kinds = description["kinds"]
    converted = [
        pair(complex(v).real, complex(v).imag) if k == "c" else _ratio(v)
        for v, k in zip(values, kinds, strict=True)
    ]
    types = [pair if k == "c" else _Ratio for k in kinds]
    buffers = []
    if description["buffers"]:
        length = (
            package.terms(float(values[0]))
            if description["buffers"] == "coefficients"
            else package.work_len(float(values[0]))
        )
        buffers = [(pair * length)(), length]
        types += [ct.POINTER(pair), ct.c_size_t]
        if description["buffers"] == "coefficients":
            buffers += [(pair * length)(), length]
            types += [ct.POINTER(pair), ct.c_size_t]
    result_type = (
        _Ratio
        if description["ratio"] == "exact"
        else {"s": ct.c_double, "c": pair, "n": ct.c_size_t}[description["result"]]
    )
    output = result_type()
    function = getattr(native.LIB, f"rm_mie_{name}_ratio")
    function.argtypes = [*types, ct.POINTER(result_type), ct.POINTER(native.ERROR_DETAIL)]
    function.restype = ct.c_int32
    code = function(*converted, *buffers, ct.byref(output), ct.byref(detail))
    if code:
        error = (
            package.InvalidInputError
            if native.LIB.rm_mie_error_kind(code) == 1
            else package.NoValueError
        )
        if package.BACKEND == "pyo3":
            status = native.LIB.rm_mie_error_kind(code)
            kind_name = native.LIB.rm_mie_error_kind_name(code).decode()
            failure = error(f"{kind_name}: {detail.field.decode()}: {detail.reason.decode()}")
            failure.code, failure.status, failure.kind_name = code, status, kind_name
            failure.position = (code >> 8) - 1 if code >= 256 else None
            failure.field, failure.reason = detail.field.decode(), detail.reason.decode()
            raise failure
        raise error(code, detail)
    if description["buffers"] == "coefficients":
        return tuple([complex(z.re, z.im) for z in buffers[i][: output.value]] for i in (0, 2))
    if description["ratio"] == "exact":
        return Fraction(output.num, output.den)
    return complex(output.re, output.im) if description["result"] == "c" else output.value


def _check_rounded(reals: list, description: dict) -> None:
    """Check every integer before a rounded or mixed calculation."""
    if description["ratio"] != "exact" or any(isinstance(v, float) for v in reals):
        for value in reals:
            _checked(value)


def _wrap(name: str, plain: Callable, single: Callable) -> Callable:
    """Use one public name and keep the selected plain backend for float calls."""
    description = FORMS[name]
    signature = inspect.Signature(
        [
            inspect.Parameter(
                key,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=complex | float if k == "c" else float | int | Fraction,
            )
            for key, k in zip(description["names"], description["kinds"], strict=True)
        ]
    )

    @functools.wraps(plain)
    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = list(bound.arguments.values())
        reals = [v for v, k in zip(values, description["kinds"], strict=True) if k == "s"]
        if any(isinstance(v, bool) for v in values):
            msg = "bool is not a real argument"
            raise TypeError(msg)
        if reals and all(_is_float32(v) for v in reals):
            if description["f32"] == "-":
                msg = "this function has no f32 form"
                raise TypeError(msg)
            return single(
                *[
                    float(v) if k == "s" else v
                    for v, k in zip(values, description["kinds"], strict=True)
                ]
            )
        if any(isinstance(v, int | Fraction) for v in reals):
            _check_rounded(reals, description)
            if all(isinstance(v, int | Fraction) for v in reals):
                if description["ratio"] == "-":
                    msg = "this function has no ratio form"
                    raise TypeError(msg)
                return _call_ratio(name, values, description)
            values = [
                _checked(v) if k == "s" else v
                for v, k in zip(values, description["kinds"], strict=True)
            ]
        return plain(*values)

    function.__annotations__ = {p.name: p.annotation for p in signature.parameters.values()}
    function.__annotations__["return"] = {"s": float, "c": complex, "n": int}[description["result"]]
    if description["buffers"] == "coefficients":
        function.__annotations__["return"] = tuple[list[complex], list[complex]]
    vars(function)["__signature__"] = signature.replace(
        return_annotation=function.__annotations__["return"]
    )
    return function


def _install(bindings: dict[str, Callable[..., Any]]) -> None:
    """Install the generated forms without adding suffix names to the public API."""
    for name in FORMS.keys() & bindings.keys():
        bindings[name] = _wrap(name, bindings[name], bindings[name + "_f32"])
