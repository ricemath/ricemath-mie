// Measured inputs in the JavaScript wrapper. Run: node --test wasm/tests/uncertain.mjs <module.wasm>
// The module path is the last argument, or the RICEMATH_MIE_WASM variable.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import * as wrapper from '../js/mie.js';

const path = process.env.RICEMATH_MIE_WASM ?? 'target/wasm/ricemath_mie_wasm.wasm';
const mie = await wrapper.load(await readFile(path));
const f = mie.f64;
const camel = (s) => s.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const bits = (x) => new BigUint64Array(new Float64Array([x]).buffer)[0];

// Scenario: Plain JavaScript calls remain unchanged.
test('plain calls and exact records give the same nominal bits', () => {
  assert.equal(typeof f.rayleighPhase(0.3), 'number');
  assert.equal(typeof f.rayleighQSca(0.1, 1.5), 'number');
  assert.equal(typeof f.rayleighQSca(0.1, { re: 1.5, im: 0.01 }), 'number');
  const cases = [
    ['rayleighQSca', [0.1, { re: 1.5, im: 0.01 }]],
    ['henyeyGreensteinPhase', [0.3, 0.2]],
    ['sizeParameter', [0.5, 0.55, 1.33]],
    ['anomalousDiffractionQExt', [20, { re: 1.05, im: 0.01 }]],
  ];
  for (const [name, args] of cases) {
    const plain = f[name](...args);
    const exact = f[name](...args.map((a, i) => (i === 0 ? { value: a, stdDev: 0 } : a)));
    assert.equal(bits(exact.value), bits(plain), name);
    assert.equal(exact.stdDev, 0, name);
  }
  assert.throws(() => f.rayleighPhase(5), wrapper.MieError);
  assert.throws(() => f.sizeParameter({}, 0.5, 1), wrapper.MieError);
});

// Scenario: JavaScript results match the uncertainty reference.
test('gradients match tests/data/uncertain_reference.tsv', async () => {
  const text = await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8');
  let rows = 0;
  for (const line of text.split('\n')) {
    if (!line || line.startsWith('#')) continue;
    const [name, inputs, index, derivative] = line.split('\t');
    const v = inputs.split(';').map(Number);
    const rec = (x) => ({ value: x, stdDev: 1e-9 });
    const base = name.replace(/_(re|im)$/, '');
    const part = name.endsWith('_im') ? 'im' : 're';
    const complexAt = ['anomalous_diffraction_q_abs', 'anomalous_diffraction_q_ext', 'rayleigh_q_abs', 'rayleigh_q_back',
      'rayleigh_q_ext', 'rayleigh_q_ext_second_order', 'rayleigh_q_sca'].includes(base) ? 1
      : base === 'relative_index' ? 0 : -1;
    const args = [];
    for (let i = 0; i < v.length; i++) {
      if (i === complexAt) { args.push({ re: rec(v[i]), im: rec(v[i + 1]) }); i++; } else args.push(rec(v[i]));
    }
    const r = f[camel(base)](...args);
    const out = base === 'relative_index' ? r[part] : r;
    const got = out.gradient[Number(index)];
    const want = Number(derivative);
    assert.ok(Math.abs(got - want) <= 1e-7 * Math.abs(want) + 1e-9, `${line}: got ${got}`);
    rows++;
  }
  assert.ok(rows > 100);
  const all = f.crossSection(2, 3);
  const exact = f.crossSection({ value: 2, stdDev: 0 }, 3);
  assert.equal(bits(exact.value), bits(all));
  assert.equal(exact.stdDev, 0);
});

