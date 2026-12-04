# Excel Office.js add-in

## Status

Nothing is published to AppSource or npm. The package in `excel/` is private.
The Office.js chain provides metadata, a shared runtime, and a local build;
the native Excel XLL chain follows separately.

The metadata advertises 44 functions. This checkout's wasm module exports
the 23 release 0.1 functions. Rows marked **pending core** below have an
Excel adapter but require a later core/wasm implementation before use.
They currently return `#VALUE!` for an unknown wasm function. The example uses
the available core functions.

## Functions

The namespace is `MIE`: enter `=MIE.Q_EXT(2,{1.5,0})`, for example.
All calculations use double precision (`f64`) only. There is no Excel `f32` mode.
Arguments appear in formula order in the table. Every numeric input must be finite.
Unless stated otherwise, quantities are dimensionless.

Common argument rules used in the table:

- `x`: size parameter in `[2^-20, 1e4]` for Mie series and counts.
  `x > 0` explicitly denotes a positive size parameter without that interval limit.
- `m`: one row with two cells `[re, im]`, both nonnegative, with modulus in `(0, 1000]`.
  It is the particle index relative to the medium. Positive imaginary part means absorption.
  `m_particle` has the same domain but is the particle's absolute index.
- `mu`: scattering cosine in `[-1, 1]`, not an angle in degrees or radians.
- `u`: uniform variate in `[0, 1]`; `g`: dimensionless mean scattering cosine.
- `radius` and vacuum `wavelength`: positive lengths in the same chosen unit.
  `n_medium`: positive real refractive index. Helpers do not impose the Mie interval on results.
- `q`, `q_ext`: nonnegative efficiencies; `c`: nonnegative area in squared length units.
  `density`: positive mass per cubic length unit.
- `xs`: nonempty range of size nodes in the Mie interval; `weights`: same number
  of nonnegative number weights. Ranges are flattened in row order.

Complex outputs spill into one row `[re, im]`. Coefficients spill into rows in
increasing order starting at `n = 1`, with four columns `[a.re, a.im, b.re, b.im]`.
Internal coefficients use `[c.re, c.im, d.re, d.im]`. Leave space for spilled results.
The Rust function column names the corresponding core function, including the
intended function for pending adapters.

