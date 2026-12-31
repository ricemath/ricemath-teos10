# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_package.feature: the pyo3 package python/pyo3."""

from __future__ import annotations

import importlib
import os
import re
import tomllib
from pathlib import Path
from typing import TYPE_CHECKING, Any

import pyrmathteos10
import pytest

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyo3"


# Root Cargo.toml lines of the shared number crate (owner exception 2026-12-25, AGENTS.md).
SHARED_CORE_LINES = frozenset(
    {
        'num_core = { package = "ricemath-core", version = "0.1.3" }',
        (
            "# The shared number crate is a checked copy until version 0.1.3 is published "
            "(AGENTS.md section 1)."
        ),
        "[patch.crates-io]",
        'ricemath-core = { path = "vendor/generated/num-core" }',
    },
)


def expect(*, ok: bool, message: str) -> None:
    """Fail the test with a message when a condition is false."""
    if not ok:
        pytest.fail(message)


def _gate_env(name: str) -> str:
    """Return a variable that the pyo3 step of tools/gate.sh sets; skip the test outside it."""
    value = os.environ.get(f"RICEMATH_TEOS10_PYO3_{name}")
    if not value:
        if os.environ.get("RICEMATH_TEOS10_PYO3_REQUIRED"):
            pytest.fail(f"RICEMATH_TEOS10_PYO3_{name} is not set")
        pytest.skip("the pyo3 step of tools/gate.sh runs this test")
    return value


def native() -> ModuleType:
    """Import pyrmathteos10._native_pyo3 from the folder that the gate builds it into."""
    folder = _gate_env("DIR")
    if folder not in pyrmathteos10.__path__:
        pyrmathteos10.__path__.append(folder)
    return importlib.import_module("pyrmathteos10._native_pyo3")


def _toml(path: Path) -> dict[str, Any]:
    return tomllib.loads(path.read_text("utf-8"))


def test_workspace_excludes_the_pyo3_package() -> None:
    """Scenario: workspace excludes the pyo3 package."""
    text = (ROOT / "Cargo.toml").read_text("utf-8")
    exclude = tomllib.loads(text)["workspace"].get("exclude", [])
    expect(ok="python/pyo3" in exclude, message="exclude lacks python/pyo3")
    # ROOT_BASE: the root Cargo.toml before the commit that added the exclude line.
    # The package version line changes with each release, so it is not compared.
    base_text = Path(_gate_env("ROOT_BASE")).read_text("utf-8")
    # The owner removed this exact pre-release guard for the crate release.
    base_text = base_text.replace(
        "# Guard: refuses `cargo publish`. The owner removes it for the first publish "
        "of the name.\n"
        "publish = false\n",
        "",
    )
    # The repository line names the GitHub repository, so it is not compared either.
    base = [
        line
        for line in base_text.splitlines()
        if line and not line.startswith(('version = "', 'repository = "', 'libm = "'))
    ]
    head = [
        line
        for line in text.splitlines()
        if line
        and line != 'exclude = ["python/pyo3"]'
        and line not in SHARED_CORE_LINES
        # Package include lines that leave repository tests out of the crate package.
        and not line.startswith(
            (
                '    "!/tests/',
                "    # Repository tests:",
                'version = "',
                'repository = "',
                'libm = "',
            ),
        )
    ]
    # The libm version is pinned exactly (the base has the open range "0.2").
    expect(ok='libm = "=0.2.16"' in text.splitlines(), message="libm is not pinned to =0.2.16")
    expect(
        ok=head == base,
        message="a root Cargo.toml line other than exclude, version or repository differs",
    )


def test_pyo3_package_manifest() -> None:
    """Scenario: pyo3 package manifest."""
    manifest, root = _toml(PACKAGE / "Cargo.toml"), _toml(ROOT / "Cargo.toml")
    expect(
        ok=manifest["lib"]["crate-type"] == ["cdylib"],
        message="crate-type is not cdylib",
    )
    pyo3 = manifest["dependencies"]["pyo3"]
    expect(
        ok=re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"]) is not None,
        message="not pinned",
    )
    features = sorted(pyo3["features"])
    expect(
        ok=features == ["extension-module"],
        message="pyo3 features differ",
    )
    path = manifest["dependencies"]["ricemath-teos10"]["path"]
    expect(ok=(PACKAGE / path).resolve() == ROOT, message="the crate is no path dependency")
    lints = manifest["workspace"]["lints"]
    expect(
        ok=lints == root["workspace"]["lints"],
        message="lint tables differ from the root",
    )
    expect(ok=manifest["lints"] == root["lints"], message="the [lints] table differs")
    expect(
        ok=(PACKAGE / "Cargo.lock").is_file(),
        message="python/pyo3/Cargo.lock is missing",
    )


def test_native_module_imports() -> None:
    """Scenario: native module imports."""
    name = native().__name__
    expect(ok=name == "pyrmathteos10._native_pyo3", message=name)


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Scenario: no unsafe and no numpy crate."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        unsafe = re.search(r"\bunsafe\b", path.read_text("utf-8"))
        expect(ok=unsafe is None, message=f"{path.name} has unsafe")
    dependencies = _toml(PACKAGE / "Cargo.toml")["dependencies"]
    expect(ok="numpy" not in dependencies, message="numpy crate is a dependency")
    lock = (PACKAGE / "Cargo.lock").read_text("utf-8")
    expect(ok='name = "numpy"' not in lock, message="numpy crate is in Cargo.lock")
