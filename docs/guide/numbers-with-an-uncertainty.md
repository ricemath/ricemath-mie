# Numbers with an uncertainty

Use this page when your inputs are measured and you want to know how much the result can differ.
Give each measured input as a value and a standard deviation (`std_dev`). The function returns the
result with its own `std_dev`.

## When to use it

The `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` types are shared by the ricemath libraries: they are the types of the crate `ricemath-core` (alias `num_core`, module `measured`), and `ricemath_mie::uncertain` exports them again. A `Measured` value of another ricemath library goes into a `_u` function with no conversion. `Measured::from_fraction` is available through the exported `Fraction`.

- Your radius, wavelength or index comes from a measurement and has an error bar.
- You want the error bar of a size parameter, a cross section or a Rayleigh efficiency.
- You want to know which input causes most of the error. The gradient tells you.

If you have exact numbers, use the plain call. It is the simpler one.

## Without uncertainty nothing changes

The plain call is the same as before. It has the same name, the same arguments, the same error
messages, the same type of result and the same result bits. It is not slower. It needs no new
argument and nothing more to install. You can use the whole library and never read this page.

## What `std_dev` means

`std_dev` is one standard deviation of a measured input, in the unit of that input. For a
temperature it is a difference. A `std_dev` of 0 means the input is exact. If all inputs are exact,
the result has a `std_dev` of 0.

