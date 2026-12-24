# Copyright (c) 2026 Kevin J. Rice
"""Tests of the package: stub, version, struct size and the missing-library error."""

from __future__ import annotations

import ast
import ctypes
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pyrmathteos10 as rm
import pytest
from pyrmathteos10._native import ERROR_DETAIL

DETAIL_SIZE = 208
ROOT = Path(__file__).resolve().parents[2]


def expect(*, ok: bool, message: str) -> None:
    """Fail the test with a message when a condition is false."""
    if not ok:
        pytest.fail(message)


def _stub() -> dict[str, list[str] | None]:
    tree = ast.parse(
        (ROOT / "python" / "pyrmathteos10" / "__init__.pyi").read_text("utf-8")
    )
    found: dict[str, list[str] | None] = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            found[node.name] = [a.arg for a in node.args.args]
        elif isinstance(node, ast.ClassDef):
            found[node.name] = None
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            found[node.target.id] = None
    return found


def test_stub_matches_all() -> None:
    """Every name of __all__ has a stub with the same parameter names."""
    stub = _stub()
    for name in rm.__all__:
        expect(ok=name in stub, message=f"{name} is not in the stub")
        obj = getattr(rm, name)
        if inspect.isfunction(obj):
            names = list(inspect.signature(obj).parameters)
            expect(ok=stub[name] == names, message=f"{name}: {stub[name]} != {names}")


def test_version() -> None:
    """__version__ is the version of Cargo.toml."""
    text = (ROOT / "Cargo.toml").read_text("utf-8")
    match = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    expect(ok=match is not None and match.group(1) == rm.__version__, message="version")


def test_detail_size() -> None:
    """The mirror of the detail struct is 208 bytes."""
    expect(ok=ctypes.sizeof(ERROR_DETAIL) == DETAIL_SIZE, message="size")


def test_missing_library() -> None:
    """A missing library file makes the import fail with LibraryNotFoundError."""
    env = {
        **os.environ,
        "RICEMATH_TEOS10_LIB": str(ROOT / "target" / "no-such-library.so"),
    }
    env["PYTHONPATH"] = str(ROOT / "python")
    done = subprocess.run(
        [sys.executable, "-c", "import pyrmathteos10"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    expect(ok=done.returncode != 0, message="import succeeded")
    expect(ok="LibraryNotFoundError" in done.stderr, message=done.stderr)
