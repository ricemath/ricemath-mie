"""Check measured arguments of the plain helpers against the C propagation."""

import math
import warnings

from typing import Any

import pyrmathmie as _mie
import pytest

mie: Any = _mie  # the tests pass a duck-typed measured class, so the typed stubs are bypassed


class M:
    """A tiny measured type: first-order propagation through linear forms."""

    def __init__(
        self, nominal: float, std_dev: float, terms: dict[int, float] | None = None
    ) -> None:
        """Start a fresh independent variable unless terms are given."""
        self.nominal, self.std_dev = nominal, std_dev
        self.terms = terms if terms is not None else {id(self): std_dev}

    def _make(self, nominal: float, terms: dict[int, float]) -> "M":
        return M(nominal, math.sqrt(sum(v * v for v in terms.values())), terms)

    def __add__(self, other: "M | float") -> "M":
        """Add a number or another measured value."""
        o_terms = other.terms if isinstance(other, M) else {}
        o_nom = other.nominal if isinstance(other, M) else other
        keys = {*self.terms, *o_terms}
        return self._make(
            self.nominal + o_nom, {k: self.terms.get(k, 0.0) + o_terms.get(k, 0.0) for k in keys}
        )

    __radd__ = __add__

    def __sub__(self, other: "M | float") -> "M":
        """Subtract a number or another measured value."""
        o_terms = other.terms if isinstance(other, M) else {}
        o_nom = other.nominal if isinstance(other, M) else other
        keys = {*self.terms, *o_terms}
        return self._make(
            self.nominal - o_nom, {k: self.terms.get(k, 0.0) - o_terms.get(k, 0.0) for k in keys}
        )

    def __rmul__(self, g: float) -> "M":
        """Scale by a plain number."""
        return self._make(g * self.nominal, {k: g * v for k, v in self.terms.items()})


def test_plain_unchanged() -> None:
    """Given plain numbers, the result is the plain float."""
    assert type(mie.size_parameter(1.0, 0.5, 1.0)) is float


def test_measured_matches_derivative() -> None:
    """Given a measured radius, the std_dev is 2 pi / wavelength / n times its own."""
    x = mie.size_parameter(M(1.0, 0.01), 0.5, 1.0)
    assert x.nominal == mie.size_parameter(1.0, 0.5, 1.0)
    assert x.std_dev == pytest.approx(2 * math.pi / 0.5 * 0.01)


def test_same_input_difference_is_zero() -> None:
    """Given one input reused in two calls, the difference has no uncertainty."""
    r = M(1.0, 0.01)
    assert (mie.size_parameter(r, 0.5, 1.0) - mie.size_parameter(r, 0.5, 1.0)).std_dev == 0.0


def test_exact_measured_gives_zero() -> None:
    """Given std_dev 0 everywhere, the uncertainty is zero."""
    assert mie.cross_section(M(1.0, 0.0), M(2.0, 0.0)).std_dev == 0.0


def test_complex_result_and_mixed() -> None:
    """Given a measured index, both parts are returned."""
    out = mie.relative_index(M(1.5, 0.01), 1.0)
    assert out.unavailable == {}
    assert out.real.std_dev == pytest.approx(0.01)
    assert mie.rayleigh_q_sca(0.1, M(1.5, 0.01)).std_dev > 0


def test_bad_std_dev_and_array() -> None:
    """Given a bad std_dev, raise the binding error; arrays of measured raise TypeError."""
    with pytest.raises(mie.MieError, match="std_dev"):
        mie.size_parameter(M(1.0, -1.0), 0.5, 1.0)
    with pytest.raises(TypeError, match="scalar"):
        mie.size_parameter([M(1.0, 0.1)], 0.5, 1.0)
    with pytest.raises(mie.InvalidInputError):
        mie.size_parameter(M(-1.0, 0.1), 0.5, 1.0)


def test_near_limit_warns() -> None:
    """Given a radius within 2 std_dev of zero, warn naming the input."""
    with warnings.catch_warnings(record=True) as caught:
        warnings.simplefilter("always")
        mie.size_parameter(M(0.01, 0.01), 0.5, 1.0)
    assert any(
        issubclass(w.category, mie.NearLimitWarning) and "radius" in str(w.message) for w in caught
    )
