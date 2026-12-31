# Exact decimals must be dyadic; cited marks identify measurements, exact-ok marks limits
# or constant tables. Fractions use integer operands; mathematical constants round once.
"""Check scoped Rust literals without changing existing arithmetic."""


def self_test() -> None:
    """Reject a rounded fraction before implementing the scanner."""
    errors = check_text("0.3333333333333333", "case.rs")
    if errors != [
        "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark",
    ]:
        raise AssertionError(errors)


if __name__ == "__main__":
    self_test()