| Excel name | Arguments (units and ranges as above) | Result | Rust function |
|---|---|---|---|
| `MIE.TERMS` | `x` | Integer term count | `terms` |
| `MIE.WORK_LEN` | `x` | Integer complex workspace count | `work_len` |
| `MIE.COEFFICIENTS` | `x, m` | Coefficient rows | `coefficients` |
| `MIE.INTERNAL_COEFFICIENTS` | `x, m` | Internal coefficient rows; pending core | `internal_coefficients` |
| `MIE.FORWARD_AMPLITUDE` | `x, m` | Complex amplitude; pending core | `forward_amplitude` |
| `MIE.BACK_AMPLITUDE` | `x, m` | Complex amplitude; pending core | `back_amplitude` |
| `MIE.Q_EXT_OPTICAL_THEOREM` | `x, m` | Efficiency; pending core | `q_ext_optical_theorem` |
| `MIE.AMPLITUDE_S1` | `x, m, mu` | Complex perpendicular amplitude | `amplitude_s1` |
| `MIE.AMPLITUDE_S2` | `x, m, mu` | Complex parallel amplitude | `amplitude_s2` |
| `MIE.ASYMMETRY` | `x, m` | Mean cosine | `asymmetry` |
| `MIE.Q_PR` | `x, m` | Radiation pressure efficiency | `q_pr` |
| `MIE.Q_BACK` | `x, m` | Backscattering efficiency | `q_back` |
| `MIE.LIDAR_RATIO` | `x, m` | Steradians; pending core | `lidar_ratio` |
| `MIE.Q_EXT` | `x, m` | Extinction efficiency | `q_ext` |
| `MIE.Q_SCA` | `x, m` | Scattering efficiency | `q_sca` |
| `MIE.Q_ABS` | `x, m` | Absorption efficiency | `q_abs` |
| `MIE.SINGLE_SCATTERING_ALBEDO` | `x, m` | Albedo in `[0, 1]`; pending core | `single_scattering_albedo` |
| `MIE.MEAN_Q_EXT` | `xs, weights, m` | Area weighted efficiency; pending core | `mean_q_ext` |
| `MIE.MEAN_Q_SCA` | `xs, weights, m` | Area weighted efficiency; pending core | `mean_q_sca` |
| `MIE.MEAN_Q_ABS` | `xs, weights, m` | Area weighted efficiency; pending core | `mean_q_abs` |
| `MIE.ANOMALOUS_DIFFRACTION_Q_EXT` | `x > 0, m` | Efficiency; pending core | `anomalous_diffraction_q_ext` |
| `MIE.ANOMALOUS_DIFFRACTION_Q_ABS` | `x > 0, m` | Efficiency; pending core | `anomalous_diffraction_q_abs` |
| `MIE.MUELLER_S11` | `x, m, mu` | Mueller intensity element | `mueller_s11` |
| `MIE.MUELLER_S12` | `x, m, mu` | Mueller intensity element | `mueller_s12` |
| `MIE.MUELLER_S33` | `x, m, mu` | Mueller intensity element | `mueller_s33` |
| `MIE.MUELLER_S34` | `x, m, mu` | Mueller intensity element | `mueller_s34` |
| `MIE.PHASE_FUNCTION` | `x, m, mu` | Phase density per steradian | `phase_function` |
| `MIE.LINEAR_POLARIZATION` | `x, m, mu` | Degree of linear polarization | `linear_polarization` |
| `MIE.HENYEY_GREENSTEIN_PHASE` | `g` finite, `mu` | Density per steradian; pending core | `henyey_greenstein_phase` |
| `MIE.HENYEY_GREENSTEIN_SAMPLE` | `g` finite, `u` | Cosine; pending core | `henyey_greenstein_sample` |
| `MIE.RAYLEIGH_PHASE` | `mu` | Density per steradian; pending core | `rayleigh_phase` |
| `MIE.RAYLEIGH_PHASE_SAMPLE` | `u` | Cosine; pending core | `rayleigh_phase_sample` |
| `MIE.SIZE_PARAMETER` | `radius, wavelength, n_medium` | Size parameter | `size_parameter` |
| `MIE.RELATIVE_INDEX` | `m_particle, n_medium` | Complex relative index | `relative_index` |
| `MIE.CROSS_SECTION` | `q, radius` | Squared length | `cross_section` |
| `MIE.RADIUS_FROM_SIZE_PARAMETER` | `x > 0, wavelength, n_medium` | Length; pending wasm | `radius_from_size_parameter` |
| `MIE.WAVELENGTH_FROM_SIZE_PARAMETER` | `x > 0, radius, n_medium` | Length; pending wasm | `wavelength_from_size_parameter` |
| `MIE.EFFICIENCY_FROM_CROSS_SECTION` | `c, radius` | Efficiency; pending wasm | `efficiency_from_cross_section` |
| `MIE.MASS_EXTINCTION_COEFFICIENT` | `q_ext, radius, density` | Squared length per mass; pending wasm | `mass_extinction_coefficient` |
| `MIE.RAYLEIGH_Q_SCA` | `x > 0, m` | Scattering efficiency | `rayleigh_q_sca` |
| `MIE.RAYLEIGH_Q_ABS` | `x > 0, m` | Absorption efficiency | `rayleigh_q_abs` |
| `MIE.RAYLEIGH_Q_EXT` | `x > 0, m` | Extinction efficiency | `rayleigh_q_ext` |
| `MIE.RAYLEIGH_Q_BACK` | `x > 0, m` | Backscattering efficiency; pending wasm | `rayleigh_q_back` |
| `MIE.RAYLEIGH_Q_EXT_SECOND_ORDER` | `x > 0, m` | Second order extinction efficiency; pending wasm | `rayleigh_q_ext_second_order` |

