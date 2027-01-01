import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/mie.js";
import { bits, numbers, results as parseResults, fixtures } from "./lib/fixtures.ts";
import type { ResultRow } from "./lib/fixtures.ts";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("all twenty requested custom functions exist", (): void => {
  for (const name of (
    "forward_amplitude back_amplitude q_ext_optical_theorem amplitude_s1 amplitude_s2 " +
    "asymmetry q_pr q_back lidar_ratio q_ext q_sca q_abs single_scattering_albedo " +
    "mean_q_ext mean_q_sca mean_q_abs anomalous_diffraction_q_ext anomalous_diffraction_q_abs " +
    "mueller_s11 mueller_s12"
  ).split(" "))
    assert.equal(typeof Reflect.get(functions, name), "function", name);
});
const results = process.env.RICEMATH_MIE_RESULTS;
assert.ok(results, "RICEMATH_MIE_RESULTS must name the native results file");
const wasm = process.env.RICEMATH_MIE_WASM;
assert.ok(wasm, "RICEMATH_MIE_WASM must name the wasm module");
const mie = await load(await readFile(wasm));
setEngine(mie);

// Functions whose arguments are all plain numbers, in the order of the replayed line.
const plain = new Set(
  (
    "size_parameter cross_section radius_from_size_parameter wavelength_from_size_parameter " +
    "efficiency_from_cross_section mass_extinction_coefficient henyey_greenstein_phase " +
    "henyey_greenstein_sample rayleigh_phase rayleigh_phase_sample"
  ).split(" "),
);

