import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as wrapper from '../js/mie.js';

try {
  const source = await readFile(new URL('../js/mie.js', import.meta.url), 'utf8');
  const formTypes = await readFile(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
  const types = await readFile(new URL('../js/mie.d.ts', import.meta.url), 'utf8');
  assert(!/^export\s+(?:\{|default\b)/m.test(source), 'unsupported JS export syntax');
  const exports = [...source.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(x => x[1]);
  const declarations = [...types.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  const values = declarations.filter(x => !['interface', 'type'].includes(x[1])).map(x => x[2]);
  const equal = (a, b, label) => assert.deepEqual([...a].sort(), [...b].sort(), label);
  equal(exports, Object.keys(wrapper), 'JS source exports versus runtime');
  equal(exports, values, 'JS exports versus value declarations');
  const m = await wrapper.load(await readFile(process.argv[2]));
  function members(name) {
    const body = types.match(new RegExp(`^export interface ${name}(?: extends NumberForms)? \\{([\\s\\S]*?)^\\}`, 'm'));
    assert(body, `missing interface ${name}`);
    const text = body[1] + (name === 'Functions' ? formTypes.split('export interface NumberForms {')[1] : '');
    return [...new Set([...text.matchAll(/^\s*([A-Za-z_$][\w$]*)\s*[:(]/gm)].map(x => x[1]))];
  }
  for (const precision of ['f64', 'f32']) equal(members('Functions'), Object.keys(m[precision]), `Functions versus ${precision}`);
  equal(members('Mie'), Object.keys(m), 'Mie interface versus runtime');
  const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
  assert(!Object.hasOwn(pkg, 'private'), 'package is publishable (no "private" key)');
  assert.equal(pkg.name, '@ricemath/mie', 'package name');
  assert.equal(pkg.type, 'module', 'package type');
  assert(!Object.hasOwn(pkg, 'dependencies'), 'package must have no dependencies');
  console.log(`types check: ${exports.length} exports, ${declarations.length} declarations, ${members('Functions').length * 2 + members('Mie').length} members match`);
} catch (error) {
  console.error(`types check failed: ${error.stack ?? error}`);
  process.exitCode = 1;
}
