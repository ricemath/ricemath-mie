# ricemath-mie for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

Call the C library of ricemath-mie from GnuCOBOL 3 or later with `CALL STATIC`. Copybooks are in `cobol/copy/`.

## Build

```
cobc -x -free -fstatic-call -I cobol/copy -o fog cobol/example/fog.cob -Ltarget/release -lricemath_mie_capi
```

## Plain usage

Pass numbers `BY VALUE`, results and the error detail `BY REFERENCE`. A call returns a status: 0 is good.

### size_parameter

```cobol
COPY RMDETAIL.
...
CALL STATIC "rm_mie_size_parameter" USING BY VALUE RADIUS BY VALUE WAVELENGTH
    BY VALUE N-MEDIUM BY REFERENCE X BY REFERENCE DET RETURNING RC
```

A rejected input gives a non-zero status. `DET-FIELD` names the input. The program goes on.
The full example is `cobol/example/fog.cob`.

## Uncertainty

This section is optional. Copy `RMUNCERT.cpy` to get the -U entries, one for each function that has
a measured form (for example `RM-SIZE-PARAMETER-U` for `rm_mie_size_parameter_propagate`). libcob limits a dynamic CALL name to 31 characters, so for a longer C name use `CALL STATIC` with the literal and compile with `cobc -fstatic-call`.
The plain calls do not change: same signatures, same status codes, same result bits.

Plain call and call with uncertainty, side by side:

```cobol
*> plain call
CALL STATIC "rm_mie_size_parameter" USING BY VALUE RADIUS BY VALUE WAVELENGTH
    BY VALUE N-MEDIUM BY REFERENCE X BY REFERENCE DET RETURNING RC

*> call with uncertainty: measured inputs in the same order, arrays by reference
CALL RM-SIZE-PARAMETER-U USING RMU-V(1) RMU-S(1) BY VALUE NO-PTR
    BY REFERENCE RMU-OUT-V(1) RMU-OUT-S(1) RMU-OUT-NOTE(1) RMU-GRAD(1) DET
    RETURNING RC
```

`RMU-V` holds the values, `RMU-S` the standard deviations (0 means exact). The correlation is a row-major
n by n array by reference, or `NO-PTR BY VALUE` for independent inputs. `RMU-GRAD` holds one row for each
output and one column for each input. Outputs are written only when the status is 0.
A bad standard deviation gives status 6 and the field name `std_dev`.

### Notes

Always read the note after status 0: a warning keeps a valid result. The note is `kind + 256 * input`.
`RMU-NOTE-KIND` is 1 for near a limit or a corner and 2 for an unavailable output (value and
standard deviation are NaN). `RMU-NOTE-INPUT` is the one-based input. Call `rm_mie_note_text` with the
note, set the address of `RMU-NOTE-TEXT` to the returned pointer and read up to the first `LOW-VALUE`.
The example `cobol/example/uncertain.cob` shows this, and `cobol/test/uncertainty.cob` checks it.
