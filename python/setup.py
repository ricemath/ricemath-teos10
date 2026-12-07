# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the platform wheel of pyrmteos10."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-teos10-capi"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "darwin":
        return "libricemath_teos10_capi.dylib"
    if sys.platform == "win32":
        return "ricemath_teos10_capi.dll"
    return "libricemath_teos10_capi.so"


def release_folder() -> Path:
    """Return the cargo release folder, under the target triple of CARGO_BUILD_TARGET if set."""
    target = ROOT / "target"
    triple = os.environ.get("CARGO_BUILD_TARGET")
    if triple:
        target = target / triple
    return target / "release"


class BuildWithLibrary(build_py):
    """Run cargo for the C library, then copy it into the build copy of `pyrmteos10/_lib/`."""

    def run(self) -> None:
        """Build the Python files, then add the C library next to them."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is not on PATH: install Rust to build the pyrmteos10 wheel"
            raise RuntimeError(msg)
        subprocess.run(
            [cargo, "build", "--release", "--locked", "-p", CRATE],
            cwd=ROOT,
            check=True,
        )
        source = release_folder() / library_name()
        if not source.is_file():
            msg = f"cargo did not write {source}"
            raise RuntimeError(msg)
        folder = Path(self.build_lib) / "pyrmteos10" / "_lib"
        folder.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, folder / library_name())


class PlatformDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel tag is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a native library."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no Python ABI, the library needs a platform."""

    def get_tag(self) -> tuple[str, str, str]:
        """Return the Python tag `py3`, the ABI tag `none` and the platform tag of the build."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=PlatformDistribution,
)
