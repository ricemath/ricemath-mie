# @ricemath/mie

This package calculates Mie scattering by a homogeneous sphere: efficiencies, amplitudes, phase function and related values.
Every number comes from the packaged `mie.wasm` file. The JavaScript code only moves values in and out of the module.

## Install

```sh
npm install @ricemath/mie
```

The package needs Node 22 or later. It is an ES module only.

## Example (Node)

```js
import { load } from "@ricemath/mie";

const mie = await load();
const m = { re: 1.33, im: 0 }; // water in air
console.log(mie.f64.qExt(5, m).toFixed(6)); // > 3.591033
console.log(mie.f64.asymmetry(5, m).toFixed(6)); // > 0.845340
console.log(mie.f64.sizeParameter(0.5, 0.55, 1).toFixed(6)); // > 5.711987
```

## Example (browser)

With no argument, `load()` fetches `mie.wasm` from the URL of `mie.js`. Keep the two files in the same folder.
A bundler can move the `.wasm` file. In that case, give the bytes to `load()`:

```js
import { load } from "@ricemath/mie";

const bytes = await (await fetch("/assets/mie.wasm")).arrayBuffer();
const mie = await load(bytes);
```

You can also give a compiled `WebAssembly.Module` to `load()`.

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
The objects `f64` and `f32` have the same functions. The argument `x` is the size parameter. The argument `m` is a number or `{ re, im }`.

| Function | Result |
|---|---|
| `qExt`, `qSca`, `qAbs` | Extinction, scattering and absorption efficiency. |
| `asymmetry`, `qPr`, `qBack` | Asymmetry parameter, radiation pressure and backscatter efficiency. |
| `amplitudeS1`, `amplitudeS2` | Complex amplitudes at the scattering cosine `mu`. |
| `muellerS11`, `muellerS12`, `muellerS33`, `muellerS34` | Mueller matrix elements at `mu`. |
| `phaseFunction`, `linearPolarization` | Phase function and linear polarization at `mu`. |
| `rayleighQSca`, `rayleighQAbs`, `rayleighQExt` | Rayleigh limit efficiencies for small spheres. |
| `coefficients` | The series coefficients `{ terms, a, b }`. |
| `terms`, `workLen` | Number of series terms and work length for `x`. |
| `sizeParameter`, `relativeIndex`, `crossSection` | Helpers for size parameter, relative index and cross section. |
| `call` | Call a function by name with a flat list of numbers. |

## Errors

A failed call throws `MieError`. The error has these fields:

- `code`: the full code that the module returned.
- `status`: `code & 255`. The values are in `STATUS`: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `UNKNOWN_ERROR` 5, `BAD_CALL` 100.
- `kindName`: the text of the kind.
- `position`: the zero-based argument position, or `null`.
- `field` and `reason`: detail texts. `field` is empty when absent.

An unknown name in `call` gives code 100. A Rust panic is a `WebAssembly.RuntimeError`.

## Numbers and accuracy

All numbers are JavaScript numbers. The `f64` object uses double precision. The `f32` object rounds each input to single precision and widens each result.
The package has no unit. Use one length unit for radius and wavelength. A cross section has that unit squared.
Mie series functions need finite `x` from 2^-20 to 1e4. Both parts of `m` must be finite and at least 0, with `0 < |m| <= 1000`.
The scattering cosine `mu` must be in `[-1, 1]`. Rayleigh functions apply only to small spheres.
The module gives the same bits on every platform.

## Documentation

Full documentation: https://github.com/ricemath/ricemath-mie/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
