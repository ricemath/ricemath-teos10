# Rule: in the files of tools/exact_scope.txt an exact number is a fraction of two integers
# (`1.0 / 3.0`), never rounded decimal text. A decimal literal passes when its value is an
# integer or has a power of two as denominator, or when a mark covers it:
#   `// cited: <source>` (same line) or `// cited-begin: <source>` ... `// cited-end`
#       a measured, fitted or chosen number, written as its source prints it;
#   `// exact-ok: <reason>` (same line): a tolerance or limit of an algorithm only;
#   `// exact-ok-begin: <reason>` ... `// exact-ok-end`: a table of constants of rule e.
# Run with `python3 -I tools/check_exact_numbers.py` (`--self-test` checks text in memory).
"""Check that decimal literals in the Rust files of the exact scope are exact."""

import string
import sys
from fractions import Fraction
from pathlib import Path

SCOPE_FILE = "tools/exact_scope.txt"
IDENT_START = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ_"
DIGITS = string.digits
IDENT_CHARS = IDENT_START + DIGITS
MARKS = ("cited", "exact-ok")


def cut_tests(text: str) -> str:
    """Return the text up to the first line that is `#[cfg(test)]`."""
    lines = text.split("\n")
    for number, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            return "\n".join(lines[:number])
    return text


def is_exact(mantissa: str, exponent: str) -> bool:
    """Tell whether the decimal value is an integer or has a power of two as denominator."""
    value = Fraction(mantissa + "e" + (exponent or "0"))
    denominator = value.denominator
    return denominator & (denominator - 1) == 0


class Scanner:
    """Lex Rust code and collect decimal literals and line comments."""

    def __init__(self, text: str) -> None:
        """Start a scan of the text."""
        self.text = text
        self.pos = 0
        self.line = 1
        self.prev = ""
        self.prev2 = ""
        self.literals: list[tuple[int, str, bool]] = []
        self.comments: dict[int, str] = {}

    def peek(self, offset: int = 0) -> str:
        """Return the character at the offset from the position, or an empty string."""
        index = self.pos + offset
        return self.text[index] if index < len(self.text) else ""

    def advance(self, count: int = 1) -> None:
        """Move forward and count the lines."""
        for _ in range(count):
            if self.peek() == "\n":
                self.line += 1
            self.pos += 1

    def punct(self, char: str) -> None:
        """Remember a punctuation character."""
        self.prev2 = self.prev
        self.prev = char
        self.advance()

    def token(self) -> None:
        """Remember that a non-punctuation token ended."""
        self.prev2 = self.prev
        self.prev = "x"

    def run(self) -> None:
        """Scan the whole text."""
        while self.pos < len(self.text):
            self.step()

    def step(self) -> None:
        """Scan one item at the position."""
        char = self.peek()
        pair = char + self.peek(1)
        if pair == "//":
            self.line_comment()
        elif pair == "/*":
            self.block_comment()
        elif char == '"':
            self.string()
        elif char == "'":
            self.quote()
        elif char in DIGITS:
            self.number()
        elif char in IDENT_START:
            self.ident()
        elif char.isspace():
            self.advance()
        else:
            self.punct(char)

    def line_comment(self) -> None:
        """Read a `//` comment and keep its text for the line."""
        end = self.text.find("\n", self.pos)
        end = len(self.text) if end < 0 else end
        self.comments[self.line] = self.text[self.pos + 2 : end].strip()
        self.pos = end

    def block_comment(self) -> None:
        """Skip a block comment; block comments nest."""
        depth = 0
        while self.pos < len(self.text):
            pair = self.peek() + self.peek(1)
            if pair == "/*":
                depth += 1
                self.advance(2)
            elif pair == "*/":
                depth -= 1
                self.advance(2)
                if depth == 0:
                    return
            else:
                self.advance()

    def string(self) -> None:
        """Skip a string with escapes."""
        self.advance()
        while self.pos < len(self.text):
            char = self.peek()
            if char == "\\":
                self.advance(2)
            elif char == '"':
                self.advance()
                break
            else:
                self.advance()
        self.token()

    def raw_string(self, hashes: int) -> None:
        """Skip a raw string that the position starts at its opening quote."""
        closing = '"' + "#" * hashes
        end = self.text.find(closing, self.pos + 1)
        end = len(self.text) if end < 0 else end + len(closing)
        self.advance(end - self.pos)
        self.token()

    def quote(self) -> None:
        """Skip a character literal, or pass a lifetime mark."""
        if self.peek(1) == "\\":
            end = self.text.find("'", self.pos + 3)
            end = len(self.text) - 1 if end < 0 else end
            self.advance(end + 1 - self.pos)
            self.token()
        elif self.peek(2) == "'":
            self.advance(3)
            self.token()
        else:
            self.punct("'")

    def ident(self) -> None:
        """Read an identifier; start a raw string when a prefix says so."""
        start = self.pos
        while self.peek() and self.peek() in IDENT_CHARS:
            self.advance()
        word = self.text[start : self.pos]
        hashes = 0
        while word in ("r", "br", "cr") and self.peek(hashes) == "#":
            hashes += 1
        if word in ("r", "br", "cr") and self.peek(hashes) == '"':
            self.advance(hashes)
            self.raw_string(hashes)
        else:
            self.token()

    def digits(self) -> str:
        """Read digits and underscores."""
        start = self.pos
        while self.peek() and self.peek() in DIGITS + "_":
            self.advance()
        return self.text[start : self.pos]

    def exponent(self) -> str:
        """Read an exponent when one follows, else an empty string."""
        if self.peek() not in ("e", "E"):
            return ""
        offset = 1
        if self.peek(offset) in ("+", "-"):
            offset += 1
        while self.peek(offset) == "_":
            offset += 1
        if self.peek(offset) not in tuple(DIGITS):
            return ""
        start = self.pos
        self.advance(offset)
        self.digits()
        return self.text[start : self.pos].replace("_", "")[1:]

    def number(self) -> None:
        """Read a number token and record it when it is a decimal literal."""
        start = self.pos
        line = self.line
        tuple_index = self.prev == "." and self.prev2 != "."
        if self.peek() == "0" and self.peek(1) in ("x", "o", "b"):
            self.advance(2)
            while self.peek() and self.peek() in IDENT_CHARS:
                self.advance()
            self.token()
            return
        mantissa = self.digits()
        is_float = False
        if not tuple_index and self.peek() == "." and self.dot_is_fraction():
            self.advance()
            mantissa += "." + self.digits()
            is_float = True
        exponent = "" if tuple_index else self.exponent()
        suffix_start = self.pos
        while self.peek() and self.peek() in IDENT_CHARS:
            self.advance()
        suffix = self.text[suffix_start : self.pos].lstrip("_")
        self.token()
        if exponent or is_float or suffix in ("f32", "f64"):
            literal = self.text[start : self.pos]
            exact = is_exact(mantissa.replace("_", "").rstrip(".") or "0", exponent)
            self.literals.append((line, literal, exact))

    def dot_is_fraction(self) -> bool:
        """Tell whether the dot after an integer part starts a fraction."""
        after = self.peek(1)
        return after != "." and after not in IDENT_START


