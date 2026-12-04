import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/mie.js";
import { bits } from "./lib/fixtures.ts";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasm = process.env.RICEMATH_MIE_WASM;
assert.ok(wasm, "RICEMATH_MIE_WASM must name the wasm module");
const mie = await load(await readFile(wasm));
setEngine(mie);

const m1 = { re: 1.5, im: 0.01 };
const m2 = { re: 1.33, im: 0 };
const row = (z: { re: number; im: number }): number[][] => [[z.re, z.im]];
const mueller = ["mueller_s33", "mueller_s34", "phase_function", "linear_polarization"] as const;
const mueller_members = [
  "muellerS33",
  "muellerS34",
  "phaseFunction",
  "linearPolarization",
] as const;
const small = ["rayleigh_q_sca", "rayleigh_q_abs", "rayleigh_q_ext"] as const;

await test("mueller and phase functions equal the wrapper bit for bit", (): void => {
  for (const [i, name] of mueller.entries()) {
    const member = mueller_members[i] ?? "muellerS33";
    for (const [x, m, mu] of [
      [2, m1, 0.25],
      [0.7, m2, -0.6],
    ] as const)
      assert.equal(bits([functions[name](x, row(m), mu)]), bits([mie.f64[member](x, m, mu)]));
  }
  assert.throws((): number => functions.mueller_s33(2, row(m1), 2), /#NUM!.*mu/);
});
await test("sampling and Rayleigh phase functions equal the wrapper", (): void => {
  for (const [g, v] of [
    [0.5, 0.3],
    [-0.9, 0.6],
  ] as const) {
    assert.equal(
      bits([functions.henyey_greenstein_phase(g, v)]),
      bits([mie.f64.henyeyGreensteinPhase(g, v)]),
    );
    assert.equal(
      bits([functions.henyey_greenstein_sample(g, v)]),
      bits([mie.f64.henyeyGreensteinSample(g, v)]),
    );
  }
  for (const v of [0.1, -0.7]) {
    assert.equal(bits([functions.rayleigh_phase(v)]), bits([mie.f64.rayleighPhase(v)]));
    assert.equal(
      bits([functions.rayleigh_phase_sample(v + 0.8)]),
      bits([mie.f64.rayleighPhaseSample(v + 0.8)]),
    );
  }
  assert.throws((): number => functions.henyey_greenstein_sample(0, 1.1), /#NUM!.*u/);
});
await test("physical conversions equal the wrapper", (): void => {
  for (const [a, b, c] of [
    [0.5, 0.7, 1.33],
    [2, 1.5, 1],
  ] as const) {
    const f = mie.f64;
    assert.equal(bits([functions.size_parameter(a, b, c)]), bits([f.sizeParameter(a, b, c)]));
    assert.equal(
      bits(functions.relative_index(row({ re: a, im: 0 }), c).flat()),
      bits([f.relativeIndex(a, c).re, 0]),
    );
    assert.equal(bits([functions.cross_section(a, b)]), bits([f.crossSection(a, b)]));
    assert.equal(
      bits([functions.radius_from_size_parameter(a, b, c)]),
      bits([f.radiusFromSizeParameter(a, b, c)]),
    );
    assert.equal(
      bits([functions.wavelength_from_size_parameter(a, b, c)]),
      bits([f.wavelengthFromSizeParameter(a, b, c)]),
    );
    assert.equal(
      bits([functions.efficiency_from_cross_section(a, b)]),
      bits([f.efficiencyFromCrossSection(a, b)]),
    );
    assert.equal(
      bits([functions.mass_extinction_coefficient(a, b, c)]),
      bits([f.massExtinctionCoefficient(a, b, c)]),
    );
  }
  assert.throws((): number => functions.size_parameter(-1, 1, 1), /#NUM!.*radius/);
});
await test("Rayleigh efficiencies equal the wrapper", (): void => {
  const members = ["rayleighQSca", "rayleighQAbs", "rayleighQExt"] as const;
  for (const [x, m] of [
    [0.01, m1],
    [0.2, m2],
  ] as const) {
    for (const [i, name] of small.entries())
      assert.equal(
        bits([functions[name](x, row(m))]),
        bits([mie.f64[members[i] ?? "rayleighQSca"](x, m)]),
      );
    assert.equal(bits([functions.rayleigh_q_back(x, row(m))]), bits([mie.f64.rayleighQBack(x, m)]));
    assert.equal(
      bits([functions.rayleigh_q_ext_second_order(x, row(m))]),
      bits([mie.f64.rayleighQExtSecondOrder(x, m)]),
    );
  }
  assert.throws((): number => functions.rayleigh_q_back(-1, row(m1)), /#NUM!.*x/);
});
