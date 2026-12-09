# Install pyrmathnbody

## Install from PyPI

Use pip to install the package:

```sh
pip install pyrmathnbody
```

The package needs Python 3.11 or later (`requires-python = ">=3.11"`).
The package has no runtime dependency.
Each wheel is an abi3 wheel with the tag `cp311-abi3`.
One wheel works with Python 3.11 and with all later versions on the same platform.
[docs/python-wheels.md](python-wheels.md) lists the platforms.

## Use a virtual environment

On Linux and macOS, make and use a virtual environment as follows:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathnbody
```

On Windows, use these commands in PowerShell:

```powershell
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathnbody
```

## Check the install

Run this program. It uses the same functions as the example in the package readme:

```python
import pyrmathnbody as nb

mu = [0.6, 0.4]
pos = [[-0.4, 0.0, 0.0], [0.6, 0.0, 0.0]]
vel = [[0.0, -0.5, 0.0], [0.0, 0.75, 0.0]]
print(f"energy {nb.energy(mu, pos, vel, 0.0):.15g}")
i, j, distance = nb.closest_pair(pos)
print(f"closest_pair {i} {j} {distance:.15g}")
```

The program prints these lines:

```text
energy -0.0525
closest_pair 0 1 1
```

To see which layer the package uses, print `pyrmathnbody.BACKEND`.
A wheel uses the compiled module `pyrmathnbody._native_pyo3`.

## Build from source

Build from source when no wheel matches your platform.
The workflow builds no source distribution, so use a copy of the repository.
Use the Rust toolchain of `rust-toolchain.toml`.
That file selects the `stable` channel with the components `clippy` and `rustfmt`.
Install `maturin` as well (`maturin>=1.9,<2`).

The gate builds the wheel with this command:

```sh
cd python
maturin build --quiet --release --offline --locked --compatibility linux --target-dir ../target/maturin --out ../target/wheels
```

Remove `--offline` when the build must download crates.
Install the wheel that the command writes to `target/wheels`:

```sh
pip install target/wheels/pyrmathnbody-0.1.1-cp311-abi3-*.whl
```

## Point the package at your own C library

The compiled module needs no C library.
The ctypes layer needs the C library of `capi/`.
The package uses the ctypes layer only when the compiled module is missing.
This happens, for example, when you set `PYTHONPATH=python` in a repository copy.

First, build the C library:

```sh
cargo build --release -p ricemath-nbody-capi
```

The ctypes layer loads the C library in this order:

1. The file that the environment variable `RICEMATH_NBODY_LIB` names.
2. The file in the package folder `pyrmathnbody/_lib/`, when that file exists.
3. The file in `target/release/` of a repository copy.

When `RICEMATH_NBODY_LIB` is set, the package tries only that file.
Set the variable to the full path of your own build:

```sh
export RICEMATH_NBODY_LIB=/full/path/of/libricemath_nbody_capi.so
```

The file is `libricemath_nbody_capi.dylib` on macOS and `ricemath_nbody_capi.dll` on Windows.

## Error: library not found

When the ctypes layer cannot load the library, the import raises `LibraryNotFoundError`.
The message names the variable and the two paths that the package knows.
The message has this form:

```text
RICEMATH_NBODY_LIB=<value>; wheel library <path>; repository library <path>: <reason>
```

To fix the error, build the C library and set `RICEMATH_NBODY_LIB`.

## Uninstall

Use pip to remove the package:

```sh
pip uninstall pyrmathnbody
```
