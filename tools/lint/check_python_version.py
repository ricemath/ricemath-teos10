"""Check that the Python package version equals the version of the Rust crate.

The repository root is two folders above this script. The check reads `version` in the
`[package]` table of the root Cargo.toml and `version` in the `[project]` table of
python/pyproject.toml. It exits 1 with a message on stderr when they differ or are missing.
"""

import sys
import tomllib
from pathlib import Path


def main() -> int:
    """Return 0 when the two versions are equal, else print the difference and return 1."""
    root = Path(__file__).resolve().parents[2]
    with (root / "Cargo.toml").open("rb") as handle:
        crate = tomllib.load(handle).get("package", {}).get("version")
    with (root / "python/pyproject.toml").open("rb") as handle:
        python = tomllib.load(handle).get("project", {}).get("version")
    if not crate or not python:
        print(
            "python version: version missing in Cargo.toml or python/pyproject.toml",
            file=sys.stderr,
        )
        return 1
    if crate != python:
        print(
            f"python version: python/pyproject.toml has {python}, "
            f"Cargo.toml has {crate}; they must be equal",
            file=sys.stderr,
        )
        return 1
    print(f"python version: {python} equals the crate version")
    return 0


if __name__ == "__main__":
    sys.exit(main())
