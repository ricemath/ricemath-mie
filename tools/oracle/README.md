# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the Riccati-Bessel functions from `mpmath.besselj` and `bessely` of half-integer order, the coefficients and the series at 50 digits, summed to `x + 16 x^(1/3) + 30` terms), route S (an independent mpmath calculation: the downward recurrence of `D_n`, the upward recurrences with extra digits, the angular functions from `mpmath.legendre`) and route X (`scipy.special.spherical_jn` and `spherical_yn`, the series in numpy float64). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ by more than `1e-40` of the scale or when a row cannot be computed. `--jobs N` sets the worker processes (default 4). |

Run from the repository root (about 2 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.

`--density K` (a positive integer, default 1) inserts points between the existing grids and samples up to K times as many coefficient orders, keeping the original inputs and validation rules.
For K > 1, supply `--out DIR` outside `tests/fixtures/`, for example `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out target/dense`; each output header records the density.
