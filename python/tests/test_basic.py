"""Check helper results and per-call C errors."""

import struct

import pytest
import ricemath_mie as mie


def test_example() -> None:
    """Given the C example inputs, return its documented output."""
    x = mie.size_parameter(0.5, 0.55, 1.0)
    m = mie.relative_index(1.33, 1.0)
    assert f"{x:.15g}" == "5.71198664289053"
    assert f"{m.real:.15g} {m.imag:.15g}" == "1.33 0"
    assert mie.work_len(x) == 46


# Expected hex comes from one native Rust fixture_results run, checked against the core.
@pytest.mark.parametrize(
    ("name", "args", "bits64", "bits32"),
    [
        ("terms", (9.999999974752427e-07,), "4008000000000000", "40400000"),
        ("terms", (0.10000000149011612,), "4018000000000000", "40c00000"),
        ("work_len", (9.999999974752427e-07,), "4018000000000000", "40c00000"),
        ("work_len", (0.10000000149011612,), "4028000000000000", "41400000"),
        (
            "size_parameter",
            (9.999999717180685e-10, 4.0000000467443897e-07, 1.0),
            "3f9015bf874dfcc3",
            "3c80adfc",
        ),
        (
            "size_parameter",
            (9.999999717180685e-10, 4.0000000467443897e-07, 1.3300000429153442),
            "3f95649af02d2451",
            "3cab24d7",
        ),
        (
            "relative_index",
            ((1.5 + 0j), 1.0),
            "3ff8000000000000,0000000000000000",
            "3fc00000,00000000",
        ),
        (
            "relative_index",
            ((1.5 + 0j), 1.3300000429153442),
            "3ff20b8c791e51ca,0000000000000000",
            "3f905c64,00000000",
        ),
        ("cross_section", (0.0, 9.999999717180685e-10), "0000000000000000", "00000000"),
        (
            "cross_section",
            (9.999999682655225e-21, 9.999999717180685e-10),
            "3825616d05a0a107",
            "012b0b69",
        ),
        (
            "rayleigh_q_sca",
            (9.999999974752427e-07, (1.3300000429153442 + 0j)),
            "3ac12cb895e8645a",
            "160965c6",
        ),
        ("rayleigh_q_sca", (9.999999974752427e-07, (1.5 + 0j)), "3ad1d9191f9399e4", "168ec8ca"),
        (
            "rayleigh_q_abs",
            (9.999999974752427e-07, (1.3300000429153442 + 0j)),
            "0000000000000000",
            "00000000",
        ),
        (
            "rayleigh_q_abs",
            (9.999999974752427e-07, (1.5 + 0.009999999776482582j)),
            "3e55668527ffb914",
            "32ab342a",
        ),
        (
            "rayleigh_q_ext",
            (9.999999974752427e-07, (1.3300000429153442 + 0j)),
            "3ac12cb895e8645a",
            "160965c6",
        ),
        ("rayleigh_q_ext", (9.999999974752427e-07, (1.5 + 0j)), "3ad1d9191f9399e4", "168ec8ca"),
    ],
)
def test_core_bits(name: str, args: tuple[complex, ...], bits64: str, bits32: str) -> None:
    """Given two valid inputs per helper, preserve Rust bits in both precisions."""
    for suffix, expected, fmt in (("", bits64, "<d"), ("_f32", bits32, "<f")):
        result = getattr(mie, name + suffix)(*args)
        values = (result.real, result.imag) if isinstance(result, complex) else (result,)
        assert ",".join(struct.pack(fmt, value)[::-1].hex() for value in values) == expected
        assert isinstance(
            result,
            int
            if name in {"terms", "work_len"}
            else complex
            if name == "relative_index"
            else float,
        )


@pytest.mark.parametrize(
    ("name", "args", "code", "field"),
    [
        ("terms", (2e4,), 257, "x"),
        ("size_parameter", (0.5, -0.55, 1.0), 513, "wavelength"),
        ("size_parameter", (float("nan"), float("inf"), 1.0), 257, "radius"),
        ("relative_index", (1.5, float("inf")), 513, "n_medium"),
        ("rayleigh_q_sca", (1.0, complex(1.5, -0.1)), 513, "m"),
    ],
)
def test_invalid(name: str, args: tuple[complex, ...], code: int, field: str) -> None:
    """Given invalid inputs, identify the first bad argument in each precision."""
    for suffix in ("", "_f32"):
        with pytest.raises(mie.InvalidInputError) as caught:
            getattr(mie, name + suffix)(*args)
        error = caught.value
        assert (error.code, error.status, error.position) == (code, 1, (code >> 8) - 1)
        assert error.field == field
        assert error.reason and error.kind_name == "invalid_input"
