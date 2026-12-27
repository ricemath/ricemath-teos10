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
FORBIDDEN = ("factory-progress", "dev-0", "path/to/")
PAIRS = re.compile(
    r"^```python\n((?:(?!```).)*?)^```\n\n```text\n((?:(?!```).)*?)^```$",
    re.MULTILINE | re.DOTALL,
)


def example_pairs(text: str) -> list[tuple[str, str]]:
    """Return each python block with the text block that follows it."""
    return [(m.group(1), m.group(2)) for m in PAIRS.finditer(text)]


def test_readme_example_output(tmp_path: Path) -> None:
    """Given the page examples, when each one runs, then it prints the text block after it."""
    pairs = example_pairs(README.read_text(encoding="utf-8"))
    expect(ok=len(pairs) >= 40, message=f"README has only {len(pairs)} examples")
    for number, (code, expected) in enumerate(pairs):
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            runpy.run_path(str(script), run_name="__main__")
        actual = output.getvalue()
        expect(ok=actual == expected, message=f"example {number} differs: {actual!r}")


def test_readme_sections() -> None:
    """Given the README, when read, then it has the title and the required sections in order."""
    text = README.read_text(encoding="utf-8")
    expect(
        ok=text.splitlines()[0] == "# pyrmathteos10",
        message="first line is not the title",
    )
    sections = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Bulk calls",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Uncertain numbers",
        "## Help",
        "## Technical notes",
    ]
    found = [line for line in text.splitlines() if line.startswith("## ")]
    expect(ok=found == sections, message=f"sections differ: {found}")
    expect(ok="pip install pyrmathteos10" in text, message="no pip command")
    expect(ok="<!-- user-page -->" in text, message="no page marker")
    expect(ok="MIT licence" in text, message="no licence in the footer")


def test_readme_function_sections() -> None:
    """Given the stubs, when compared with the README, then each function has a full section."""
    text = README.read_text(encoding="utf-8")
    stub = (PYTHON / "pyrmathteos10" / "__init__.pyi").read_text(encoding="utf-8")
    names = re.findall(r"^def (\w+)\(", stub, re.MULTILINE)
    for name in names:
        if name.endswith("_f32"):
            expect(ok=f"`{name}`" in text, message=f"{name} is not named")
            continue
        parts = text.split(f"### `{name}`\n", 1)
        expect(ok=len(parts) == 2, message=f"no section for {name}")
        body = parts[1].split("\n### ", 1)[0].split("\n## ", 1)[0]
        for label in (
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ):
            expect(ok=f"**{label}:**" in body, message=f"{name} has no {label}")


def test_readme_links_and_text() -> None:
    """Given the README, when read, then each link is absolute and no work text occurs."""
    text = README.read_text(encoding="utf-8")
    links = re.findall(r"\]\(([^)]*)\)", text)
    expect(ok=bool(links), message="README has no link")
    for link in links:
        expect(
            ok=link.startswith(("https://", "#")),
            message=f"link is not absolute: {link}",
        )
    for word in FORBIDDEN:
        expect(ok=word not in text, message=f"README contains {word!r}")


def test_pyproject_readme() -> None:
    """Given pyproject.toml, when read, then the readme is the file and the urls are present."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    expect(
        ok='readme = "README.md"' in text.splitlines(),
        message="readme is not README.md",
    )
    urls = text.split("[project.urls]\n", 1)[1].split("\n[", 1)[0]
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        found = re.search(rf'^{key} = "https://', urls, re.MULTILINE)
        expect(ok=found is not None, message=f"no url {key}")
