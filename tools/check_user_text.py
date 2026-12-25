"""Check the text that a user can read: no task names, no `plan row`, no private file names.

Run from the repository root: `python3 -I tools/check_user_text.py` or `--self-test`.
Standard library only. It fails with file and line on:
- `plan row` and `plan rows`;
- a task name: `TEOS10-` followed by at least three more words in capitals joined by `-`;
- `Row ` or `task ` before a word that starts with `TEOS10-`.

It reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml (source, via, read, locator, note), and
the doc comments (`///` and `//!`) of src/. It skips code blocks in Markdown. It does not read
cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/ or docs/sources/, where COBOL
names such as RM-...-OK are real names.
"""
import pathlib
import re
import sys
import tempfile
from collections.abc import Iterator

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to. Each entry: file name and the reason.
# The check skips these files; an empty list means every scanned file is checked.
WORK_NOTES = {}

TASK_NAME = re.compile(r"TEOS10-[A-Z0-9]+(?:-[A-Z0-9]+){2}")
ROW_OR_TASK = re.compile(r"(?i)\b(?:row|task)\s+`?TEOS10-")
PLAN_ROW = re.compile(r"(?i)\bplan\s+rows?\b")
CITATION = re.compile(r"^\s*-?\s*(source|via|read|locator|note):\s*(.*)$")
FENCE = re.compile(r"^\s*(```|~~~)")
DOC_COMMENT = re.compile(r"^\s*(///|//!)\s?(.*)$")


def problems(
    text: str, name: str, *, citation_only: bool = False, doc_only: bool = False
) -> list[str]:
    """Return a list of 'file:line: message' for one text; code blocks are skipped."""
    found = []
    in_code = False
    for number, line in enumerate(text.splitlines(), 1):
        if not citation_only and not doc_only and FENCE.match(line):
            in_code = not in_code
            continue
        if in_code and not citation_only and not doc_only:
            continue
        body = line
        if citation_only:
            match = CITATION.match(line)
            if not match:
                continue
            body = match.group(2)
        elif doc_only:
            match = DOC_COMMENT.match(line)
            if not match:
                continue
            body = match.group(2)
        for pattern, message in ((PLAN_ROW, "`plan row` is a word of the work, not of a user"),
                                 (TASK_NAME, "task name in user text"),
                                 (ROW_OR_TASK, "`Row ` or `task ` before a task name")):
            if pattern.search(body):
                found.append(f"{name}:{number}: {message}: {body.strip()[:100]}")
    return found


def _top_and_folder_pages() -> Iterator[tuple[pathlib.Path, str]]:
    """Yield (path, 'text') for the root pages and the page folders."""
    for name in ("README.md", "CHANGELOG.md"):
        if (ROOT / name).is_file():
            yield ROOT / name, "text"
    for path in sorted(ROOT.glob("*/README.md")):
        if path.parent.name != "cobol":
            yield path, "text"
    for path in sorted(ROOT.glob("docs/*.md")):
        if path.name not in WORK_NOTES:
            yield path, "text"
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        base = ROOT / folder
        if base.is_dir():
            yield from ((path, "text") for path in sorted(base.rglob("*.md")))


def _spec_and_source() -> Iterator[tuple[pathlib.Path, str]]:
    """Yield (path, mode) for the citation files of spec/ and the doc comments of src/."""
    yield from ((path, "citation") for path in sorted((ROOT / "spec").glob("*.yaml")))
    yield from ((path, "doc") for path in sorted((ROOT / "src").rglob("*.rs")))


def user_files() -> Iterator[tuple[pathlib.Path, str]]:
    """Yield (path, mode) for each scanned file; mode is 'text', 'citation' or 'doc'."""
    yield from _top_and_folder_pages()
    yield from _spec_and_source()


def check_repo() -> list[str]:
    """Return the problems found in every scanned user file."""
    found: list[str] = []
    for path, mode in user_files():
        text = path.read_text(encoding="utf-8")
        name = path.relative_to(ROOT).as_posix()
        found += problems(text, name, citation_only=(mode == "citation"), doc_only=(mode == "doc"))
    return found


def self_test() -> int:
    """Run the built-in cases; return 0 when all pass, 1 otherwise."""
    failures: list[str] = []

    def expect(label: str, text: str, mode_flags: dict[str, bool], count: int) -> None:
        got = problems(text, "t", **mode_flags)
        if len(got) != count:
            failures.append(f"{label}: expected {count} problems, got {len(got)}: {got}")

    expect("plan row fails", "Each plan row is checked.\n", {}, 1)
    expect("plan rows fails", "The plan rows are listed.\n", {}, 1)
    expect("task name fails", "Ada note: TEOS10-LANG-REST-GO-ADA is open.\n", {}, 1)
    expect("two-word name passes", "See TEOS10-CT-PROPERTIES here.\n", {}, 0)
    expect("Row before name fails", "Row TEOS10-X is done.\n", {}, 1)
    expect("task before name fails", "task `TEOS10-ICE` is done.\n", {}, 1)
    expect("COBOL name passes", "Use RM-U-NO-CORR and RM-NOTE-NEAR-LIMIT-OK.\n", {}, 0)
    expect("code block skipped", "```\nplan row TEOS10-A-B-C\n```\n", {}, 0)
    expect("citation field checked", "    source: see TEOS10-LANG-REST-GO-ADA\n",
           {"citation_only": True}, 1)
    expect("citation key row not read", "row: TEOS10-LANG-REST-GO-ADA\n",
           {"citation_only": True}, 0)
    expect("doc comment checked", "//! Task TEOS10-A-B-C here.\n", {"doc_only": True}, 2)
    expect("plain comment not read", "// plan row here\n", {"doc_only": True}, 0)

    with tempfile.TemporaryDirectory() as tmp:
        sample = pathlib.Path(tmp) / "sample.md"
        sample.write_text("line one\nplan row here\n", encoding="utf-8")
        got = problems(sample.read_text(encoding="utf-8"), "sample.md")
        if not got or "sample.md:2:" not in got[0]:
            failures.append(f"file and line not reported: {got}")

    for failure in failures:
        print(f"check_user_text self-test: {failure}", file=sys.stderr)
    if failures:
        return 1
    print("check_user_text self-test: ok")
    return 0


def main() -> int:
    """Run the self-test when asked, otherwise check the repository."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    found = check_repo()
    for line in found:
        print(line, file=sys.stderr)
    if found:
        print(f"check_user_text: {len(found)} problem(s) in user text", file=sys.stderr)
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
