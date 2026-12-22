# pyrmathmie wheels

The workflow [`wheels.yml`](../.github/workflows/wheels.yml) builds the wheels with maturin.

## Platforms

| Operating system | CPU | Wheel platform tag | ABI tag |
|---|---|---|---|
| Linux (glibc) | x86_64 | `manylinux` (`x86_64`) | `cp311-abi3` |
| Linux (glibc) | i686 | `manylinux` (`i686`) | `cp311-abi3` |
| Linux (musl) | x86_64 | `musllinux_1_2_x86_64` | `cp311-abi3` |
| Linux (glibc) | aarch64 | `manylinux` (`aarch64`) | `cp311-abi3` |
| Linux (musl) | aarch64 | `musllinux_1_2_aarch64` | `cp311-abi3` |
| macOS | x86_64 | `macosx_11_0_x86_64` | `cp311-abi3` |
| macOS | arm64 | `macosx_11_0_arm64` | `cp311-abi3` |
| Windows | AMD64 | `win_amd64` | `cp311-abi3` |
| Windows | ARM64 | `win_arm64` | `cp311-abi3` |

One `cp311-abi3` wheel serves CPython 3.11 and later.

## Minimum system versions

- macOS: version 11.0. The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`.
- musl Linux: musl 1.2. The workflow sets `musllinux_1_2`.
- glibc Linux: the workflow sets `manylinux: auto`. It sets no explicit glibc version.

## Contents of a wheel

- The compiled pyo3 module `pyrmathmie._native_pyo3`. It holds the Rust calculation code.
- The Python files of the package, which include the ctypes layer.
- The type stubs `__init__.pyi` and `_native_pyo3.pyi`.
- The marker file `py.typed`.

A wheel holds no separate C library.
The installed package uses the compiled module.

## Runtime dependencies

The package has no runtime dependency (`dependencies = []`).

## Tests of the wheels

The workflow installs each manylinux, macOS and Windows wheel and replays the reference rows.
It does not run this replay for the musllinux wheels.

## Source distribution

The workflow builds no source distribution.
[The install guide](python-install.md#build-from-source) tells how to build from source.

## How the wheels are made for a release

1. A push of a tag that starts with `v` starts the workflow. A person can also start it by hand.
2. The workflow keeps each wheel as a build artifact with the name `pyrmathmie-wheel-<platform>`.
3. The workflow publishes nothing and uses no secret.
4. A maintainer uploads the wheels to PyPI by hand.
