# Install pyrmathmie

## Install with pip

```sh
pip install pyrmathmie
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The wheels have the tag `cp311-abi3`.
Thus, one wheel for each platform serves CPython 3.11 and later.
A wheel needs no compiler and no Rust. A wheel has no runtime dependency.
[The wheel notes](python-wheels.md) give the platforms.

## Use a virtual environment

On Linux and macOS, run these commands:

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install pyrmathmie
```

On Windows, run these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install pyrmathmie
```

In the Windows Command Prompt, activate with `.venv\Scripts\activate.bat`.

## Check the installation

Run this command:

```sh
python -c "import pyrmathmie as mie; print(mie.size_parameter(0.5, 0.55, 1.0))"
```

The command prints a number near `5.711987`.
This Python code does the same check:

```python
import pyrmathmie as mie

x = mie.size_parameter(0.5, 0.55, 1.0)  # radius, vacuum wavelength, medium index
assert f"{x:.6f}" == "5.711987"
```

## Build from source

Use this procedure when no wheel matches your platform.
The wheel workflow builds no source distribution. Thus, you build from a copy of the repository.

You need these tools:

- Python 3.11 or later.
- Rust from the `stable` channel, as `rust-toolchain.toml` sets. The minimum Rust version is 1.85.
- maturin 1.9 or later, but before version 2.

1. Get the source of the [repository](https://github.com/ricemath/ricemath-mie).
2. Open a shell in the repository root.
3. Build the wheel with this command:

```sh
(cd python && maturin build --release --offline --locked --interpreter python3 \
  --target-dir ../target/pyo3-build --out ../target/wheels)
```

4. Install the wheel from `target/wheels/`:

```sh
python -m pip install --no-deps target/wheels/pyrmathmie-*.whl
```

The project gate uses the build command of step 3.
The `--offline` option needs Rust crates that cargo already downloaded.
Remove `--offline` if cargo must download them.
These shell commands are for Linux and macOS.

## Use a C library that you built

A wheel holds a compiled module and needs no C library.
Without the compiled module, the package uses its ctypes layer and loads a C library.
This is the usual case when you use the package directly from the repository.

1. Build the C library from the repository root:

```sh
cargo build --release -p ricemath-mie-capi
```

2. Set `RICEMATH_MIE_LIB` to the full path of the library. This example is for Linux:

```sh
export RICEMATH_MIE_LIB="$PWD/target/release/libricemath_mie_capi.so"
PYTHONPATH=python python3 python/examples/example.py
```

The library name is `libricemath_mie_capi.dylib` on macOS and `ricemath_mie_capi.dll` on Windows.

If `RICEMATH_MIE_LIB` is set, the ctypes layer tries only that file.
If it is not set, the layer tries `_lib/` in the package folder.
Then it tries `target/release/` in the repository.
The compiled module does not read this variable.

## Error when no library is found

The import fails with `LibraryNotFoundError`, which is an `OSError`.
The message has this form:

```text
Cannot load RICEMATH_MIE_LIB=<value>; wheel library: <file>; repository library: <file>
```

`<value>` is `None` when the variable is not set.

## Uninstall

```sh
python -m pip uninstall pyrmathmie
```
