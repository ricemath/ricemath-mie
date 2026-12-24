import { readFile } from 'node:fs/promises';
import * as w from '../js/mie.js';
const m = await w.load(await readFile(process.argv[2]));
const f = m.f64;
const t = (l, fn) => { try { console.log(l, JSON.stringify(fn())); } catch (e) { console.log(l, 'ERR', e.message); } };
for (const [g, s] of [[0.001, 0.0001], [0.0009, 0.0005], [0.0, 0.002], [0.001, 0.0]]) {
  for (const [u, su] of [[0.25, 0], [0.25, 0.05], [0.25, 1e-9]]) {
    t(`hgs g=${g}+-${s} u=${u}+-${su}`, () => f.henyeyGreensteinSample({ value: g, stdDev: s }, { value: u, stdDev: su }));
  }
}
t('huge', () => f.relativeIndex({ re: { value: 1.5, stdDev: 1e300 }, im: 0.1 }, 1.33));
t('huge2', () => f.crossSection({ value: 1, stdDev: 1e300 }, { value: 1, stdDev: 1e300 }));