The value of the uncertain result has the same bits as the plain result. The `std_dev` of the
result is the square root of the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`. Here `g` is
the partial derivative for each input, `u` is the `std_dev` of each input, and `r` is the
correlation matrix. When you give no matrix, `r` is the identity matrix: the inputs are independent.

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## The plain call and the uncertain call, side by side

To change from plain to uncertain, give each input as a measured number: a value and a `std_dev`.
Keep the order of the arguments of the plain function. The example is `size_parameter`.

### Rust

```rust
use ricemath_mie::physical::{size_parameter, size_parameter_u};
use ricemath_mie::uncertain::Measured;
let plain = size_parameter(0.5_f64, 0.55, 1.33).unwrap();
let radius = Measured::new(0.5, 0.005).unwrap();
let wavelength = Measured::new(0.55, 0.001).unwrap();
let u = size_parameter_u(radius, wavelength, Measured::exact(1.33)).unwrap();
println!("plain = {plain:.6}");
println!("value = {:.6}, std_dev = {:.6}", u.value, u.std_dev);
```

```text
plain = 7.596942
value = 7.596942, std_dev = 0.077215
```

### Go

```go
plain, _ := mie.SizeParameter(0.5, 0.55, 1.33)
radius, _ := mie.NewMeasured(0.5, 0.005)
wavelength, _ := mie.NewMeasured(0.55, 0.001)
u, _ := mie.SizeParameterU(radius, wavelength, mie.Exact(1.33))
fmt.Printf("plain = %.6f\nvalue = %.6f\nstd_dev = %.6f\n", plain, u.Value, u.StdDev)
```

```text
plain = 7.596942
value = 7.596942
std_dev = 0.077215
```

### Python

| Plain call | Uncertain call |
|---|---|
| `mie.size_parameter(0.5, 0.55, 1.0)` returns a `float` | `mie.size_parameter(radius, 0.55, 1.0)` returns the type of your measured number; `radius` has `nominal` and `std_dev` |

See the [Python page](../../python/README.md) for the full text.

### JavaScript

The inputs count as independent here. The `stdDev` of the result holds no correlation term.

```js
import { load } from "@ricemath/mie";
const mie = await load();
// Plain call: a number in, a number out.
const plain = mie.f64.sizeParameter(0.5, 0.55, 1.33);
console.log(plain.toFixed(6));
// Measured call: same function, same argument order.
const r = mie.f64.sizeParameter({ value: 0.5, stdDev: 0.001 }, 0.55, { value: 1.33, stdDev: 0.01 });
console.log(r.value.toFixed(6), r.stdDev.toFixed(6));
// Linked inputs: combine the gradient with your own correlation.
const u = [0.001, 0, 0.01];
const rho = [[1, 0, 0.5], [0, 1, 0], [0.5, 0, 1]];
let variance = 0;
for (let i = 0; i < 3; i++) {
  for (let j = 0; j < 3; j++) variance += r.gradient[i] * r.gradient[j] * u[i] * u[j] * rho[i][j];
}
console.log(Math.sqrt(variance).toFixed(6));
```

```text
7.596942
7.596942 0.059106
0.066041
```

### Perl

The inputs count as independent here. The `std_dev` of the result holds no correlation term.

```perl
use Math::RiceMath::Mie qw(size_parameter);
my $r = size_parameter( { value => 0.5, std_dev => 0.01 }, 0.55, 1.33 );
printf "%.15g +- %.15g\n", $r->{value}, $r->{std_dev};
```

```text
7.59694223504441 +- 0.151938844700888
```

| Plain call | Uncertain call |
|---|---|
| `size_parameter( 0.5, 0.55, 1.33 )` returns a number | `size_parameter( { value => 0.5, std_dev => 0.01 }, 0.55, 1.33 )` returns a hash with `value`, `std_dev` and `gradient` |

### MATLAB

The inputs count as independent here. The `std_dev` of the result holds no correlation term.

```matlab
r = ricemath.mie.size_parameter(struct('value', 0.5, 'std_dev', 0.01), 0.55, 1);
fprintf('%.12g +- %.12g\n', r.value, r.std_dev);    % 5.71198664289 +- 0.114239732858
```

| Plain call | Uncertain call |
|---|---|
| `ricemath.mie.size_parameter(0.5, 0.55, 1)` returns a number | `ricemath.mie.size_parameter(struct('value', 0.5, 'std_dev', 0.01), 0.55, 1)` returns a struct with `value`, `std_dev`, `gradient` and `unavailable` |

### Java

Each method that has an uncertain form takes the same arguments as a measured number and has the same
name. See the [Java page](../../java/README.md).

### C# and .NET

| Plain call | Uncertain call |
|---|---|
| `Scattering.SizeParameter(0.5, 0.55, 1.0)` returns a `double` | `Scattering.SizeParameter(new Measured(0.5, 0.01), Measured.Exact(0.55), Measured.Exact(1.0))` returns a `MeasuredResult` with `Value`, `StdDev`, `Gradient`, `Warnings` and `IsAvailable` |

See the [C# page](../../csharp/README.md).

### Other languages

R, Ada, Fortran, COBOL and Excel have the same rule. See their pages in the list of languages below.
In Excel, the name ends with `_U` and each input is followed by its `std_dev`.

## A warning near a limit

If an input, plus or minus 2 standard deviations, leaves its range, you get the full result and a
warning that names the input. It is not a failure. A nominal value outside the range is an error, as
in the plain call. In Rust the warning is in the `warning` field:

```rust
use ricemath_mie::physical::size_parameter_u;
use ricemath_mie::uncertain::Measured;
let radius = Measured::new(0.5, 0.3).unwrap();
let u = size_parameter_u(radius, Measured::exact(0.55), Measured::exact(1.33)).unwrap();
println!("value = {:.6}, std_dev = {:.6}", u.value, u.std_dev);
if let Some(w) = u.warning {
    println!("warning: {w}");
}
```

```text
value = 7.596942, std_dev = 4.558165
warning: near_limit: radius
```

In Python the warning is a `NearLimitWarning`. In JavaScript, `warnings` holds the text and the same text
goes to `console.warn`. In Perl, `carp` writes it. In MATLAB, `warning` raises
`ricemath:mie:near_limit`. In Go, the result holds a warning with the input name.

Near a corner, the function gives the larger `+/-`. A corner is a place where the formula changes
but the result does not jump. The result has the near-limit warning, and its `std_dev` is not smaller
than the slope of any side gives.

## An output that is unavailable

Near a jump, the result changes by more than a small part of its `std_dev` when the formula changes.
No `+/-` is correct there, so that output is unavailable, and you get the reason. The other outputs of
the call are normal. If the function has one output, or no output is left, you get an error. You never
get a wrong `+/-`. To continue, move the input away from the jump, or reduce its `std_dev`. The table in
[the function reference](../pages/functions.md#numbers-with-an-uncertainty-rust) shows which functions can do this.

## Correlated inputs

When two inputs come from one instrument, they are not independent. Use the `Propagate` form of the
function (or the gradient of the result), and give your correlation matrix. The variance of the result
is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`. The examples for JavaScript, Perl and
MATLAB above show it by hand with the gradient.

## The method is first order

The `std_dev` comes from the first derivatives (the gradient) at the nominal point. It is exact when
the function is close to a straight line over a few standard deviations. If the `std_dev` of an input
is large, the result is only an estimate. The warning tells you when an input is near its limit.

## Related

- [Functions in this library](../pages/functions.md)
- [Choose a Mie scattering function](index.md)

## Release notes

See the [change log](https://github.com/ricemath/ricemath-mie/blob/main/CHANGELOG.md).

**Languages:** [Rust](https://github.com/ricemath/ricemath-mie/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-mie/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-mie/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-mie/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-mie/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-mie/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-mie/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-mie/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-mie/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-mie/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-mie/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-mie/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-mie/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-mie/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-mie/blob/main/cobol/README.md)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-mie/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
