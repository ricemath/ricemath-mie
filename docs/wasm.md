# WebAssembly module and JavaScript wrapper
`wasm/` provides a plain C ABI with numbered calls for all 23 core functions in f64 and f32, without host imports or callbacks.
The module allocates its argument, result and work lists; each thread has one instance, and a panic traps.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call exports for all 23 functions | done |
| 2 | JavaScript wrapper wasm/js/ with types | done |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 4 | Document, Node example, README | planned |

## Module ABI
All addresses are u32 byte offsets into exported `memory`. Arguments and results use f64 slots,
including f32 calls: each argument is rounded to f32 before the core call and each result is widened exactly.
The module has these exports (besides memory and linker exports):

| Export | Input | Result |
|---|---|---|
| `rm_mie_wasm_args` | count: u32 | u32 address of count zeroed argument slots |
| `rm_mie_wasm_call` | function: u32 | i32 status, f64 arithmetic |
| `rm_mie_wasm_call_f32` | function: u32 | i32 status, f32 arithmetic |
| `rm_mie_wasm_result_ptr` | none | u32 address of result slots |
| `rm_mie_wasm_result_len` | none | u32 number of result slots |
| `rm_mie_wasm_detail_ptr` | none | u32 address of last call's detail |
| `rm_mie_wasm_function_count` | none | u32, 23 |
| `rm_mie_wasm_function_name` | function: u32 | u32 address of terminated UTF-8 name; 0 above 22 |
| `rm_mie_wasm_kind_name` | code: i32 | u32 address of terminated UTF-8 kind name |
| `rm_mie_wasm_version` | none | u32 address of terminated core version |
Call order: allocate arguments with `rm_mie_wasm_args`, write the returned slots, call either precision,
then read the result pointer and length on status 0, or the detail on failure. Recreate memory views after
calls that can allocate, because linear memory can grow. Read results before the next call; a failed call
empties results, and a successful call zeroes the entire detail. Names and version are static strings.
The detail is `rm_mie_error_detail` from the C ABI, 208 bytes, little-endian:
`code` i32 at 0, `set` u32 at 4, `expected` u64 at 8, `found` u64 at 16, `index` u64 at 24,
`expected_value` f64 at 32, `found_value` f64 at 40, `field` 32 bytes at 48, `reason` 128 bytes at 80.
The text arrays are zero-terminated UTF-8. Numeric validity bits and numeric fields are currently zero.
Status 0 means success. Core errors use `kind + 256 * (k + 1)`, where k is the zero-based position
of the named argument in the corresponding C export (complex m occupies one position); an error without
a matching argument uses kind alone. Kinds 1 to 5 are `invalid_input`, `no_value`, `null_pointer`,
`panic`, `unknown_error`. Wasm panics trap; this layer returns core errors or 100 (`bad_call`) for an
unknown function number or wrong argument count, with an explanation in `reason`.
See [the C ABI](c-api.md) for argument positions and input domains.
Complex results are `re, im`. All other results are one scalar, except coefficients:
`n_max`, a_1 through a_n_max as re/im pairs, then b_1 through b_n_max as re/im pairs (1 + 4 n_max slots).

| Number | Function | Arguments | Results |
|---|---|---|---|
| 0 | amplitude_s1 | x, m_re, m_im, mu | re, im |
| 1 | amplitude_s2 | x, m_re, m_im, mu | re, im |
| 2 | asymmetry | x, m_re, m_im | g |
| 3 | coefficients | x, m_re, m_im | n_max, a pairs, b pairs |
| 4 | cross_section | q, radius | cross section |
| 5 | linear_polarization | x, m_re, m_im, mu | polarization |
| 6 | mueller_s11 | x, m_re, m_im, mu | S11 |
| 7 | mueller_s12 | x, m_re, m_im, mu | S12 |
| 8 | mueller_s33 | x, m_re, m_im, mu | S33 |
| 9 | mueller_s34 | x, m_re, m_im, mu | S34 |
| 10 | phase_function | x, m_re, m_im, mu | phase function |
| 11 | q_abs | x, m_re, m_im | efficiency |
| 12 | q_back | x, m_re, m_im | efficiency |
| 13 | q_ext | x, m_re, m_im | efficiency |
| 14 | q_pr | x, m_re, m_im | efficiency |
| 15 | q_sca | x, m_re, m_im | efficiency |
| 16 | rayleigh_q_abs | x, m_re, m_im | efficiency |
| 17 | rayleigh_q_ext | x, m_re, m_im | efficiency |
| 18 | rayleigh_q_sca | x, m_re, m_im | efficiency |
| 19 | relative_index | m_re, m_im, n_medium | re, im |
| 20 | size_parameter | radius, wavelength, n_medium | size parameter |
| 21 | terms | x | n_max |
| 22 | work_len | x | work length |


