# Python

## Status

Parts 1 to 4 are complete: ctypes bindings, all numerical functions, fixture
replay with equal bits, thread tests, documentation and a checked example.
The PyPI package name is `pyrmathmie`. Its platform wheels (`cp311-abi3-<platform>`,
built by maturin) hold the compiled pyo3 module `pyrmathmie._native_pyo3` and the
ctypes layer. The wheel uses the compiled pyo3 module: after `import pyrmathmie`,
`pyrmathmie.BACKEND` is `"pyo3"`. The wheel holds no C library; the ctypes layer is
used from a checkout, with the C library of `capi/`. Release 0.2 functions
that the C library does not export are not in this package.

## Install

```sh
pip install pyrmathmie
```

```python
import pyrmathmie
```

The package needs Python 3.11 or later. A wheel needs no compiler and no Rust.
A wheel has no runtime dependency. `.github/workflows/wheels.yml` builds wheels
with maturin-action for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux).
- macOS x86_64 and arm64.
- Windows AMD64.

### Build from source

You need a checkout of the repository, cargo and maturin.
Run this command from the repository root. It builds a wheel for your machine:

```sh
cd python && maturin build --release --locked --out ../target/wheels
```

`tools/gate.sh` builds this wheel, installs it in a fresh virtual environment,
checks that `import pyrmathmie` uses `pyrmathmie._native_pyo3`, and replays the fixtures
through it with equal bits for f64 and f32.

## Backends: pyo3 and ctypes

`import pyrmathmie` uses the compiled pyo3 module `pyrmathmie._native_pyo3` when it is
present (an installed wheel), else the ctypes layer: pure Python over the C
library, using only the Python standard library. Both backends have the same public
names, signatures and error classes (`python/tests/test_pyo3_parity.py`), and
neither contains numerical formulas of its own.

## Call overhead: ctypes and pyo3

The pyo3 module converts arguments and results in Rust and calls the core directly;
the ctypes layer builds C arguments, a work buffer and an error detail struct in
Python for each call. Measured on one Linux x86_64 machine (CPython 3.14, release
build, best of five `timeit` runs; the machine was under load, so read the ratio,
not the absolute values):

| Call | ctypes | pyo3 |
| --- | --- | --- |
| `size_parameter(0.5, 0.6328, 1.0)` | 7.95 µs | 0.24 µs |
| `q_ext(1.0, 1.5+0.01j)` | 18.18 µs | 2.72 µs |

The overhead is per call; for large `x` the series work dominates and the two
backends take about the same time. Results have equal bits in both backends.

## Library search order

`import pyrmathmie` loads the first of:

1. the file named by `RICEMATH_MIE_LIB`, when that variable is set (no other place is then tried);
2. `_lib/<library name>` next to `_native.py`, the copy inside an installed wheel;
3. `target/release/<library name>` of the checkout.

The `LibraryNotFoundError` message names all three places.

## Setup from a checkout

From the repository root, build the C library:

