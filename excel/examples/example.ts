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
