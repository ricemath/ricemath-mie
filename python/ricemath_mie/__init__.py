"""Mie scattering helpers over the standard-library ctypes C interface."""

from . import _basic, _series
from ._errors import InvalidInputError, MieError, NoValueError
from ._native import LIB, LibraryNotFoundError

__all__ = []
for _module in (_basic, _series):
    for _name in _module.FUNCTIONS:
        for _suffix in ("", "_f32"):
            __all__ += [_name + _suffix]
            globals()[_name + _suffix] = getattr(_module, _name + _suffix)
__all__ += [
    "InvalidInputError",
    "LibraryNotFoundError",
    "MieError",
    "NoValueError",
    "__version__",
]
__version__: str = LIB.rm_mie_version().decode("utf-8")