Rayleigh approximations require both `x` and `|m| x` much smaller than 1 for
physical use, even though larger positive inputs are accepted. The anomalous
diffraction adapters describe the large soft sphere approximation.
The phase function integrates to 1 over the sphere. It can be undefined at zero scattering.
Some generated parameter descriptions still give the Mie interval for Rayleigh inputs;
the positive-input rule above follows the Rust implementation.

## Errors

| Failure | Excel cell | Hover message |
|---|---|---|
| `invalid_input` (including malformed complex rows) | `#NUM!` | Field and reason |
| `no_value` (undefined or nonfinite result) | `#NUM!` | Reason, with field if supplied |
| Other `MieError` kinds, including `bad_call` | `#VALUE!` | Field and reason, or kind name when reason is empty |

The runtime makes a `CustomFunctions.Error` with the mapped code and message.
Hover over the cell error to read the detail; for example, an invalid `x` says
`x: must be finite and between 2^-20 and 1e4`.
The engine's error-code type also permits `#N/A`, but no current `MieError` maps to it.
Ordinary JavaScript exceptions and wasm traps pass through; the adapter only maps `MieError`.

## How it works

[`excel/src/functions.html`](../excel/src/functions.html) is the shared runtime page.
It loads Office.js and the built `register.js`. After `Office.onReady`, the runtime
fetches the adjacent `ricemath_mie_wasm.wasm`, calls the JavaScript wrapper's `load`,
sets the engine, installs the Excel error factory, and associates each function ID.

[`functions.json`](../excel/generated/functions.json) is generated from JSDoc
`@customfunction`, parameter, and return declarations by `excel/tools/addin.mjs`.
The manifest supplies namespace `MIE` and the page, script, and metadata URLs.
The build compiles erasable TypeScript, rewrites relative `.ts` imports to `.js`,
and copies metadata, the manifest, wrapper, and built wasm module.

The Rust bits live in `wasm/`, which exposes a plain numbered ABI over the core crate.
The wrapper copies results; the wasm layer owns work buffers. The add-in performs
no physics calculations of its own. See [the wasm document](wasm.md) for the ABI.
The physical conversion and extra Rayleigh helpers present in the core are also
not yet exported by this checkout's wasm module; their Excel adapters are pending
wasm integration.

## Build and sideload

**Owner steps** below are manual checks; the gate does not install tools, start
an HTTPS server, upload a manifest, or contact the online manifest validator.

1. Install `wasm32-unknown-unknown` and the host JavaScript tools shown below.
   From the repository root, run the gate to build and copy the wasm module to
   `target/wasm/ricemath_mie_wasm.wasm`.
2. Build the add-in with the tool binaries on `PATH`:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000` using a local
   certificate trusted by Excel. Keep its directory layout. Confirm that
   `/excel/src/functions.html`, `/excel/src/register.js`,
   `/excel/src/ricemath_mie_wasm.wasm`, and `/excel/generated/functions.json` load.
4. In an Excel host that supports custom functions and shared runtimes, use
   **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Availability of this command depends
   on the host and the owner's sideload policy.
5. Enter an example formula and inspect its result and error hover text.

The `https://localhost:3000/` URLs in the manifest are sideload placeholders,
not published service addresses. The page also loads the hosted Office.js script.
The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
is a separate owner check. The local manifest check is deliberately limited and
does not establish acceptance by Excel or AppSource.

## Lint and tests

