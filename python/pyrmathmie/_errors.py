"""Exceptions built from the detail belonging to each C call."""

from ._native import ERROR_DETAIL, LIB


class MieError(Exception):
    """A C error code and the detail of its failed call."""

    def __init__(self, code: int, detail: ERROR_DETAIL) -> None:
        """Decode the code and UTF-8 detail without retaining C state."""
        self.code: int = code
        self.status: int = LIB.rm_mie_error_kind(code)
        self.kind_name: str = LIB.rm_mie_error_kind_name(code).decode("utf-8")
        self.position: int | None = (code >> 8) - 1 if code >= 256 else None
        self.field: str = detail.field.decode("utf-8")
        self.reason: str = detail.reason.decode("utf-8")
        super().__init__(f"{self.kind_name}: {self.field}: {self.reason}")


class InvalidInputError(MieError, ValueError):
    """An argument violates the core input rules."""


class NoValueError(MieError, ArithmeticError):
    """Valid inputs have no finite result."""


def check(code: int, detail: ERROR_DETAIL) -> None:
    """Raise the exception corresponding to a nonzero C return code."""
    if code:
        error = {1: InvalidInputError, 2: NoValueError}.get(LIB.rm_mie_error_kind(code), MieError)
        raise error(code, detail)
