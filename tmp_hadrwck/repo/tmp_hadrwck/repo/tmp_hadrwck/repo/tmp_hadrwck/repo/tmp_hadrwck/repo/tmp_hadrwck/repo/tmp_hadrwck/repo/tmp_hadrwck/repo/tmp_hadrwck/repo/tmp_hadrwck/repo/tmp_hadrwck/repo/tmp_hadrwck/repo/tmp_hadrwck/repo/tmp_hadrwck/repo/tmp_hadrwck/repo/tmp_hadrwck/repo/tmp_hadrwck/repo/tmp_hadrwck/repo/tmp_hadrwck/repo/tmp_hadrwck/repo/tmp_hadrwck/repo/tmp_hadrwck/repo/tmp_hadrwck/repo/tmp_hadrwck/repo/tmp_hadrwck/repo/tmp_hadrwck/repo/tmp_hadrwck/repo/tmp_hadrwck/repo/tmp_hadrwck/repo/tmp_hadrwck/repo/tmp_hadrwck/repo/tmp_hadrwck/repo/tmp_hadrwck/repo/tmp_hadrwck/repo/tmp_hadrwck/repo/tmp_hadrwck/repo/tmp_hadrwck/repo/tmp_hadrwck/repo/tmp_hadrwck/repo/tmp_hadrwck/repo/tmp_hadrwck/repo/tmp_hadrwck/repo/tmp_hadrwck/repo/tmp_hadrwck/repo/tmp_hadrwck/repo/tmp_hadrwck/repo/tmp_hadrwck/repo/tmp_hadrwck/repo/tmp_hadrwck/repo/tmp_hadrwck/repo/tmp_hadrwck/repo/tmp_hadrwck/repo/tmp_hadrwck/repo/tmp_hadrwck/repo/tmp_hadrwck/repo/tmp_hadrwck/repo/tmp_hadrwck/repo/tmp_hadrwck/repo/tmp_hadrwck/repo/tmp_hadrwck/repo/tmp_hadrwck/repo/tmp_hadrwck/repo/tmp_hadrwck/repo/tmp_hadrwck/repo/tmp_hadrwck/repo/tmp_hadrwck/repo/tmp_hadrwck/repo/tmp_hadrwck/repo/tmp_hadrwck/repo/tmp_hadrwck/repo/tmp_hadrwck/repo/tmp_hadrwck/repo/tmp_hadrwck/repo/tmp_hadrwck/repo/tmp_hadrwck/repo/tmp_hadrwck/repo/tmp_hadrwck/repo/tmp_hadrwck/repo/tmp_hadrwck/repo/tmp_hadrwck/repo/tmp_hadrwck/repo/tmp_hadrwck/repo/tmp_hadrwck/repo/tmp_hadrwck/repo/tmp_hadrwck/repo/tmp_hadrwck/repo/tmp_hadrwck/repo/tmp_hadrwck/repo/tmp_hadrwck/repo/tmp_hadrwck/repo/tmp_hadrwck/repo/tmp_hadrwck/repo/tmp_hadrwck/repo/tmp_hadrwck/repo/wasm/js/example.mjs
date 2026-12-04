// Water droplet: lengths are in micrometres.
import { readFileSync } from 'node:fs';
import { load, MieError } from './mie.js';

const m = await load(readFileSync(process.argv[2]));
const x = m.f64.sizeParameter(0.5, 0.55, 1);
const mIndex = m.f64.relativeIndex({ re: 1.33, im: 0 }, 1);
const number = (value) => value.toPrecision(15);
console.log(`size_parameter = ${number(x)}`);
console.log(`relative_index = ${number(mIndex.re)} ${number(mIndex.im)}`);
console.log(`work_len = ${m.f64.workLen(x)}`);
const qExt = m.f64.qExt(x, mIndex);
console.log(`q_ext = ${number(qExt)}`);
console.log(`q_sca = ${number(m.f64.qSca(x, mIndex))}`);
console.log(`asymmetry = ${number(m.f64.asymmetry(x, mIndex))}`);
console.log(`cross_section = ${number(m.f64.crossSection(qExt, 0.5))}`);
for (const mu of [-1, 0, 1]) {
  console.log(`phase_function(${mu}) = ${number(m.f64.phaseFunction(x, mIndex, mu))}`);
}
const s1 = m.f64.amplitudeS1(x, mIndex, 1);
console.log(`amplitude_s1(1) = ${number(s1.re)} ${number(s1.im)}`);
const coefficients = m.f64.coefficients(x, mIndex);
console.log(`coefficients = ${coefficients.terms} ${number(coefficients.a[0].re)} ${number(coefficients.a[0].im)}`);
console.log(`q_ext_f32 = ${m.f32.qExt(x, mIndex).toPrecision(6)}`);
try {
  m.f64.qExt(2e4, mIndex);
  throw new Error('Expected an invalid size parameter error');
} catch (error) {
  if (!(error instanceof MieError)) throw error;
  console.log(`q_ext(2e4) = ${error.code} ${error.status} ${error.kindName} ${error.field}`);
}
