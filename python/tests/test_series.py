"""Check series results, coefficients, and native input errors."""

import pytest
import ricemath_mie as mie


def test_example() -> None:
    """Given the C example inputs, return the documented formatted values."""
    x = mie.size_parameter(0.5, 0.55, 1.0)
    m = mie.relative_index(1.33, 1.0)
    for name, expected in (
        ("q_ext", "3.92639210421455"),
        ("q_sca", "3.92639210421455"),
        ("q_abs", "0"),
        ("asymmetry", "0.855569147269044"),
    ):
        assert f"{getattr(mie, name)(x, m):.15g}" == expected
    assert f"{mie.cross_section(mie.q_sca(x, m), 0.5):.15g}" == "3.08378114742835"
    for mu, expected in (
        (-1, "0.0102390345096381"),
        (0, "0.00750128811449071"),
        (1, "2.67545744925453"),
    ):
        assert f"{mie.phase_function(x, m, mu):.15g}" == expected
    value = mie.amplitude_s1(x, m, 1)
    assert f"{value.real:.15g} {value.imag:.15g}" == "32.0263940431061 -7.14582038829476"
    assert f"{mie.q_ext_f32(x, m):.6g}" == "3.92639"


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args", "code", "field"),
    [
        ("q_ext", (2e4, 1.33), 257, "x"),
        ("amplitude_s1", (2.0, 1.5, 1.5), 769, "mu"),
        ("coefficients", (2e4, 1.33), 257, "x"),
    ],
)
def test_invalid(name: str, args: tuple[float, ...], code: int, field: str, suffix: str) -> None:
    """Given invalid inputs, retain the native error even after a failed count query."""
    with pytest.raises(mie.InvalidInputError) as caught:
        getattr(mie, name + suffix)(*args)
    assert (caught.value.code, caught.value.field) == (code, field)
    assert caught.value.reason


def test_coefficients() -> None:
    """Given a real index, return complete coefficient lists with energy conservation."""
    a, b = mie.coefficients(2.0, 1.5)
    assert isinstance(a, list)
    assert isinstance(b, list)
    assert len(a) == len(b) == mie.terms(2.0)
    assert abs(a[0].real - abs(a[0]) ** 2) < 1e-15
    assert mie.q_abs(2.0, 1.5) == 0.0
