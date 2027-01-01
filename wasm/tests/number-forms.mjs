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

// The expected values come from the registry's examples, not new fixture constants.
const { examples } = await import('./number-examples.mjs');
const registry = readFileSync('docs/number-forms.tsv', 'utf8').trimEnd().split('\n').slice(1)
  .map((line) => line.split('\t'));
const page = readFileSync('wasm/js/README.md', 'utf8');
const declarations = readFileSync('wasm/js/number-forms.d.ts', 'utf8');

// Convert decimal example text independently of the implementation's binary rounding.
function asRatio(value) {
  const [coefficient, exp = '0'] = String(value).toLowerCase().split('e');
  const digits = coefficient.replace('.', '');
  const scale = (coefficient.split('.')[1]?.length ?? 0) - Number(exp);
  const num = BigInt(digits) * (scale < 0 ? 10n ** BigInt(-scale) : 1n);
  const den = scale > 0 ? 10n ** BigInt(scale) : 1n;
  return den === 1n ? num : { num, den };
}

function mapNumbers(value, convert) {
  if (typeof value === 'number') return convert(value);
  if (Array.isArray(value)) return value.map((v) => mapNumbers(v, convert));
  return { re: convert(value.re), im: convert(value.im) };
}

function pair(value) {
  return typeof value === 'bigint' ? { num: value, den: 1n } : value;
}

function exactExpected(args) {
  const [q, r, d] = args.map(pair);
  let num = 3n * q.num * r.den * d.den;
  let den = 4n * q.den * r.num * d.num;
  let a = num, b = den;
  while (b) { const rest = a % b; a = b; b = rest; }
  num /= a; den /= a;
  return { num, den };
}

test('Given every registry form, when coverage runs, then a binding or page reason exists', () => {
  for (const [, fn, , f32, , ratio] of registry) {
    const name = fn.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
    for (const [suffix, status] of [['F32', f32], ['Ratio', ratio]]) {
      if (status === '-') {
        assert.equal(mie.f64[name + suffix], undefined, `${fn}: absent form`);
        continue;
      }
      if (typeof mie.f64[name + suffix] !== 'function') {
        assert.ok(page.includes(`\`${name}${suffix}\``), `${fn}: missing binding and explanation`);
      } else {
        assert.ok(examples.some((entry) => entry.function === fn), `${fn}: no example`);
        assert.ok(declarations.includes(`  ${name}${suffix}(`), `${fn}: no declaration`);
      }
    }
  }
  assert.equal(examples.length, mie.functionNames.length);
});

for (const { name, args, exact } of examples) {
  test(`Given ${name}'s example, when F32 runs, then it matches the single precision binding`, () => {
    const roundedArgs = args.map((v) => mapNumbers(v, Math.fround));
    for (const precision of ['f64', 'f32']) {
      assert.deepEqual(mie[precision][name + 'F32'](...args), mie.f32[name](...roundedArgs));
    }
    const overflow = structuredClone(args);
    overflow[0] = mapNumbers(overflow[0], () => 2 ** 128);
    assert.throws(() => mie.f64[name + 'F32'](...overflow), /f32 range/);
  });
  test(`Given ${name}'s example, when Ratio runs, then it matches the plain or exact result`, () => {
    const ratios = args.map((v) => mapNumbers(v, asRatio));
    const expected = exact ? exactExpected(ratios) : mie.f64[name](...args);
    for (const precision of ['f64', 'f32']) {
      assert.deepEqual(mie[precision][name + 'Ratio'](...ratios), expected);
    }
    const invalid = structuredClone(ratios);
    invalid[0] = mapNumbers(args[0], () => ({ num: 1n, den: 0n }));
    assert.throws(() => mie.f64[name + 'Ratio'](...invalid), /denominator/);
    invalid[0] = mapNumbers(args[0], () => 1n << 63n);
    assert.throws(() => mie.f64[name + 'Ratio'](...invalid), /64-bit/);
    if (!exact) {
      invalid[0] = mapNumbers(args[0], () => 9007199254740993n);
      assert.throws(() => mie.f64[name + 'Ratio'](...invalid), /represented exactly/);
    }
  });
}

test('Given ratio boundaries and mixed inputs, when evaluated, then normalization and validation agree', () => {
  const fn = mie.f64.massExtinctionCoefficientRatio;
  assert.deepEqual(fn(0n, 1n, 1n), { num: 0n, den: 1n });
  assert.deepEqual(fn({ num: -2n, den: -3n }, 1n, 1n), { num: 1n, den: 2n });
  assert.throws(() => fn(-1n, 1n, 1n));
  assert.throws(() => fn(1n, 0n, 1n));
  assert.throws(() => fn(1n, 1n, -1n));
  for (const invalid of [1, null, {}, { num: 1n, den: 2 }, -(1n << 63n) - 1n]) {
    assert.throws(() => fn(invalid, 1n, 1n));
  }
  assert.throws(() => fn(1n));
  const ratio = mie.f64.relativeIndexRatio({ re: { num: 3n, den: 2n }, im: 0n }, 1n);
  assert.deepEqual(ratio, { re: 1.5, im: 0 });
});

test('Given a nonbinary ratio, when rounded, then one rounding avoids division of rounded parts', () => {
  const ratio = mie.f64.relativeIndexRatio;
  assert.deepEqual(ratio({ num: 1n << 53n, den: (1n << 53n) + 1n }, 1n),
    { re: 1 - 2 ** -53, im: 0 });
  assert.deepEqual(ratio({ num: (1n << 53n) + 1n, den: 1n << 53n }, 1n),
    { re: 1, im: 0 });
});
