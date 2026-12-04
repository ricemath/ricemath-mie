import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/mie.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("all twenty requested custom functions exist", (): void => {
  for (const name of [
    "forward_amplitude", "back_amplitude", "q_ext_optical_theorem", "amplitude_s1", "amplitude_s2",
    "asymmetry", "q_pr", "q_back", "lidar_ratio", "q_ext", "q_sca", "q_abs",
    "single_scattering_albedo", "mean_q_ext", "mean_q_sca", "mean_q_abs",
    "anomalous_diffraction_q_ext", "anomalous_diffraction_q_abs", "mueller_s11", "mueller_s12",
  ]) assert.equal(typeof Reflect.get(functions, name), "function", name);
});
const results = process.env.RICEMATH_MIE_RESULTS;
assert.ok(results, "RICEMATH_MIE_RESULTS must name the native results file");
const wasm = process.env.RICEMATH_MIE_WASM;
assert.ok(wasm, "RICEMATH_MIE_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));
