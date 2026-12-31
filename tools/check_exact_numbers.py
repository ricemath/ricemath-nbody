# Exact fractions/dyadics; cited: measurements; exact-ok: limits/tables; -begin:/-end blocks.
"""Check Rust decimal literals without rounding their decimal values."""

from __future__ import annotations

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NUMBER = re.compile(
    r"(?:0[xX][0-9a-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+)"
    r"(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.(?!\.|[^\W\d]|_)[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))?"
)
IDENTIFIER = re.compile(r"(?:[^\W\d]|_)\w*")
INTEGER = re.compile(r"[0-9][0-9_]*")
RAW = re.compile(r'(?:br|cr|r)(#*)"')
QUOTED = re.compile(r'(?s)(?:b|c)?"(?:\\.|[^"\\])*"')
CHARACTER = re.compile(r"b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'")
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?\s*:(.*)$")
END_MARKS = {"cited-end": "cited", "exact-ok-end": "exact-ok"}


def blank(text: str) -> str:
    """Replace ignored text while preserving its physical lines and columns."""
    return "".join("\n" if char == "\n" else " " for char in text)


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth, pos = 1, start + 2
    while pos < len(text) and depth:
        pair = text[pos : pos + 2]
        if pair == "/*":
            depth += 1
            pos += 2
        elif pair == "*/":
            depth -= 1
            pos += 2
        else:
            pos += 1
    return pos


def quoted_end(text: str, start: int) -> int | None:
    """Find a string or character literal without mistaking a lifetime for one."""
    raw = RAW.match(text, start)
    if raw:
        delimiter = '"' + raw.group(1)
        end = text.find(delimiter, raw.end())
        return len(text) if end < 0 else end + len(delimiter)
    match = QUOTED.match(text, start) or CHARACTER.match(text, start)
    return match.end() if match else None


def scrub(text: str) -> tuple[str, dict[int, str]]:
    """Mask comments and literals, collecting only real line comments as marks."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    pos, line = 0, 1
    while pos < len(text):
        end = None
        if text.startswith("//", pos):
            end = text.find("\n", pos)
            if end < 0:
                end = len(text)
            comments[line] = text[pos + 2 : end].strip()
        elif text.startswith("/*", pos):
            end = block_end(text, pos)
        else:
            end = quoted_end(text, pos)
        if end is not None:
            piece = text[pos:end]
            pieces.append(blank(piece))
        else:
            # Consume identifiers at once so an embedded r cannot start a raw string.
            identifier = IDENTIFIER.match(text, pos)
            end = identifier.end() if identifier else pos + 1
            piece = text[pos:end]
            pieces.append(piece)
        line += piece.count("\n")
        pos = end
    return "".join(pieces), comments


def decimals(code: str, previous: str) -> tuple[list[str], str]:
    """Return decimal number tokens, excluding integers, bases and tuple indices."""
    result: list[str] = []
    pos = 0
    while pos < len(code):
        if code.startswith("..", pos):
            pos, previous = pos + 2, ".."
            continue
        number = (INTEGER if previous == "." else NUMBER).match(code, pos)
        identifier = IDENTIFIER.match(code, pos)
        if number:
            token = number.group()
            if previous != "." and is_decimal(token):
                result.append(token)
            pos, previous = number.end(), token
        elif identifier:
            pos, previous = identifier.end(), identifier.group()
        else:
            char = code[pos]
            if not char.isspace():
                previous = char
            pos += 1
    return result, previous


def is_decimal(token: str) -> bool:
    """Identify decimal float syntax without counting hexadecimal digits as exponents."""
    if token.lower().startswith(("0x", "0o", "0b")):
        return False
    return "." in token or "e" in token.lower() or token.endswith(("f32", "f64"))


def is_exact(token: str) -> bool:
    """Test the reduced decimal denominator using integers, never binary floats."""
    value = re.sub(r"f(?:32|64)$", "", token).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def comment_mark(comment: str, active: set[str]) -> tuple[bool, str | None]:
    """Update citation blocks and reject a mark without its required explanation."""
    if comment in END_MARKS:
        active.discard(END_MARKS[comment])
        return False, None
    match = MARK.fullmatch(comment)
    if not match:
        return False, None
    kind, action, reason = match.groups()
    if not reason.strip():
        return False, f"mark {kind}{action or ''} requires text after the colon"
    if action == "-begin":
        active.add(kind)
    return action != "-end", None


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked non-dyadic Rust decimal literals."""
    code, comments = scrub(text)
    errors: list[str] = []
    active: set[str] = set()
    previous = ""
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        marked, error = comment_mark(comments.get(line, ""), active)
        if error:
            errors.append(f"{path}:{line}: {error}")
        tokens, previous = decimals(content, previous)
        errors.extend(
            f"{path}:{line}: literal {token} is not exact; use a fraction or mark"
            for token in tokens
            if not (marked or active or is_exact(token))
        )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List the required passing forms and lexical boundary regressions."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        "pair.\n0.1; pair /* gap */ . 1.0",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        'b"0.1"; c"0.2"; br##"0.3"##; cr"0.4";',
        r"'x'; '\''; '\u{0030}'; b'0';",
        "1..=2; 0xff_u64; 0o7usize; 0b1_i32; 42_i128; 1.;",
        '"// cited:"; /* // cited-begin: */ 0.5',
        'r##"\n#[cfg(test)]\n0.1\n"##; 0.5',
        "// exact-ok-begin: generated table\n0.1\n// exact-ok-end",
    )


def failing_cases() -> tuple[str, ...]:
    """List every required rejection plus marks hidden in ignored text."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "1..0.1",
        "1..\n0.1",
        "1..=0.1",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited:",
        "// exact-ok:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.1",
        '"// cited: source"; 0.1',
        "/* // cited-begin: source */ 0.1",
        'r##"\n#[cfg(test)]\n"##;\n0.1',
        "// #[cfg(test)]\n0.1",
        "\n\n0.3333333333333333",
    )


def self_test() -> None:
    """Check all required forms in memory and verify exact diagnostic positions."""
    for text in passing_cases():
        errors = check_text(text, "case.rs")
        assert not errors, (text, errors)
    for text in failing_cases():
        assert check_text(text, "case.rs"), text
    for prefix in ("", "\n\n"):
        errors = check_text(prefix + "0.3333333333333333", "case.rs")
        line = prefix.count("\n") + 1
        assert errors == [
            f"case.rs:{line}: literal 0.3333333333333333 is not exact; use a fraction or mark"
        ], errors
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Read the declared scope relative to the repository and check each file."""
    errors: list[str] = []
    scope = root / "tools/exact_scope.txt"
    for name in scope.read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
            continue
        errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run only memory tests when requested, otherwise validate the scoped files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
