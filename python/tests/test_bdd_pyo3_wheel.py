# Copyright (c) 2026 Kevin J. Rice
"""Scenarios of features/pyo3_wheel.feature: the maturin wheel, ctypes fallback, workflow, docs."""

from __future__ import annotations

import os
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

import pyrmathteos10
import pytest
from pyrmathteos10 import _geo_frazil_names
from pyrmathteos10._table import TABLE

ROOT = Path(__file__).resolve().parents[2]
PYO3_MODULE = "pyrmathteos10._native_pyo3"
CTYPES_FILES = ("_native.py", "_functions.py", "_errors.py", "_profile.py", "_table.py")
PLATFORMS = (
    "linux-x86_64",
    "linux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
)


def expect(*, ok: bool, message: str) -> None:
    """Fail the test with a message when a condition is false."""
    if not ok:
        pytest.fail(message)


def public_names() -> list[str]:
    """Return the public names that both layers give, in the order of `__all__`."""
    names = [
        "InvalidInputError",
        "LibraryNotFoundError",
        "NearLimitWarning",
        "NoConvergenceError",
        "NoValueError",
        "Profile",
        "Teos10Error",
        "UncertainResult",
        "__version__",
    ]
    names += [f"{name}{suffix}" for name, _, _ in TABLE for suffix in ("", "_f32")]
    return [
        *names,
        "n_squared_profile",
        "n_squared_profile_f32",
        *_geo_frazil_names.NAMES,
    ]


def _wheel_env(name: str) -> str:
    """Return a variable that the wheel step of tools/gate.sh sets; skip the test outside it."""
    value = os.environ.get(f"RICEMATH_TEOS10_WHEEL_{name}")
    if not value:
        pytest.skip("the wheel step of tools/gate.sh runs this test")
    return value


def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when pyrmathteos10 is imported, then the pyo3 module is in use."""
    _wheel_env("INSTALLED")
    path = Path(pyrmathteos10.__file__).resolve()
    expect(ok="wheel-venv" in path.parts, message=f"not the installed wheel: {path}")
    expect(
        ok=PYO3_MODULE in sys.modules,
        message="pyrmathteos10._native_pyo3 is not imported",
    )
    for name in ("Teos10Error", "Profile", "rho", "rho_f32", "n_squared_profile"):
        owner = getattr(pyrmathteos10, name).__module__
        expect(ok=owner == PYO3_MODULE, message=f"{name} comes from {owner}")
    expect(
        ok=vars(pyrmathteos10)["__all__"] == public_names(),
        message="public names differ",
    )


def test_fallback_to_ctypes() -> None:
    """Given no importable pyo3 module, when pyrmathteos10 is imported, then ctypes is in use."""
    if not os.environ.get("RICEMATH_TEOS10_LIB"):
        pytest.skip("the ctypes layer needs RICEMATH_TEOS10_LIB")
    code = (
        "import sys\n"
        f"sys.modules[{PYO3_MODULE!r}] = None\n"
        "import pyrmathteos10\n"
        "assert pyrmathteos10.Teos10Error.__module__ == 'pyrmathteos10._errors'\n"
        "assert pyrmathteos10.rho.__module__ == 'pyrmathteos10._functions'\n"
        "print('\\n'.join(pyrmathteos10.__all__))\n"
    )
    env = os.environ | {"PYTHONPATH": str(ROOT / "python")}
    result = subprocess.run(
        [sys.executable, "-"],
        input=code,
        capture_output=True,
        text=True,
        env=env,
        check=False,
    )
    expect(ok=result.returncode == 0, message=result.stderr)
    expect(
        ok=result.stdout.split() == public_names(), message="ctypes public names differ"
    )


def test_maturin_pyproject() -> None:
    """Given python/pyproject.toml, when parsed, then maturin builds the abi3 pyo3 module."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text("utf-8"))
    expect(
        ok=project["build-system"]["build-backend"] == "maturin", message="not maturin"
    )
    maturin = project["tool"]["maturin"]
    expect(ok=maturin["bindings"] == "pyo3", message="bindings is not pyo3")
    expect(ok=maturin["module-name"] == PYO3_MODULE, message="module-name differs")
    expect(
        ok="pyo3/abi3-py311" in maturin["features"], message="abi3 feature is missing"
    )
    manifest = tomllib.loads(
        (ROOT / "python" / "pyo3" / "Cargo.toml").read_text("utf-8")
    )
    features = manifest["dependencies"]["pyo3"]["features"]
    expect(ok="abi3-py311" in features, message="pyo3 is not abi3")


def test_maturin_wheel_contents() -> None:
    """Given the built wheel, when listed, then it holds the pyo3 module and the ctypes layer."""
    wheel = Path(_wheel_env("FILE"))
    expect(ok="-abi3-" in wheel.name, message=f"not an abi3 wheel: {wheel.name}")
    members = zipfile.ZipFile(wheel).namelist()
    native = [
        m for m in members if re.fullmatch(r"pyrmathteos10/_native_pyo3\..*(so|pyd)", m)
    ]
    expect(ok=len(native) == 1, message=f"pyo3 module: {native}")
    for name in (*CTYPES_FILES, "__init__.py", "py.typed", "__init__.pyi"):
        expect(
            ok=f"pyrmathteos10/{name}" in members,
            message=f"wheel lacks pyrmathteos10/{name}",
        )


def test_workflow_builds_and_publishes_only_on_py_tag() -> None:
    """Given wheels.yml, when read, then it builds every platform and publishes only on py-v."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text("utf-8")
    expect(ok="maturin build --release --locked" in text, message="no maturin build")
    expect(ok="cibuildwheel" not in text, message="cibuildwheel is still used")
    for platform in PLATFORMS:
        expect(
            ok=f"name: {platform}" in text, message=f"platform {platform} is missing"
        )
    expect(ok="secrets." not in text, message="wheels.yml reads a secret")
    publish_jobs = text.split("\n  publish:", 1)
    expect(ok=len(publish_jobs) == 2, message="no publish job")
    build_part = publish_jobs[0]
    expect(
        ok="gh-action-pypi" not in build_part, message="upload before the publish job"
    )
    gate = "startsWith(github.ref, 'refs/tags/py-v')"
    expect(ok=gate in publish_jobs[1], message="publish not gated on py-v")


def test_docs_describe_pyo3() -> None:
    """Given docs/python.md, when read, then it names the pyo3 module and the call overhead."""
    text = (ROOT / "docs" / "python.md").read_text("utf-8")
    expect(ok=PYO3_MODULE in text, message="docs do not name the pyo3 module")
    expect(
        ok="the wheel uses the compiled pyo3 module" in text.lower(),
        message="no wheel note",
    )
    expect(
        ok="## ctypes vs pyo3 call overhead" in text, message="no call-overhead section"
    )
