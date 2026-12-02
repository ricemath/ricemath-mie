"""Check helper results and per-call C errors."""

import ricemath_mie as mie


def test_example() -> None:
    """Given the C example inputs, return its documented output."""
    x = mie.size_parameter(0.5, 0.55, 1.0)
    m = mie.relative_index(1.33, 1.0)
    assert f"{x:.15g}" == "5.71198664289053"
    assert f"{m.real:.15g} {m.imag:.15g}" == "1.33 0"
    assert mie.work_len(x) == 46
