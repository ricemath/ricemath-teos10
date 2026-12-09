# Install pyrmathteos10

## Requirements

The package needs CPython 3.11 or later (`requires-python = ">=3.11"`).
Each wheel has the `abi3` tag (`cp311-abi3`).
Thus one wheel for each platform is applicable to all these Python versions.
The package has no runtime dependency.
The [wheel notes](python-wheels.md) list the platforms.

## Install in a virtual environment

On Linux and macOS, use these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathteos10
```

On Windows, use these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathteos10
```

The short command is `pip install pyrmathteos10`.

## Check the installation

Run this command:

```sh
python -c "import pyrmathteos10 as rm; print(rm.sa_from_sp(35.0, 0.0))"
```

The command prints the Absolute Salinity in g/kg:

```text
35.16504
```

The same check in Python code is:

```python
import pyrmathteos10 as rm

print(rm.sa_from_sp(35.0, 0.0))
```

## Build from source

Use this procedure when no wheel is applicable to your platform.
The project builds no source distribution, thus you need a copy of the repository.

1. Install the `stable` Rust toolchain, which `rust-toolchain.toml` names.
2. Get the repository and go to its `python` folder.
3. Install maturin.
4. Download the Rust dependencies.
5. Build the wheel.
6. Install the wheel.

```sh
git clone https://github.com/ricemath/ricemath-teos10
cd ricemath-teos10/python
python -m pip install "maturin>=1.9,<2"
cargo fetch --locked --manifest-path pyo3/Cargo.toml
maturin build --release --locked --offline --compatibility linux --out ../target/wheels
python -m pip install --no-deps --no-index --find-links ../target/wheels pyrmathteos10
```

The option `--compatibility linux` is for Linux.
On macOS and Windows, remove this option from the `maturin build` command.

## Use a C library that you built

The package normally uses the compiled module `pyrmathteos10._native_pyo3`.
When Python cannot import this module, the package uses a ctypes layer.
The ctypes layer calls the C library of ricemath-teos10.
The environment variable `RICEMATH_TEOS10_LIB` gives the path of this library.
The variable has no effect when the compiled module is available.

1. Go to the top folder of the repository.
2. Build the C library.
3. Set `RICEMATH_TEOS10_LIB` to the path of the library.
4. Set `PYTHONPATH` to the `python` folder.

On Linux, use these commands:

```sh
cargo build --locked --release -p ricemath-teos10-capi
export RICEMATH_TEOS10_LIB="$PWD/target/release/libricemath_teos10_capi.so"
export PYTHONPATH="$PWD/python"
```

The library file name on macOS is `libricemath_teos10_capi.dylib`.
The library file name on Windows is `ricemath_teos10_capi.dll`.

## When no library is found

The import fails with `LibraryNotFoundError`, which is an `OSError`.
The message starts with `C library not found: set RICEMATH_TEOS10_LIB to its path`.
It also gives the other paths that the ctypes layer can use.
When you set the variable, the ctypes layer looks only at that path.

For an installed wheel, this error shows that Python could not import the compiled module.
Install a wheel that is applicable to your platform, or build one from source.

## Uninstall

```sh
python -m pip uninstall pyrmathteos10
```