```sh
cargo build --release -p ricemath-mie-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable. By default it loads the shared
library in `target/release/` relative to the checkout: `libricemath_mie_capi.so`
on Linux, `libricemath_mie_capi.dylib` on macOS, or `ricemath_mie_capi.dll` on Windows.
Set `RICEMATH_MIE_LIB` to use a different shared library, for example:

```sh
PYTHONPATH=python RICEMATH_MIE_LIB=/path/to/libricemath_mie_capi.so python3 python/examples/example.py
```

The explicit library path takes precedence; a missing or unloadable library
raises `LibraryNotFoundError` during import. `RICEMATH_MIE_LIB` selects the
library; the Python package must still be on the Python import path.

## API

Import as `import pyrmathmie as mie`. All inputs can be passed by position or
keyword. In the table, `m` accepts `complex | float`; the index is relative to
the medium except for `relative_index`, whose `m` is the particle index.
`mu` is the scattering-angle cosine. The f64 functions return Python `float`,
`complex`, or `int` values. Each `_f32` twin rounds inputs to f32, computes in
f32 and widens results exactly to Python floats (also inside complex results).
Counts remain integers. The input domains and positive imaginary absorption
convention are the same as in the [C library](c-api.md#input-rules).

| Python f64 | C f64 | Python f32 | C f32 | Python inputs | Result |
|---|---|---|---|---|---|
| `terms` | `rm_mie_terms` | `terms_f32` | `rm_mie_terms_f32` | `x` | `int` |
| `work_len` | `rm_mie_work_len` | `work_len_f32` | `rm_mie_work_len_f32` | `x` | `int` |
| `size_parameter` | `rm_mie_size_parameter` | `size_parameter_f32` | `rm_mie_size_parameter_f32` | `radius, wavelength, n_medium` | `float` |
| `relative_index` | `rm_mie_relative_index` | `relative_index_f32` | `rm_mie_relative_index_f32` | `m, n_medium` | `complex` |
| `cross_section` | `rm_mie_cross_section` | `cross_section_f32` | `rm_mie_cross_section_f32` | `q, radius` | `float` |
| `rayleigh_q_sca` | `rm_mie_rayleigh_q_sca` | `rayleigh_q_sca_f32` | `rm_mie_rayleigh_q_sca_f32` | `x, m` | `float` |
| `rayleigh_q_abs` | `rm_mie_rayleigh_q_abs` | `rayleigh_q_abs_f32` | `rm_mie_rayleigh_q_abs_f32` | `x, m` | `float` |
| `rayleigh_q_ext` | `rm_mie_rayleigh_q_ext` | `rayleigh_q_ext_f32` | `rm_mie_rayleigh_q_ext_f32` | `x, m` | `float` |
| `q_ext` | `rm_mie_q_ext` | `q_ext_f32` | `rm_mie_q_ext_f32` | `x, m` | `float` |
| `q_sca` | `rm_mie_q_sca` | `q_sca_f32` | `rm_mie_q_sca_f32` | `x, m` | `float` |
| `q_abs` | `rm_mie_q_abs` | `q_abs_f32` | `rm_mie_q_abs_f32` | `x, m` | `float` |
| `asymmetry` | `rm_mie_asymmetry` | `asymmetry_f32` | `rm_mie_asymmetry_f32` | `x, m` | `float` |
| `q_pr` | `rm_mie_q_pr` | `q_pr_f32` | `rm_mie_q_pr_f32` | `x, m` | `float` |
| `q_back` | `rm_mie_q_back` | `q_back_f32` | `rm_mie_q_back_f32` | `x, m` | `float` |
| `amplitude_s1` | `rm_mie_amplitude_s1` | `amplitude_s1_f32` | `rm_mie_amplitude_s1_f32` | `x, m, mu` | `complex` |
| `amplitude_s2` | `rm_mie_amplitude_s2` | `amplitude_s2_f32` | `rm_mie_amplitude_s2_f32` | `x, m, mu` | `complex` |
| `mueller_s11` | `rm_mie_mueller_s11` | `mueller_s11_f32` | `rm_mie_mueller_s11_f32` | `x, m, mu` | `float` |
| `mueller_s12` | `rm_mie_mueller_s12` | `mueller_s12_f32` | `rm_mie_mueller_s12_f32` | `x, m, mu` | `float` |
| `mueller_s33` | `rm_mie_mueller_s33` | `mueller_s33_f32` | `rm_mie_mueller_s33_f32` | `x, m, mu` | `float` |
| `mueller_s34` | `rm_mie_mueller_s34` | `mueller_s34_f32` | `rm_mie_mueller_s34_f32` | `x, m, mu` | `float` |
| `phase_function` | `rm_mie_phase_function` | `phase_function_f32` | `rm_mie_phase_function_f32` | `x, m, mu` | `float` |
| `linear_polarization` | `rm_mie_linear_polarization` | `linear_polarization_f32` | `rm_mie_linear_polarization_f32` | `x, m, mu` | `float` |
| `coefficients` | `rm_mie_coefficients` | `coefficients_f32` | `rm_mie_coefficients_f32` | `x, m` | `(list[complex], list[complex])` |

`relative_index` and both amplitudes return Python complex numbers.
`coefficients(x, m)` returns `(a, b)`, two independent lists of complex numbers,
with the coefficient of order `n` at index `n - 1`; each list has `terms(x)` entries.

Python callers do not supply scratch buffers. Each series call allocates its
own work buffer with `work_len(x)` elements (the matching `_f32` function gives
the f32 count). `coefficients` instead allocates two coefficient arrays with
`terms(x)` elements each. These arrays and all error details belong to the call.
No buffer must be supplied or retained between Python calls.

The remaining public names are:

| Python name | Meaning / C counterpart |
|---|---|
| `MieError` | Base exception for a nonzero C code; other kinds also use this class |
| `InvalidInputError` | Kind 1, also a `ValueError` |
| `NoValueError` | Kind 2, also an `ArithmeticError` |
| `LibraryNotFoundError` | Import-time loader failure, an `OSError` |
| `__version__` | Library version from `rm_mie_version` |

`MieError` and its subclasses expose `code` (the full integer code), `status`
(the integer error kind), `kind_name` (the C kind name), `position` (the zero-based
C argument position, or `None` when absent), `field` (the core argument name),
and `reason` (the reason text). `LibraryNotFoundError` is a loader exception and
does not have those C error fields. The code, rather than the field, identifies
the C argument position; hidden C buffer arguments still count as positions.
Kind and kind name come from `rm_mie_error_kind` and `rm_mie_error_kind_name`.

| Name | Meaning |
|---|---|
| `NearLimitWarning` | A `UserWarning`: a measured input is near a limit; the result is kept. |
| `UncertainComplex` | The result of `relative_index` for a measured input: `real`, `imag`, `unavailable`. |

## Measured inputs

Read more in [Numbers with an uncertainty](https://github.com/ricemath/ricemath-mie/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Six functions also accept measured numbers: `size_parameter`, `relative_index`,
`cross_section`, `rayleigh_q_sca`, `rayleigh_q_abs`, `rayleigh_q_ext` and their `_f32`
twins. A measured number is any object with numeric `nominal` and `std_dev` attributes.
It can stand at any scalar position and can be mixed with plain numbers. For `m`, the
`std_dev` belongs to the real part and the imaginary part is exact. The measured path
needs the C library (`RICEMATH_MIE_LIB`).

**Plain calls do not change.** A call with plain numbers has the same signature, the same
errors, the same result bits and the same speed as before. The measured path starts only
after an argument that is not a plain number is found.

Plain call:

```python
import pyrmathmie as mie

