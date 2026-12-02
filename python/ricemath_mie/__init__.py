"""Mie scattering helpers over the standard-library ctypes C interface."""

from . import _basic
from ._errors import InvalidInputError, MieError, NoValueError
from ._native import LIB, LibraryNotFoundError

__all__ = [name + suffix for name in _basic.FUNCTIONS for suffix in ("", "_f32")]
globals().update({name: getattr(_basic, name) for name in __all__})
__all__ += [
    "InvalidInputError",
    "LibraryNotFoundError",
    "MieError",
    "NoValueError",
    "__version__",
]
__version__: str = LIB.rm_mie_version().decode("utf-8")
