# Copyright (c) 2026 Kevin J. Rice
"""Check python/README.md, the PyPI page of the package: example output, links and text."""

from __future__ import annotations

import contextlib
import io
import re
import runpy
from pathlib import Path

from .test_replay import expect

PYTHON = Path(__file__).resolve().parents[1]
README = PYTHON / "README.md"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
BLOCKS = re.compile(r"^```python\n(.*?)^```\n.*?^```text\n(.*?)^```$", re.MULTILINE | re.DOTALL)


def example_blocks(text: str) -> tuple[str, str]:
    """Return the first python block and the first text block after it."""
    match = BLOCKS.search(text)
    expect(ok=match is not None, message="README has no python block with a text block after it")
    assert match is not None
    return match.group(1), match.group(2)


def test_readme_example_output(tmp_path: Path) -> None:
    """Given the README example, when it runs, then it prints the text block after it."""
    code, expected = example_blocks(README.read_text(encoding="utf-8"))
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        runpy.run_path(str(script), run_name="__main__")
    actual = output.getvalue()
    expect(ok=actual == expected, message=f"README output differs: {actual!r}")


def test_readme_sections() -> None:
    """Given the README, when read, then it has the title and the required sections in order."""
    text = README.read_text(encoding="utf-8")
    expect(ok=text.splitlines()[0] == "# pyrmathteos10", message="first line is not the title")
    sections = [
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Errors and number types",
        "## Accuracy",
        "## Rust core",
        "## Licence",
    ]
    found = [line for line in text.splitlines() if line.startswith("## ")]
    expect(ok=found == sections, message=f"sections differ: {found}")
    expect(ok="pip install pyrmathteos10" in text, message="no pip command")
    expect(ok="MIT OR Apache-2.0" in text, message="no licence expression")
    expect(ok="https://crates.io/crates/ricemath-teos10" in text, message="no link to the crate")


def test_readme_links_and_text() -> None:
    """Given the README, when read, then each link is absolute and no work text occurs."""
    text = README.read_text(encoding="utf-8")
    links = re.findall(r"\]\(([^)]*)\)", text)
    expect(ok=bool(links), message="README has no link")
    for link in links:
        expect(ok=link.startswith("https://"), message=f"link is not absolute: {link}")
    for word in FORBIDDEN:
        expect(ok=word not in text, message=f"README contains {word!r}")


def test_pyproject_readme() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the urls are present."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    expect(ok='readme = "README.md"' in text.splitlines(), message="readme is not README.md")
    urls = text.split("[project.urls]\n", 1)[1].split("\n[", 1)[0]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        found = re.search(rf'^{key} = "https://', urls, re.MULTILINE)
        expect(ok=found is not None, message=f"no url {key}")