## JavaScript wrapper

`wasm/js/mie.js` is an ES module for Node 22 and browsers, with declarations in `mie.d.ts`.
Its exports are `STATUS` (a frozen status-kind object), `MieError`, and async `load(source)`.
Give `load` an `ArrayBuffer`, typed array, or compiled `WebAssembly.Module`; it instantiates with
an empty import object and performs no network requests. The package does not include the `.wasm` file.
The returned object has exactly `version`, raw `exports`, frozen `functionNames`, `f64`, and `f32`.
Function numbers are discovered from the module's names.

Both precision objects have the following 24 members. `m` accepts a real number (imaginary part zero)
or `{ re, im }`. Each complex result is a new frozen `{ re, im }` object.

| Member | Arguments | Result |
|---|---|---|
| `call` | name, args (flat numbers in Module ABI order) | copied `Float64Array` |
| `terms` | x | number |
| `workLen` | x | number |
| `sizeParameter` | radius, wavelength, nMedium | number |
| `crossSection` | q, radius | number |
| `relativeIndex` | m, nMedium | complex |
| `rayleighQSca` | x, m | number |
| `rayleighQAbs` | x, m | number |
| `rayleighQExt` | x, m | number |
| `qExt` | x, m | number |
| `qSca` | x, m | number |
| `qAbs` | x, m | number |
| `asymmetry` | x, m | number |
| `qPr` | x, m | number |
| `qBack` | x, m | number |
| `amplitudeS1` | x, m, mu | complex |
| `amplitudeS2` | x, m, mu | complex |
| `muellerS11` | x, m, mu | number |
| `muellerS12` | x, m, mu | number |
| `muellerS33` | x, m, mu | number |
| `muellerS34` | x, m, mu | number |
| `phaseFunction` | x, m, mu | number |
| `linearPolarization` | x, m, mu | number |
| `coefficients` | x, m | `{ terms, a, b }`, arrays of `terms` complex objects |

`f32` rounds each float input to f32 and each result is an f32 value widened exactly to a JavaScript
number. `terms`, `workLen`, and coefficient counts are integer counts. The wrapper performs no physics
calculations. Returned copies remain valid across later calls and memory growth.

Failures throw `MieError`. Its `name` is `"MieError"`; `code` is the full returned code;
`status` is `code & 255` (100 for `BAD_CALL`); `kindName` is the module's kind text.
`position` is the zero-based C argument position, `(code >> 8) - 1`, or `null` when code is below 256.
`field` and `reason` are decoded UTF-8 detail strings (`field` is empty when absent).
The message is `kindName (code N)`, followed by nonempty field and reason texts separated by `: `.
An unknown `call` name throws code 100 before invoking a numbered function.

```js
import { load } from './wasm/js/mie.js';
// bytes is an ArrayBuffer or typed array supplied by the caller.
const mie = await load(bytes);
const q = mie.f64.qExt(2, { re: 1.5, im: 0 });
console.log(mie.version, q);
```

## Tests and proof of equal bits

After the C library checks, `tools/gate.sh` builds the release wasm module and runs
`wasm/tests/check-types.mjs`, `wasm/examples/fixture_results.rs`, and `wasm/tests/replay.mjs`.
The step skips with an explicit message when Node or `wasm32-unknown-unknown` is absent.
The native example checks every dispatcher result against a direct core call, including full error
details and the fixture error field. Oracle columns remain the responsibility of the core tests.
Each tab-separated line contains `R`, precision, function, file:line, comma-separated argument bits,
coefficient selection (`n:a` or `n:b`, otherwise `-`), code, result bits, and detail field (`-` if empty).
All bits use 16 hex digits of f64 slots; coefficient results contain the term count and selected re/im.
Errors have `-` results. The final line is `END 16075` (8230 f64 and 7845 f32 rows).
The replay checks empty module imports, every result bit or error code/field, all 23 function names,
and 20 wrapper checks. The type check compares source exports, declarations, and runtime members.
Success prints `types check: 3 exports, 8 declarations, 53 members match` and
`wasm replay: 16075 fixture rows with equal bits (f64 8230, f32 7845), 20 wrapper checks`.
