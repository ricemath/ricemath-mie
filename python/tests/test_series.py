"""Check series results, coefficients, and native input errors."""

import ctypes as ct
import struct

import pytest
import ricemath_mie as mie
from ricemath_mie import _series
from ricemath_mie._native import COMPLEX, COMPLEX_F32, LIB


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


# Expected hex captured from one native Rust fixture_results run, which checks
# each result directly against the core. Inputs are f32-representable in both modes.
@pytest.mark.parametrize(
    ("name", "bits64", "bits32"),
    [
        ("q_ext", "3ffcc6521fb96d56 3ffd00662fd901cb", "3fe6328f 3fe8032d"),
        ("q_sca", "3ffcc6521fb96d56 3ffb971feaaaa640", "3fe6328f 3fdcb8fb"),
        ("q_abs", "0000000000000000 3fb6946452e5b8b0", "00000000 3db4a320"),
        ("asymmetry", "3fe407cee46dc09b 3fe42ab6029ea834", "3f203e77 3f2155af"),
        ("q_pr", "3fe586b2bfac64b8 3fe73a3deb052c18", "3f2c3594 3f39d1ee"),
        ("q_back", "3fd2dd2ece8a1888 3fd109a7d768b041", "3e96e972 3e884d3c"),
        (
            "amplitude_s1",
            "3ff32b0b75e9e6da,bff4a7c73c8def5d 3fb2c34825c1789e,3f9da5deb955fcd1",
            "3f99585b,bfa53e3a 3d961a4a,3ced2e9f",
        ),
        (
            "amplitude_s2",
            "3ff311e863c8af18,bfe9c561410a269b 3fe0132b2a25acbc,3fa16bb7da5fcdca",
            "3f988f43,bf4e2b0a 3f009957,3d0b5d77",
        ),
        ("mueller_s11", "4004af0c48fb5e02 3fc09f23cdf5e748", "40257862 3e04f919"),
        ("mueller_s12", "bfe085cfc7b546fc 3fbfa74c80b11cf8", "bf042e80 3dfd3a5a"),
        ("mueller_s33", "4003bd86882778c4 3fa35ae203fdae30", "401dec34 3d1ad712"),
        ("mueller_s34", "3fe25cfd522c3f15 bf88adf020a3c9e8", "3f12e7ec bc456f38"),
        ("phase_function", "3fbd498ca4064b8c 3f788bb913eec888", "3dea4c67 3bc45dc4"),
        ("linear_polarization", "3fc98ff77061e0cc bfee783d6ef34bc7", "3e4c7fbf bf73c1ec"),
    ],
)
def test_core_bits(name: str, bits64: str, bits32: str) -> None:
    """Given two inputs, when either precision runs, then preserve Rust core bits."""
    imaginary = struct.unpack("<f", struct.pack("<f", 0.01))[0]
    for suffix, expected, fmt in (("", bits64, "<d"), ("_f32", bits32, "<f")):
        for (m, mu), bits in zip(
            ((1.5, 0.5), (complex(1.5, imaginary), -0.5)), expected.split(), strict=True
        ):
            args = (
                (2.0, m, mu)
                if name.startswith(("amplitude", "mueller"))
                or name in ("phase_function", "linear_polarization")
                else (2.0, m)
            )
            value = getattr(mie, name + suffix)(*args)
            assert isinstance(value, complex if name.startswith("amplitude") else float)
            parts = (value.real, value.imag) if isinstance(value, complex) else (value,)
            assert ",".join(struct.pack(fmt, v)[::-1].hex() for v in parts) == bits


# Full coefficient arrays captured from a separate direct Rust core run.
@pytest.mark.parametrize(
    ("imaginary", "bits64", "bits32"),
    [
        (
            0.0,
            (
                "382a2a5e6174116d,bc0cefa2366549e4,32aa00c6db7fa628,b94cd89991f4b6f9,2d06bd2c8cd8"
                "0b50,b67af994e57fc840,32d45d05bc70bfc1,b9620ce17f03a47a,2d34908bd599bb0f,b69223a"
                "90c04ee05,2779aa02827ea71d,b3b4438ee6af592b"
            ),
            (
                "015152fd,a0677d17,00000000,8a66c4cd,80000000,80000000,80000000,00000000,80000000"
                ",00000000,80000000,00000000"
            ),
        ),
        (
            0.009999999776482582,
            (
                "3baf5f986dbaef73,bc0cf019e6ca05fb,38ed89bfdbcab4f1,b94cd926b9b9323d,361afac48234"
                "25ea,b67afa201aef7d53,390bb2372d53067d,b962189be558c4bd,363bd644d2980e58,b69223a"
                "90c04ee05,335f0d2b3c2473e0,b3b4438ee6af592b"
            ),
            (
                "1d7afcc4,a06780ce,076c4dfe,8a66c934,00000000,80000000,91098c84,01404eab,80001833"
                ",00000000,80000000,00000000"
            ),
        ),
    ],
)
def test_coefficient_bits(imaginary: float, bits64: str, bits32: str) -> None:
    """Given two indices, when coefficients run, then all orders retain Rust bits."""
    x = struct.unpack("<f", struct.pack("<f", 1e-6))[0]
    for suffix, expected, fmt in (("", bits64, "<d"), ("_f32", bits32, "<f")):
        a, b = getattr(mie, "coefficients" + suffix)(x=x, m=complex(1.5, imaginary))
        assert len(a) == len(b) == getattr(mie, "terms" + suffix)(x)
        parts = [v for z in a + b for v in (z.real, z.imag)]
        assert ",".join(struct.pack(fmt, v)[::-1].hex() for v in parts) == expected


@pytest.mark.parametrize("name", _series.FUNCTIONS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_call_storage(name: str, suffix: str, monkeypatch: pytest.MonkeyPatch) -> None:
    """Given repeated calls, when C runs, then buffers and details belong to each call."""
    count_name = "rm_mie_" + ("terms" if name == "coefficients" else "work_len") + suffix
    native_name = "rm_mie_" + name + suffix
    count, native = getattr(LIB, count_name), getattr(LIB, native_name)
    calls, details = [], []
    offset = 3 if "mu" in _series.FUNCTIONS[name][0].split() else 2

    def counted(*args: object) -> int:
        details.append(args[-1])
        return count(*args)

    def called(*args: object) -> int:
        calls.append(args)
        details.append(args[-1])
        return native(*args)

    monkeypatch.setattr(LIB, count_name, counted)
    monkeypatch.setattr(LIB, native_name, called)
    function = _series.make_function(name, _series.FUNCTIONS[name], suffix)
    inputs = {"m": 1.5, "x": 2.0}
    if offset == 3:
        inputs["mu"] = 0.5
    assert function(**inputs) == function(**inputs)
    assert len(calls) == 2
    assert len({ct.cast(detail, ct.c_void_p).value for detail in details}) == 4
    buffers = [args[offset] for args in calls]
    if name == "coefficients":
        buffers += [args[offset + 2] for args in calls]
    assert len({ct.addressof(buffer) for buffer in buffers}) == len(buffers)
    for buffer in buffers:
        assert buffer._type_ is (COMPLEX_F32 if suffix else COMPLEX)
        assert len(buffer) == (mie.terms_f32(2.0) if suffix else mie.terms(2.0)) * (
            1 if name == "coefficients" else 2
        )
