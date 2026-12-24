# Copyright (c) 2026 Kevin J. Rice
"""Check the documents that the PyPI page of the package links to."""

from __future__ import annotations

import re
import runpy
import tomllib
from pathlib import Path

import pytest

from .test_replay import expect

ROOT = Path(__file__).resolve().parents[2]
DOCS = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-teos10/blob/main/"
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
PYTHON_BLOCK = re.compile(r"^```python\n(.*?)^```$", re.MULTILINE | re.DOTALL)


def read(name: str) -> str:
    """Return the text of one document of docs/."""
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", DOCS)
def test_title_links_and_text(name: str) -> None:
    """Given a document, when read, then it has a title, good links and no work text."""
    text = read(name)
    expect(ok=text.startswith("# "), message=f"{name} has no title")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        if link.startswith(("https://", "#")):
            continue
        target = ROOT / "docs" / link.split("#", 1)[0]
        expect(ok=target.is_file(), message=f"{name}: broken link {link}")
    for word in FORBIDDEN:
        expect(ok=word not in text, message=f"{name} contains {word!r}")


@pytest.mark.parametrize("name", ["python-install.md", "python-notes.md"])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given a document, when each python block runs, then no error occurs."""
    blocks = PYTHON_BLOCK.findall(read(name))
    expect(ok=bool(blocks), message=f"{name} has no python block")
    for index, code in enumerate(blocks):
        if code.startswith("# not run\n"):
            continue
        script = tmp_path / f"block_{index}.py"
        script.write_text(code, encoding="utf-8")
        runpy.run_path(str(script), run_name="__main__")


def test_project_urls() -> None:
    """Given pyproject.toml, when read, then the urls point to files on the main branch."""
    text = (ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8")
    urls = tomllib.loads(text)["project"]["urls"]
    wanted = {
        "Install": "docs/python-install.md",
        "Wheels": "docs/python-wheels.md",
        "Python notes": "docs/python-notes.md",
        "Changelog": "CHANGELOG.md",
    }
    for key, path in wanted.items():
        expect(ok=urls.get(key) == BASE + path, message=f"url {key}: {urls.get(key)}")
        expect(ok=(ROOT / path).is_file(), message=f"no file {path}")


def test_readme_links_the_documents() -> None:
    """Given python/README.md, when read, then it links the three documents."""
    text = (ROOT / "python" / "README.md").read_text(encoding="utf-8")
    for name in DOCS:
        expect(
            ok=f"]({BASE}docs/{name})" in text, message=f"README does not link {name}"
        )
