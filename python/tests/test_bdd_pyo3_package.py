# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_package.feature: the pyo3 package python/pyo3."""

from __future__ import annotations

import importlib
import os
import re
import shutil
import subprocess
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmteos10
import pytest

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"
EXCLUDE_LINE = 'exclude = ["python/pyo3"]'
DIR_ENV = "RICEMATH_TEOS10_PYO3_DIR"
REQUIRED_ENV = "RICEMATH_TEOS10_PYO3_REQUIRED"


def expect(*, ok: bool, message: str) -> None:
    """Fail the test with a message when a condition is false."""
    if not ok:
        pytest.fail(message)


def native() -> ModuleType:
    """Import pyrmteos10._native_pyo3 from the folder that the gate builds it into."""
    folder = os.environ.get(DIR_ENV)
    if not folder:
        if os.environ.get(REQUIRED_ENV):
            pytest.fail(f"{REQUIRED_ENV} is set but {DIR_ENV} is not")
        pytest.skip(f"{DIR_ENV} is not set: the pyo3 step of tools/gate.sh runs this test")
    if folder not in pyrmteos10.__path__:
        pyrmteos10.__path__.append(folder)
    return importlib.import_module("pyrmteos10._native_pyo3")


def _git(*args: str) -> str:
    git = shutil.which("git")
    if git is None or not (ROOT / ".git").exists():
        pytest.skip("not a git work tree")
    return subprocess.run(  # noqa: S603
        [git, "-C", str(ROOT), *args], check=True, capture_output=True, text=True
    ).stdout


def test_workspace_excludes_the_pyo3_package() -> None:
    """Scenario: workspace excludes the pyo3 package."""
    text = (ROOT / "Cargo.toml").read_text("utf-8")
    workspace = tomllib.loads(text)["workspace"]
    expect(ok="python/pyo3" in workspace.get("exclude", []), message="exclude lacks python/pyo3")
    added = _git("log", "--format=%H", "-S", EXCLUDE_LINE, "--", "Cargo.toml").split()
    expect(ok=bool(added), message="no commit adds the exclude line")
    base = _git("show", f"{added[-1]}^:Cargo.toml")
    head = [line for line in text.splitlines() if line != EXCLUDE_LINE]
    expect(
        ok=head == base.splitlines(), message="a root Cargo.toml line other than exclude differs"
    )


def test_pyo3_package_manifest() -> None:
    """Scenario: pyo3 package manifest."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text("utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))
    expect(ok=manifest["lib"]["crate-type"] == ["cdylib"], message="crate-type is not cdylib")
    pyo3 = manifest["dependencies"]["pyo3"]
    expect(
        ok=re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"]) is not None,
        message="pyo3 is not pinned to an exact version",
    )
    expect(
        ok=sorted(pyo3["features"]) == ["abi3-py311", "extension-module"],
        message="pyo3 features differ",
    )
    crate = manifest["dependencies"]["ricemath-teos10"]
    expect(
        ok=(PACKAGE / crate["path"]).resolve() == ROOT, message="the crate is no path dependency"
    )
    expect(
        ok=manifest["workspace"]["lints"] == root["workspace"]["lints"],
        message="lint tables differ from the root",
    )
    expect(ok=manifest["lints"] == root["lints"], message="the [lints] table differs")
    expect(ok=(PACKAGE / "Cargo.lock").is_file(), message="python/pyo3/Cargo.lock is missing")


def test_native_module_imports() -> None:
    """Scenario: native module imports."""
    module = native()
    expect(ok=module.__name__ == "pyrmteos10._native_pyo3", message=module.__name__)


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Scenario: no unsafe and no numpy crate."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        expect(
            ok=re.search(r"\bunsafe\b", path.read_text("utf-8")) is None,
            message=f"{path.name} has unsafe",
        )
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text("utf-8"))
    expect(ok="numpy" not in manifest["dependencies"], message="numpy crate is a dependency")
    lock = (PACKAGE / "Cargo.lock").read_text("utf-8")
    expect(ok='name = "numpy"' not in lock, message="numpy crate is in Cargo.lock")
