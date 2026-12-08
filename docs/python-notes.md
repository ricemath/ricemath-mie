# pyrmathmie: notes for Python users

## Number types

Real arguments accept `float` and `int`. The index `m` also accepts `complex`.
A string as a real argument raises `TypeError`.
The package converts `m` with `complex(value)`. Thus, `m` also accepts a string such as `"1.5"`.

```python
import pyrmathmie as mie

assert mie.q_ext(1, 2) == mie.q_ext(1.0, 2.0 + 0j)
assert mie.q_ext(1.0, "1.5") == mie.q_ext(1.0, 1.5)
try:
    mie.q_ext("1.0", 1.5)
except TypeError:
    pass
else:
    raise AssertionError("expected TypeError")
```

## Single precision

Each function has a twin with the suffix `_f32`, for example `q_ext_f32`.
The twin rounds the inputs to f32 and calculates in f32.
It returns Python `float` or `complex` values. Counts stay `int`.
A value that is too large for f32 becomes infinity, and the input rules reject it.

```python
import pyrmathmie as mie

assert type(mie.q_ext_f32(1.0, 1.5)) is float
try:
    mie.cross_section_f32(1e39, 1.0)
except mie.InvalidInputError:
    pass
else:
    raise AssertionError("expected InvalidInputError")
```

## Sequences and arrays

Each function calculates one case. No function takes a list, a tuple, a buffer or an array.
A `memoryview` or a `bytearray` as an argument raises an error. Use a loop for many cases.
The package does not need NumPy.

```python
import pyrmathmie as mie

values = [mie.q_ext(x, 1.5) for x in (0.5, 1.0, 2.0)]
assert len(values) == 3
```

`coefficients` is the one function that returns sequences.
It returns two lists, `a` and `b`. The coefficient of order `n` has the index `n - 1`.

```python
import pyrmathmie as mie

a, b = mie.coefficients(1.0, 1.5)
assert len(a) == len(b) == mie.terms(1.0)
assert type(a) is list and type(a[0]) is complex
```

## NaN and infinity

NaN and infinity are not valid inputs. They raise `InvalidInputError`.
When valid inputs have no finite result, the function raises `NoValueError`.

```python
import math

import pyrmathmie as mie

for bad in (math.nan, math.inf):
    try:
        mie.q_ext(bad, 1.5)
    except mie.InvalidInputError as error:
        assert error.field == "x"
    else:
        raise AssertionError("expected InvalidInputError")
```

## Exceptions

| Python class | Also a subclass of | Rust error | C status |
|---|---|---|---|
| `InvalidInputError` | `MieError`, `ValueError` | `Error::InvalidInput` | 1 |
| `NoValueError` | `MieError`, `ArithmeticError` | `Error::NoValue` | 2 |
| `MieError` | `Exception` | none | other nonzero values |
| `LibraryNotFoundError` | `OSError` | none | none |

A `MieError` has the attributes `code`, `status`, `kind_name`, `position`, `field` and `reason`.
`status` is the C status. `code` is the full C code.
`position` counts the arguments of the C function from zero. It can be `None`.
`LibraryNotFoundError` occurs only with the ctypes layer, at import. It has none of these attributes.

```python
import pyrmathmie as mie

try:
    mie.size_parameter(1.0, -1.0, 1.0)
except ValueError as error:
    assert isinstance(error, mie.InvalidInputError)
    assert (error.status, error.field, error.position) == (1, "wavelength", 1)
else:
    raise AssertionError("expected an error")
```

## Keyword arguments

You can give each argument by position or by keyword. No argument has a default value.

```python
import pyrmathmie as mie

x = mie.size_parameter(radius=0.5, wavelength=0.55, n_medium=1.0)
assert x == mie.size_parameter(0.5, 0.55, 1.0)
```

## Threads and the GIL

The compiled module releases the GIL during the calculation.
The ctypes layer also releases the GIL during the C call.
Each call makes its own work buffers. No error data stays between calls.

```python
from concurrent.futures import ThreadPoolExecutor

import pyrmathmie as mie

with ThreadPoolExecutor(max_workers=4) as pool:
    results = list(pool.map(lambda x: mie.q_ext(x, 1.5), [1.0, 2.0, 3.0, 4.0]))
assert results == [mie.q_ext(x, 1.5) for x in [1.0, 2.0, 3.0, 4.0]]
```

## Compiled module or ctypes layer

The package uses the compiled pyo3 module when it is present. A wheel has this module.
If the module is absent, the package uses the ctypes layer and a C library.
`pyrmathmie.BACKEND` shows the choice: `"pyo3"` or `"ctypes"`.
Both give the same names, signatures, exception classes and result bits.

```python
import pyrmathmie as mie

assert mie.BACKEND in ("pyo3", "ctypes")
```

## Differences from the Rust API

- You give no work slice. The package makes the buffers for each call.
- `coefficients` returns two lists. The Rust function writes into your slices and returns a count.
- A complex value is a Python `complex`, not the Rust type `Complex`.
- Single precision uses the `_f32` names. Rust uses one generic name for f64 and f32.
- Errors are exceptions, not `Result` values.

The function names without a suffix are the same as in Rust.

## Units and conventions

`radius` and `wavelength` must have the same length unit. The wavelength is the vacuum wavelength.
`cross_section` returns the square of the unit of `radius`.
`mu` is the cosine of the scattering angle, not the angle.
Absorption has a positive imaginary index, because the time convention is `exp(-i omega t)`.

## Version and type hints

`pyrmathmie.__version__` is the version of the calculation library.
The package has `py.typed` and `.pyi` stubs for type checkers.

```python
import pyrmathmie as mie

assert isinstance(mie.__version__, str)
```