print(mie.size_parameter(0.5, 0.55, 1.0))
```

Side by side, with a measured radius (`radius` is any object with `nominal` and `std_dev`):

| Call | Result |
|---|---|
| `mie.size_parameter(0.5, 0.55, 1.0)` | a `float` |
| `mie.size_parameter(radius, 0.55, 1.0)` | the caller's type: `nominal` equals the plain result |

- Each result is `value + sum(g[i] * (x[i] - x[i].nominal))`, built with the caller's operators.
- If the caller's type has a `covariance(a, b)` function, the C call receives the correlations.
- `relative_index` returns an `UncertainComplex` with `real`, `imag` and `unavailable`.
- An input within 2 standard deviations of a limit gives a `NearLimitWarning` (a `UserWarning`).
- A field without a valid uncertainty is `None`, with its reason in `unavailable`. If no field is left, the call raises an error.
- A bad `std_dev` raises an error that is a `MieError` and a `ValueError` and names `std_dev`.
- A list or array of measured numbers raises `TypeError`.

## Threads

The C library has no shared mutable state. Each concurrent call needs its own
work buffer, output locations and detail struct, as described in
[the C documentation](c-api.md#codes-and-outputs). The Python package creates
fresh work buffers and an error detail struct for each call. ctypes releases
the Python lock during the C call, allowing calls from Python threads to overlap.
No error data is stored between calls. A saved code can be decoded in another
thread even after that thread makes a different failing call; requesting no
C detail does not change the meaning of the code.

`python/tests/test_threads.py` uses eight workers to call every numerical
function in f64 and f32 four times on the fixture arguments, comparing full
result bits and error classes, codes and fields with serial calls. Coefficient
rows with `x > 100` are excluded to keep this test under 20 seconds.

## Equal bits

Part 3's `python/tests/test_replay.py` replays all 16,075 fixture rows, including
input errors, through the public Python functions. It compares results with
the native Rust fixture replay stream: f64 bits directly, and f32 values widened
exactly to f64 for comparison. Coefficient rows compare the selected coefficient
and returned count; other complex results compare both components. Error rows
compare full codes and detail fields. Every one of the 23 numerical functions
is covered in both precisions. This proves binding agreement on those fixtures;
it is not an accuracy bound for inputs outside them.

## Example

[The example](../python/examples/example.py) models the same water droplet as
[the C example](../capi/examples/example.c): radius 0.5 and vacuum wavelength
0.55 micrometres, medium index 1 and particle index 1.33 + 0i. It prints f64
results with 15 significant digits, f32 with 6, then catches `InvalidInputError`
for `q_ext(2e4, m)` and prints its code, status, kind name and field.
Run it with the setup command above. `python/tests/test_example.py` checks its
output against this block and the C document's expected output.

<!-- expected output of python/examples/example.py -->
```text
size_parameter = 5.71198664289053
relative_index = 1.33 0
work_len = 46
q_ext = 3.92639210421455
q_sca = 3.92639210421455
q_abs = 0
asymmetry = 0.855569147269044
cross_section = 3.08378114742835
phase_function(-1) = 0.0102390345096381
phase_function(0) = 0.00750128811449071
phase_function(1) = 2.67545744925453
amplitude_s1(1) = 32.0263940431061 -7.14582038829476
q_ext_f32 = 3.92639
q_ext(2e4) = 257 1 invalid_input x
```
