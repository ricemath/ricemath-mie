import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load } from '../js/mie.js';

const wasm = process.env.RICEMATH_MIE_WASM ?? 'target/wasm32-unknown-unknown/release/ricemath_mie_wasm.wasm';
const mie = await load(readFileSync(wasm));

test('Given rounded ratio inputs, when conversion loses bits, then it is refused', () => {
  assert.throws(() => mie.f64.sizeParameterRatio(9007199254740993n, 1n, 1n));
  assert.throws(() => mie.f64.sizeParameterRatio(1n, { num: 1n, den: 0n }, 1n));
});

test('Given exact ratio inputs, when evaluated, then the result keeps every bit', () => {
  assert.deepEqual(mie.f64.massExtinctionCoefficientRatio(9007199254740993n, 1n, 1n),
    { num: 27021597764222979n, den: 4n });
});
