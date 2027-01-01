"""Require public function rustdoc sections; run with python3 -I tools/lint/check_fn_docs.py.

Scan src/**/*.rs without dependencies. Report each function's source location and missing
Usage, Examples, See also, and (for Result returns) Errors headings, then exit 1 on failure.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NON_CODE = re.compile(
    r'//[^\n]*|/\*.*?\*/|r(?P<hashes>\#*)".*?"(?P=hashes)|"(?:\\.|[^"\\])*"',
    re.DOTALL,
)
FUNCTION = re.compile(r"^[ \t]*pub\s+(?:(?:const|async|unsafe)\s+)*fn\s+(\w+)[^{;]*", re.MULTILINE)


def mask(match: re.Match[str]) -> str:
    """Hide comments and strings while preserving offsets and line numbers."""
    return re.sub(r"[^\n]", " ", match.group())


def headings_before(lines: list[str], index: int) -> set[str]:
    """Read the attached /// block, ignoring headings inside fenced examples."""
    docs = []
    while index >= 0:
        line = lines[index].strip()
        if line.startswith("///") and not line.startswith("////"):
            docs.append(line[3:].strip())
        elif line and not line.startswith("#["):
            break
        index -= 1
    headings = set()
    fence = ""
    for line in reversed(docs):
        if line.startswith(("```", "~~~")):
            marker = line[:3]
            if not fence:
                fence = marker
            elif marker == fence:
                fence = ""
        elif not fence:
            headings.add(line)
    return headings


def check_source(source: str, path: Path) -> list[str]:
    """Return diagnostics for missing sections on public functions in one source."""
    code = NON_CODE.sub(mask, source)
    lines = source.splitlines()
    errors = []
    for function in FUNCTION.finditer(code):
        line = code.count("\n", 0, function.start()) + 1
        headings = headings_before(lines, line - 2)
        required = ["# Usage", "# Examples", "# See also"]
        signature = function.group().split("->", 1)
        if len(signature) == 2 and re.match(
            r"\s*(?:\w+\s*::\s*)*Result\s*<", signature[1],
        ):
            required.append("# Errors")
        missing = [heading for heading in required if heading not in headings]
        if missing:
            errors.append(f"{path}:{line}: {function[1]}: missing {', '.join(missing)}")
    return errors


def main() -> None:
    """Check every Rust source and exit 1 when required sections are absent."""
    errors = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation of the plain function.
        if "generated" in path.relative_to(ROOT / "src").parts:
            continue
        errors.extend(check_source(path.read_text(encoding="utf-8"), path.relative_to(ROOT)))
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        sys.exit(1)
    print("check_fn_docs: public function sections complete")


if __name__ == "__main__":
    main()
