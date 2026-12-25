# Copyright (c) 2026 Kevin J. Rice
"""Check the runnable Python example and the documented public API."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pyrmathteos10 as rm

from .test_replay import expect

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Extract the first text block after the marker, as the C gate does."""
    marker = False
    block = False
    lines = []
    for line in document.splitlines():
        if line == f"<!-- expected output of {example} -->":
            marker = True
            continue
        if marker and line == "```text":
            block, marker = True, False
            continue
        if block and line == "```":
            break
        if block:
            lines.append(line)
    expect(ok=bool(lines), message=f"missing or empty expected output for {example}")
    return "\n".join(lines) + "\n"


def test_example_output() -> None:
    """Given the example, when run, then its output matches both documents."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    expect(ok=result.stdout == expected, message="Python output differs from document")
    c_document = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    expect(
        ok=expected == expected_output(c_document, "capi/examples/example.c"),
        message="Python and C documented outputs differ",
    )


def test_document_sections_and_api() -> None:
    """Given the document, when checked, then all sections and exports exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in (
        "Status",
        "Why ctypes",
        "Setup",
        "API",
        "Threads",
        "Equal bits",
        "Example",
    ):
        expect(ok=f"## {section}\n" in document, message=f"missing section: {section}")
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = "\n".join(line for line in api.splitlines() if line.startswith("|"))
    for name in vars(rm)["__all__"]:
        expect(ok=f"`{name}`" in table, message=f"missing public name: {name}")
