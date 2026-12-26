import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/mie.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const wasm = process.env.RICEMATH_MIE_WASM;
assert.ok(wasm, "RICEMATH_MIE_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));

type Fn = (...args: unknown[]) => unknown;
const call = (module: object, name: string, args: unknown[]): unknown =>
  Reflect.apply(Reflect.get(module, name) as Fn, undefined, args);
const complexNames = new Set([
  "anomalous_diffraction_q_abs",
  "anomalous_diffraction_q_ext",
  "rayleigh_q_abs",
  "rayleigh_q_back",
  "rayleigh_q_ext",
  "rayleigh_q_ext_second_order",
  "rayleigh_q_sca",
]);
// The reference table lists the partial derivatives of each output at each input point.
const table = (
  await readFile(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8")
)
  .split("\n")
  .filter((line): boolean => line.length > 0 && !line.startsWith("#"))
  .map((line): string[] => line.split("\t"));

await test("Given the reference table, when the _U functions run, then value and std_dev agree with it", (): void => {
  const groups = new Map<string, { name: string; at: number[]; g: number[] }>();
  for (const [name, inputs, index, derivative] of table) {
    assert.ok(name && inputs && index && derivative);
    const key = `${name} ${inputs}`;
    const entry = groups.get(key) ?? { name, at: inputs.split(";").map(Number), g: [] };
    entry.g[Number(index)] = Number(derivative);
    groups.set(key, entry);
  }
  assert.ok(groups.size > 40);
  for (const [key, { name, at, g }] of groups) {
    const base = name.replace(/_(re|im)$/, "");
    const rel = base === "relative_index";
    const spread = at.map((v): number => 0.001 * (Math.abs(v) + 1));
    let plainArgs: unknown[];
    let uncertainArgs: unknown[];
    if (complexNames.has(base)) {
      plainArgs = [at[0], [[at[1], at[2]]]];
      uncertainArgs = [...plainArgs, spread[0], [[spread[1], spread[2]]]];
    } else if (rel) {
      plainArgs = [[[at[0], at[1]]], at[2]];
      uncertainArgs = [...plainArgs, [[spread[0], spread[1]]], spread[2]];
    } else {
      plainArgs = at;
      uncertainArgs = [...at, ...spread];
    }
    const rows = call(uncertain, `${base}_u`, uncertainArgs) as unknown[][];
    const row = rows[name.endsWith("_im") ? 1 : 0];
    assert.ok(row, key);
    const expected = Math.sqrt(
      g.reduce((sum, d, i): number => sum + (d * (spread[i] ?? 0)) ** 2, 0),
    );
    const [value, stdDev] = row as number[];
    assert.ok(typeof value === "number" && typeof stdDev === "number", key);
    assert.ok(
      Math.abs(stdDev - expected) <= 1e-6 * expected + 1e-12,
      `${key}: ${String(stdDev)} vs ${String(expected)}`,
    );
    const plain = call(functions, base, plainArgs);
    const plainValue = rel ? (plain as number[][])[0]?.[name.endsWith("_im") ? 1 : 0] : plain;
    assert.equal(Object.is(value, plainValue), true, `${key}: value bits`);
  }
});
await test("Given empty or zero deviations, when run, then std_dev is 0 and the note is empty", (): void => {
  const rows = uncertain.size_parameter_u(0.5, 0.55, 1.33, 0, 0, 0);
  assert.equal(rows.length, 1);
  const row = rows[0];
  assert.ok(row !== undefined);
  assert.equal(row[1], 0);
  assert.equal(row[2], "");
  assert.equal(row[0], functions.size_parameter(0.5, 0.55, 1.33));
});
await test("Given a negative deviation or a range edge, when run, then an error or a near_limit note appears", (): void => {
  assert.throws((): number[][] => uncertain.rayleigh_phase_u(0.3, -1), /std_dev/);
  const rows = uncertain.rayleigh_phase_u(0.99, 0.05);
  assert.match(String(rows[0]?.[2]), /near_limit/);
  assert.throws((): number[][] => uncertain.rayleigh_phase_u(5, 0.1), /#NUM!/);
});
