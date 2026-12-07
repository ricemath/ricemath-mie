"""Mie scattering helpers over the standard-library ctypes C interface."""

from . import _basic, _series
from ._errors import InvalidInputError, MieError, NoValueError
from ._native import LIB, LibraryNotFoundError

__all__ = [
    name + suffix
    for module in (_basic, _series)
    for name in module.FUNCTIONS
    for suffix in ("", "_f32")
]
globals().update(
    {
        name + suffix: getattr(module, name + suffix)
        for module in (_basic, _series)
        for name in module.FUNCTIONS
        for suffix in ("", "_f32")
    }
)
__all__ += [
    "InvalidInputError",
    "LibraryNotFoundError",
    "MieError",
    "NoValueError",
    "__version__",
]
__version__: str = LIB.rm_mie_version().decode("utf-8")
