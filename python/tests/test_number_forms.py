"""Check type dispatch against the native forms and the number-form catalogue."""

from fractions import Fraction

import pyrmathmie as mie
import pytest


def test_integer_is_never_silently_rounded() -> None:
    """Given an unrepresentable integer, when rounded forms run, then they refuse it."""
    with pytest.raises(ValueError, match="integer"):
        mie.cross_section(2**53 + 1, 1.0)
    with pytest.raises(ValueError, match="integer"):
        mie.cross_section(2**53 + 1, 1)


def test_ratio_dispatch() -> None:
    """Given exact input types, when called, then the ratio form accepts them."""
    assert mie.size_parameter(Fraction(1, 2), Fraction(1, 2), Fraction(133, 100)) == (
        mie.size_parameter(0.5, 0.5, 1.33)
    )


def test_boolean_is_refused() -> None:
    """Given a bool, when a real argument is bound, then it is refused."""
    with pytest.raises(TypeError):
        mie.cross_section(True, 1.0)