// Scenario: JavaScript gradients support correlated inputs.
test('independent result uses the identity matrix; correlated sum follows the gradient', () => {
  const x = { value: 0.1, stdDev: 0.001 }, mre = { value: 1.5, stdDev: 0.02 };
  const r = f.rayleighQSca(x, { re: mre, im: 0.01 });
  const [g0, g1, g2] = r.gradient;
  const u = [0.001, 0.02, 0];
  const indep = Math.sqrt((g0 * u[0]) ** 2 + (g1 * u[1]) ** 2);
  assert.ok(Math.abs(r.stdDev - indep) <= 1e-12 * indep);
  assert.equal(g2 === 0, false, 'gradient of an exact input is still reported');
  // The raw export takes the optional correlation matrix after the deviations.
  const e = mie.exports;
  const run = (args) => {
    const p = e.rm_mie_wasm_args(args.length);
    new Float64Array(e.memory.buffer, p, args.length).set(args);
    let id = 0;
    const dec = new TextDecoder();
    for (; id < e.rm_mie_wasm_propagate_count(); id++) {
      const a = e.rm_mie_wasm_propagate_name(id);
      const b = new Uint8Array(e.memory.buffer, a, 40);
      if (dec.decode(b.subarray(0, b.indexOf(0))) === 'rayleigh_q_sca') break;
    }
    assert.equal(e.rm_mie_wasm_propagate(id), 0);
    return new Float64Array(new Float64Array(e.memory.buffer, e.rm_mie_wasm_result_ptr(), e.rm_mie_wasm_result_len()));
  };
  const values = [0.1, 1.5, 0.01], sd = [0.001, 0.02, 0];
  const ident = run([...values, ...sd, 1, 0, 0, 0, 1, 0, 0, 0, 1]);
  const none = run([...values, ...sd]);
  assert.deepEqual([...ident], [...none]);
  const rho = 0.6;
  const corr = run([...values, ...sd, 1, rho, 0, rho, 1, 0, 0, 0, 1]);
  let want = 0;
  const R = [[1, rho, 0], [rho, 1, 0], [0, 0, 1]];
  for (let i = 0; i < 3; i++) for (let j = 0; j < 3; j++) want += r.gradient[i] * r.gradient[j] * sd[i] * sd[j] * R[i][j];
  assert.ok(Math.abs(corr[1] - Math.sqrt(want)) <= 1e-12 * corr[1]);
});

// Scenario: JavaScript rejects invalid inputs.
test('invalid inputs are reported with their reason', () => {
  assert.throws(() => f.rayleighPhase({ value: 0.3, stdDev: -1 }), (e) => e instanceof wrapper.MieError && e.field === 'std_dev');
  assert.throws(() => f.rayleighPhase({ value: 0.3, stdDev: Infinity }), (e) => e.field === 'std_dev');
  assert.throws(() => f.rayleighPhase({ value: 0.3, stdDev: NaN }), (e) => e.field === 'std_dev');
  assert.throws(() => f.rayleighPhase({ value: 5, stdDev: 0.1 }), (e) => e.field === 'mu');
  assert.throws(() => f.rayleighPhase({ value: 0.3, std_dev: 0.1 }), /correlation/);
  assert.throws(() => f.rayleighPhase({ value: 0.3, stdDev: 'x' }), wrapper.MieError);
  assert.throws(() => mie.f32.rayleighPhase({ value: 0.3, stdDev: 0.1 }), wrapper.MieError);
});

// Scenario: JavaScript reports input limits.
test('near_limit is in warnings and in console.warn', () => {
  const seen = [];
  const original = console.warn;
  console.warn = (...a) => seen.push(a.join(' '));
  try {
    const r = f.henyeyGreensteinPhase({ value: 0.95, stdDev: 0.05 }, 0.3);
    assert.deepEqual(r.warnings, ['near_limit: g']);
    assert.deepEqual(seen, ['near_limit: g']);
    assert.ok(Number.isFinite(r.value) && r.stdDev > 0 && r.gradient.length === 2);
  } finally { console.warn = original; }
});

// Scenario: JavaScript reports unavailable outputs.
test('losing every output raises an error', () => {
  assert.throws(() => f.relativeIndex({ re: { value: 1.5, stdDev: 1e300 }, im: 0.1 }, 1.33),
    (e) => e instanceof wrapper.MieError && e.kindName === 'unavailable' && e.status === 8);
  const r = f.relativeIndex({ re: { value: 1.5, stdDev: 0.01 }, im: 0.1 }, 1.33);
  assert.deepEqual(r.unavailable, {});
  assert.equal(r.im.stdDev, 0);
});
