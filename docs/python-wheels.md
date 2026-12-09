# pyrmathteos10 wheels

## Platforms

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds these wheels:

| Operating system | CPU | Wheel platform tag | Python and ABI tag |
|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux`, `x86_64` | `cp311-abi3` |
| Linux (glibc) | aarch64 | `manylinux`, `aarch64` | `cp311-abi3` |
| macOS 11 or later | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` |
| macOS 11 or later | arm64 | `macosx_11_0_arm64` | `cp311-abi3` |
| Windows | amd64 | `win_amd64` | `cp311-abi3` |

The workflow builds no `musllinux` wheel.

## Minimum system versions

The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`.
For Linux, the workflow sets `manylinux: auto`.
It does not set a minimum glibc version.
The name of each Linux wheel file shows its `manylinux` tag.

## Content of a wheel

A wheel holds these parts:

- The compiled pyo3 module `pyrmathteos10._native_pyo3`, which contains the Rust core.
- The Python files of the package, which include the ctypes layer.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.
- The licence files `LICENSE-MIT` and `LICENSE-APACHE`.

A wheel does not hold the C library.
Thus the ctypes layer needs a C library that you build.
See [Install pyrmathteos10](python-install.md).

## Runtime dependencies

There are none (`dependencies = []`).

## Source distribution

The workflow builds and uploads only wheel files.
It builds no source distribution.

## Tests of the wheels

For each platform, the workflow installs the wheel in a new virtual environment.
It then compares the fixture results of the wheel with the results of the Rust crate.

## Releases

A tag `py-v<version>` starts the workflow `wheels.yml`.
The version in `python/pyproject.toml` must be the same as the version in the tag.
The workflow uploads the wheels to PyPI with trusted publishing.
It uses no API token.
A manual run of the workflow builds the wheels and does not upload them.
See [the release procedure](python-release.md).
