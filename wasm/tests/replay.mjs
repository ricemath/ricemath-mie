import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { createInterface } from 'node:readline';
import { load, MieError } from '../js/mie.js';

try {
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
  const m = await load(module), e = m.exports;
  const bytes = new ArrayBuffer(8), view = new DataView(bytes);
  const fromBits = text => { view.setBigUint64(0, BigInt(`0x${text}`), true); return view.getFloat64(0, true); };
  const bits = value => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
  const hex = values => Array.from(values, bits).join(',');
  function raw(precision, name, args) {
    const pointer = e.rm_mie_wasm_args(args.length);
    new Float64Array(e.memory.buffer, pointer, args.length).set(args);
    const id = m.functionNames.indexOf(name);
    assert(id >= 0, `unknown function ${name}`);
    const code = e[precision === 'f64' ? 'rm_mie_wasm_call' : 'rm_mie_wasm_call_f32'](id);
    const detail = new Uint8Array(e.memory.buffer, e.rm_mie_wasm_detail_ptr() + 48, 32);
    const field = new TextDecoder().decode(detail.subarray(0, detail.indexOf(0)));
    const result = new Float64Array(new Float64Array(e.memory.buffer, e.rm_mie_wasm_result_ptr(), e.rm_mie_wasm_result_len()));
    return { code, field, result };
  }
  let count = 0, end = null;
  const counts = { f64: 0, f32: 0 }, seen = new Set(), differences = [];
  for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
    if (line.startsWith('END ')) {
      assert.equal(end, null, 'duplicate END');
      assert.match(line, /^END \d+$/);
      end = Number(line.slice(4));
      continue;
    }
    assert.equal(end, null, 'row after END');
    const fields = line.split('\t');
    assert.equal(fields.length, 9, 'R column count');
    const [tag, precision, name, row, args, selection, code, expected, detail] = fields;
    assert.equal(tag, 'R');
    assert(Object.hasOwn(counts, precision), `unknown precision ${precision}`);
    count++; counts[precision]++; seen.add(name);
    try {
      const got = raw(precision, name, args.split(',').map(fromBits));
      assert.equal(got.code, Number(code), 'code');
      if (got.code === 0) {
        let result = got.result;
        if (name === 'coefficients') {
          const match = selection.match(/^(\d+):([ab])$/);
          assert(match, 'coefficient selection');
          const n = Number(match[1]), terms = result[0];
          assert(n >= 1 && n <= terms, 'coefficient order');
          assert.equal(result.length, 1 + 4 * terms, 'coefficient length');
          const offset = 1 + 2 * (n - 1 + (match[2] === 'b' ? terms : 0));
          result = [terms, result[offset], result[offset + 1]];
        }
        assert.equal(hex(result), expected, 'result bits');
      } else assert.equal(got.field || '-', detail, 'detail field');
    } catch (error) { differences.push(`${precision} ${name} ${row}: ${error.message}`); }
  }
  assert.equal(count, end, 'END count');
  assert.equal(count, 16075, 'total fixture rows');
  assert.deepEqual(counts, { f64: 8230, f32: 7845 }, 'precision counts');
  assert.equal(m.functionNames.length, 44, 'function count');
  for (const name of m.functionNames.slice(0, 23)) assert(seen.has(name), `no R line for ${name}`);
  if (differences.length) throw new Error(`${differences.length} fixture differences:\n${differences.slice(0, 20).join('\n')}`);
  let checks = 0;
  const x = 5.71198664289053, index = { re: 1.33, im: 0 };
  for (const precision of ['f64', 'f32']) {
    const f = m[precision];
    const cases = [
      ['forwardAmplitude', 'forward_amplitude', [x, index], [x, 1.33, 0]],
      ['backAmplitude', 'back_amplitude', [x, index], [x, 1.33, 0]],
      ['qExtOpticalTheorem', 'q_ext_optical_theorem', [x, index], [x, 1.33, 0]],
      ['lidarRatio', 'lidar_ratio', [x, index], [x, 1.33, 0]],
      ['singleScatteringAlbedo', 'single_scattering_albedo', [x, index], [x, 1.33, 0]],
      ['meanQExt', 'mean_q_ext', [[x], [1], index], [1.33, 0, 1, x, 1]],
      ['meanQSca', 'mean_q_sca', [[x], [1], index], [1.33, 0, 1, x, 1]],
      ['meanQAbs', 'mean_q_abs', [[x], [1], index], [1.33, 0, 1, x, 1]],
      ['anomalousDiffractionQExt', 'anomalous_diffraction_q_ext', [x, index], [x, 1.33, 0]],
      ['anomalousDiffractionQAbs', 'anomalous_diffraction_q_abs', [x, index], [x, 1.33, 0]],
      ['qExt', 'q_ext', [x, index], [x, 1.33, 0]],
      ['asymmetry', 'asymmetry', [x, index], [x, 1.33, 0]],
      ['amplitudeS1', 'amplitude_s1', [x, index, 1], [x, 1.33, 0, 1]],
      ['phaseFunction', 'phase_function', [x, index, -1], [x, 1.33, 0, -1]],
      ['relativeIndex', 'relative_index', [index, 1.33], [1.33, 0, 1.33]],
      ['sizeParameter', 'size_parameter', [0.5, 0.55, 1], [0.5, 0.55, 1]],
      ['terms', 'terms', [x], [x]],
      ['coefficients', 'coefficients', [x, index], [x, 1.33, 0]],
    ];
    for (const [member, name, inputs, args] of cases) {
      const value = f[member](...inputs);
      const flattened = name === 'coefficients' ? [value.terms, ...value.a.concat(value.b).flatMap(z => [z.re, z.im])]
        : typeof value === 'number' ? [value] : [value.re, value.im];
      assert.equal(hex(flattened), hex(f.call(name, args)), `${precision}.${member} versus call`);
      const exported = raw(precision, name, args);
      assert.equal(exported.code, 0, `${precision}.${member} export code`);
      assert.equal(hex(flattened), hex(exported.result), `${precision}.${member} versus exports`);
      checks++;
    }
  }
  for (const precision of ['f64', 'f32']) {
    const f = m[precision], value = f.internalCoefficients(2, { re: 1.5, im: 0.01 });
    const flattened = [value.terms, ...value.c.concat(value.d).flatMap(z => [z.re, z.im])];
    assert.equal(hex(flattened), hex(f.call('internal_coefficients', [2, 1.5, 0.01])));
    assert.equal(hex(flattened), hex(raw(precision, 'internal_coefficients', [2, 1.5, 0.01]).result));
    checks++;
  }
  assert.equal(m.f64.qAbs(2, 1.5), 0); checks++;
  for (const [invoke, code, field] of [[() => m.f64.qExt(2e4, 1.33), 257, 'x'], [() => m.f64.amplitudeS1(2, 1.5, 1.5), 769, 'mu']]) {
    assert.throws(invoke, error => error instanceof MieError && error.code === code && error.field === field); checks++;
  }
  // Given finite inputs whose result overflows, each precision must throw NoValue.
  for (const [precision, limit] of [['f64', Number.MAX_VALUE], ['f32', 3.4028234663852886e38]]) {
    const f = m[precision];
    for (const invoke of [
      () => f.sizeParameter(limit, 1, 1),
      () => f.crossSection(limit, limit),
      () => f.relativeIndex({ re: 1.5, im: 0 }, precision === 'f64' ? Number.MIN_VALUE : 2 ** -149),
      () => f.rayleighQSca(limit, 1.5),
    ]) {
      assert.throws(invoke, error => error instanceof MieError && error.status === 2
        && error.kindName === 'no_value');
      checks++;
    }
  }
  // Fresh oracle tuples are evaluated by the native core before transport checks.
  const fresh = execFileSync('cargo', ['run', '--offline', '--locked', '-j', '2', '--quiet',
    '-p', 'ricemath-mie-wasm', '--example', 'fixture_results', '--', '--sverif'],
    { encoding: 'utf8' }).trim().split('\n');
  assert.equal(fresh.pop(), 'END 10');
  const tuples = fresh.map(line => {
    const fields = line.split('\t');
    assert.equal(fields[2], 'q_ext');
    const args = fields[4].split(',').map(fromBits);
    assert.equal(hex(m.f64.call('q_ext', args)), fields[7], 'fresh wasm/core bits');
    checks++;
    return { args, expected: fields[7] };
  });
  const python = `import json, sys
import pyrmathmie as mie
rows = json.load(sys.stdin)
print(json.dumps([mie.q_ext(row['args'][0], complex(*row['args'][1:])) for row in rows]))
`;
  const values = JSON.parse(execFileSync('python3', ['-c', python], {
    input: JSON.stringify(tuples), encoding: 'utf8',
    env: { ...process.env, PYTHONPATH: 'python', PYTHONDONTWRITEBYTECODE: '1',
      RICEMATH_MIE_LIB: new URL('../../target/release/libricemath_mie_capi.so', import.meta.url).pathname },
  }));
  assert.equal(values.length, 10);
  for (const [i, value] of values.entries()) {
    assert.equal(bits(value), tuples[i].expected, 'fresh Python/C/core bits');
    checks++;
  }
  const manifest = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  assert.equal(m.version, manifest.match(/^version\s*=\s*"([^"]+)"/m)[1]); checks++;
  console.log(`wasm replay: ${count} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
  console.error(`wasm replay failed: ${error.stack ?? error}`);
  process.exitCode = 1;
}