Owner tool installation (outside the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select a different host tool prefix. The package has no
runtime npm dependency. The gate never runs `npm install`.

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps check
`functions.json` against JSDoc; run `tsc --strict --noEmit` for source and tests;
run typescript-eslint strict checks and `prettier --check excel`; check the
manifest locally; run every `excel/tests/*.test.ts` under Node over the wasm
module; and build `target/excel/dist`. Optional missing tools produce explicit
`SKIPPED` messages. A passing full gate exits 0 with final line `GATE GREEN`.

Every lint exception must use `// eslint-disable-next-line <rule> -- <reason>`.
Keep exceptions specific and justified. TypeScript must remain erasable.

For the document tests alone after building the wasm module:

```sh
RICEMATH_MIE_WASM="$PWD/target/wasm/ricemath_mie_wasm.wasm" \
  node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` checks the real example output line by line, reports the differing
document line, rejects changed output lines, checks exact source inclusion, and
checks every metadata ID and the required sections. These checks need no Excel.
The other Excel tests cover dispatch, fixture replay, metadata, and build assets.

## Example

[`excel/examples/example.ts`](../excel/examples/example.ts) accepts the wasm file
as its first argument. It prints five formulas from physical, efficiency,
asymmetry, Rayleigh, and phase modules, with 12 significant digits. Lengths in
the first formula are micrometres. The `{1.5,0}` literal denotes a two-cell row;
use a two-cell worksheet range if the locale uses other array separators.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_mie_wasm.wasm
```

The final row deliberately calls the dispatcher with a missing argument to show
the `#VALUE!` mapping. It is a diagnostic, not an Excel formula. The preceding
`#NUM!` row is a normal formula with an invalid argument. Node prints the cell
code followed by the message that Excel shows on hover.

<!-- expected output of excel/examples/example.ts -->

```text
Formula                                    | Value
=MIE.SIZE_PARAMETER(0.5,0.55,1)            | 5.71198664289
=MIE.Q_EXT(2,{1.5,0})                      | 1.79841816323
=MIE.ASYMMETRY(2,{1.5,0})                  | 0.625953146124
=MIE.RAYLEIGH_Q_SCA(0.01,{1.5,0})          | 2.30680507497e-9
=MIE.PHASE_FUNCTION(2,{1.5,0},0)           | 0.0268827922553
=MIE.TERMS(-1)                             | #NUM!: x: must be finite and between 2^-20 and 1e4
Dispatcher diagnostic: TERMS with no args  | #VALUE!: wrong argument count
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/mie.js";
import { call, engine, setEngine } from "../src/engine.ts";
import * as mie from "../src/functions.ts";

const path = process.argv[2];
if (!path)
  throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts <wasm>");
setEngine(await load(await readFile(path)));

function cell(formula: string, calculate: () => number): void {
  let value: string;
  try {
    value = calculate().toPrecision(12);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    value = error.message;
  }
  console.log(`${formula.padEnd(42)} | ${value}`);
}

console.log(`${"Formula".padEnd(42)} | Value`);
cell("=MIE.SIZE_PARAMETER(0.5,0.55,1)", (): number => mie.size_parameter(0.5, 0.55, 1));
cell("=MIE.Q_EXT(2,{1.5,0})", (): number => mie.q_ext(2, [[1.5, 0]]));
cell("=MIE.ASYMMETRY(2,{1.5,0})", (): number => mie.asymmetry(2, [[1.5, 0]]));
cell("=MIE.RAYLEIGH_Q_SCA(0.01,{1.5,0})", (): number => mie.rayleigh_q_sca(0.01, [[1.5, 0]]));
cell("=MIE.PHASE_FUNCTION(2,{1.5,0},0)", (): number => mie.phase_function(2, [[1.5, 0]], 0));
cell("=MIE.TERMS(-1)", (): number => mie.terms(-1));
// Exercise the real dispatcher's bad-call mapping without an Excel host.
cell("Dispatcher diagnostic: TERMS with no args", (): number =>
  call((): number => {
    engine().f64.call("terms", []);
    throw new Error("Expected the dispatcher to reject missing arguments");
  }),
);
```