def marks_of(
    comments: dict[int, str],
    last: int,
) -> tuple[dict[int, str], set[int], list[tuple[int, str]]]:
    """Return the marks of each line, the lines under a begin mark, and the mark errors."""
    errors: list[tuple[int, str]] = []
    covered: set[int] = set()
    on_line: dict[int, str] = {}
    open_kind = {"cited": False, "exact-ok": False}
    for line in range(1, last + 1):
        if any(open_kind.values()):
            covered.add(line)
        text = comments.get(line)
        if text is not None:
            note_mark(line, text, on_line, open_kind, errors)
    return on_line, covered, errors


def note_mark(
    line: int,
    text: str,
    on_line: dict[int, str],
    open_kind: dict[str, bool],
    errors: list[tuple[int, str]],
) -> None:
    """Record the mark that a comment starts, if it starts one."""
    for kind in MARKS:
        if text == kind + "-end":
            open_kind[kind] = False
            return
        for form in (kind + ":", kind + "-begin:"):
            if text.startswith(form):
                if not text[len(form) :].strip():
                    errors.append((line, f"mark {form} has no text"))
                elif form.endswith("-begin:"):
                    open_kind[kind] = True
                else:
                    on_line[line] = kind
                return


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages of a Rust text."""
    scanner = Scanner(cut_tests(text))
    scanner.run()
    on_line, covered, errors = marks_of(scanner.comments, scanner.line)
    messages = [f"{name}:{line}: {why}" for line, why in errors]
    open_lines = covered
    for line, literal, exact in scanner.literals:
        if not (exact or line in on_line or line in open_lines):
            messages.append(
                f"{name}:{line}: literal {literal} is not exact; use a fraction or mark",
            )
    return sorted(messages, key=lambda item: int(item.split(":")[1]))


PASSING = [
    "1.0 / 3.0",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 + 0xFF + 0b1 + 0o7 + 1_000",
    "pair.0 + pair.1.0",
    "1..2",
    "1.max(2)",
    "3u8",
    'let s = "0.1";',
    "let x = 1; // 0.1",
    "let x = 1; /* a /* 0.1 */ 0.2 */ let y = 2;",
    'let s = r#"0.3"#;',
    "3f64 + 2_f32 + 1_000.5",
    "let a = 1.0;\n#[cfg(test)]\nlet b = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
    "let c = '\"'; let d = 2.5;",
]

FAILING = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n1",
    "// cited-end\n0.1",
    "0.1; // note: cited: x",
    "// cited-begin: a\n// cited-end\n0.1",
]


def self_test() -> int:
    """Run the cases in memory and return the exit code."""
    bad = [case for case in PASSING if check_text("mem", case)]
    bad += [case for case in FAILING if not check_text("mem", case)]
    message = check_text("mem", "0.3333333333333333")
    expected = ["mem:1: literal 0.3333333333333333 is not exact; use a fraction or mark"]
    if message != expected:
        bad.append(f"message form: {message}")
    for case in bad:
        print(f"check_exact_numbers self-test: wrong result for {case!r}")
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def read_scope(path: str) -> list[str] | None:
    """Return the paths of the scope file, or None when a path is not a file."""
    names = [line.strip() for line in Path(path).read_text().split("\n") if line.strip()]
    missing = [name for name in names if not Path(name).is_file()]
    for name in missing:
        print(f"{path}: {name} is not a file")
    return None if missing else names


def check_files(names: list[str]) -> int:
    """Check the files; print the errors; return the exit code."""
    messages: list[str] = []
    for name in names:
        messages += check_text(name, Path(name).read_text())
    for message in messages:
        print(message)
    if messages:
        return 1
    print("check_exact_numbers: ok")
    return 0


def report(names: list[str]) -> int:
    """Print the number of refused literals of each file."""
    for name in names:
        print(f"{name} {len(check_text(name, Path(name).read_text()))}")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, a report of given files, or the check of the scope."""
    if argv == ["--self-test"]:
        return self_test()
    if argv[:1] == ["--report"]:
        return report(argv[1:])
    names = read_scope(SCOPE_FILE)
    return 1 if names is None else check_files(names)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