function invoke(row: ResultRow): number[] {
  const a = row.args;
  const fn: unknown = Reflect.get(functions, row.name);
  assert.equal(typeof fn, "function");
  let args: unknown[] = [a[0], [[a[1], a[2]]], a[3]];
  if (row.name.startsWith("mean_")) {
    const n = a[2];
    assert.ok(n !== undefined);
    args = [a.slice(3, 3 + n).map((v): number[] => [v]), [a.slice(3 + n)], [[a[0], a[1]]]];
  } else if (row.name === "relative_index") args = [[[a[0], a[1]]], a[2]];
  else if (plain.has(row.name)) args = a;
  else if (row.name === "terms" || row.name === "work_len") args = [a[0]];
  const value: unknown = Reflect.apply(fn as (...args: unknown[]) => unknown, undefined, args);
  if (typeof value === "number") return [value];
  const matrix = value as number[][];
  if (row.name === "coefficients") {
    const [order, part] = row.selection.split(":");
    const selected = matrix[Number(order) - 1];
    assert.ok(selected);
    return [matrix.length, ...selected.slice(part === "a" ? 0 : 2, part === "a" ? 2 : 4)];
  }
  if (row.name === "internal_coefficients") {
    return [
      matrix.length,
      ...matrix.flatMap((r): number[] => r.slice(0, 2)),
      ...matrix.flatMap((r): number[] => r.slice(2)),
    ];
  }
  return matrix.flat();
}
await test("every bound f64 R line preserves bits or mapped Excel errors", async (): Promise<void> => {
  const native = resolve("target/debug/examples/fixture_results");
  const extra = execFileSync(native, ["--excel"], {
    encoding: "utf8",
    maxBuffer: 16 * 1024 * 1024,
  });
  const rows = [...parseResults(await readFile(results, "utf8")), ...parseResults(extra)];
  const unbound = new Map<string, number>();
  let replayed = 0;
  for (const row of rows) {
    if (typeof Reflect.get(functions, row.name) !== "function") {
      unbound.set(row.name, (unbound.get(row.name) ?? 0) + 1);
      continue;
    }
    if (row.code === 0) assert.equal(bits(invoke(row)), row.expected, `${row.name} ${row.at}`);
    else
      assert.throws(
        (): number[] => invoke(row),
        (e: unknown): boolean =>
          e instanceof Error &&
          e.message.startsWith((row.code & 255) <= 2 ? "#NUM!" : "#VALUE!") &&
          (row.detail === "-" || e.message.includes(row.detail)),
        `${row.name} ${row.at}`,
      );
    replayed++;
  }
  assert.deepEqual([...unbound], [], "R lines of members without a custom function");
  assert.equal(replayed, 9562);
  console.log(
    `Excel replay: ${String(replayed)} bound f64 rows; unbound ${JSON.stringify([...unbound])}`,
  );
});
await test("every f64 wrapper member has one custom function", (): void => {
  // Excel cells carry numbers, not BigInt ratios; precision forms use the existing worksheet functions.
  const numberForms = Object.keys(mie.f64).filter((member): boolean => {
    const base = member.replace(/(?:F32|Ratio)$/, "");
    return base !== member && typeof Reflect.get(mie.f64, base) === "function";
  });
  assert.equal(numberForms.length, 88);
  const members = Object.keys(mie.f64).filter(
    (member): boolean => member !== "call" && !numberForms.includes(member),
  );
  assert.equal(members.length, 44);
  for (const member of members) {
    const name = member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`);
    assert.equal(
      typeof Reflect.get(functions, name),
      "function",
      `no custom function for ${member}`,
    );
  }
});
await test("fixture reader covers all eighteen tables and absent hex fields", (): void => {
  const tables = fixtures();
  assert.equal(tables.size, 18);
  assert.equal(tables.get("values.tsv")?.length, 8231);
  assert.equal(tables.get("values_f32.tsv")?.length, 7846);
  assert.equal(tables.get("anomalous_diffraction.tsv")?.length, 160);
  assert.equal(tables.get("anomalous_diffraction_f32.tsv")?.length, 160);
  assert.deepEqual(numbers("-"), []);
  assert.throws((): number[] => numbers("garbage"));
  assert.throws((): ResultRow[] => parseResults("END 1"));
});
await test("range validation and undefined ratios map to Excel errors", (): void => {
  assert.throws((): number => functions.mean_q_ext([], [[1]], [[1.5, 0]]), /#NUM!.*xs/);
  assert.throws((): number => functions.mean_q_sca([[1]], [[0]], [[1.5, 0]]), /#NUM!/);
  assert.throws((): number => functions.mean_q_abs([[1]], [], [[1.5, 0]]), /#NUM!.*weights/);
  assert.throws((): number[][] => functions.amplitude_s1(2, [[1.5, 0]], 2), /#NUM!.*mu/);
  assert.throws((): number => functions.lidar_ratio(2, [[1, 0]]), /#NUM!/);
  assert.throws((): number => functions.single_scattering_albedo(2, [[1, 0]]), /#NUM!/);
});

await test("mean efficiencies flatten rectangular ranges row by row", (): void => {
  const xs = [
    [0.1, 0.5],
    [1, 2],
  ];
  const weights = [
    [1, 2],
    [3, 4],
  ];
  const m = [[1.5, 0.01]];
  for (const [custom, wrapper] of [
    ["mean_q_ext", "meanQExt"],
    ["mean_q_sca", "meanQSca"],
    ["mean_q_abs", "meanQAbs"],
  ] as const) {
    const customFunction = functions[custom];
    const expected = bits([mie.f64[wrapper](xs.flat(), weights.flat(), { re: 1.5, im: 0.01 })]);
    assert.equal(bits([customFunction(xs, weights, m)]), expected);
    assert.equal(
      bits([
        customFunction(
          [xs.flat()],
          weights.flat().map((v): number[] => [v]),
          m,
        ),
      ]),
      expected,
    );
    assert.throws((): number => customFunction(xs, [[1]], m), /#NUM!.*weights/);
    assert.throws(
      (): number =>
        customFunction(
          xs,
          [
            [1, -1],
            [3, 4],
          ],
          m,
        ),
      /#NUM!.*weights/,
    );
  }
});
