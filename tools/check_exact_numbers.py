# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Check Rust decimal literals without rounding their decimal values."""


def self_test() -> None:
    """Reject a rounded third before enabling the checker."""
    expected = "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    actual = check_text("0.3333333333333333", "case.rs")
    if actual != [expected]:
        raise AssertionError((expected, actual))


def check_text(text: str, path: str) -> list[str]:
    """Return exact-number violations in Rust text."""
    return []


if __name__ == "__main__":
    self_test()
