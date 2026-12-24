import { load } from "./mie.js";
import { readFile } from "node:fs/promises";
const mie = await load(await readFile("target/wasm/ricemath_mie_wasm.wasm"));
// Plain call: a number in, a number out.
const plain = mie.f64.sizeParameter(0.5, 0.55, 1.33);
console.log(plain.toFixed(6));
// Measured call: same function, same argument order.
const r = mie.f64.sizeParameter({ value: 0.5, stdDev: 0.001 }, 0.55, { value: 1.33, stdDev: 0.01 });
console.log(r.value.toFixed(6), r.stdDev.toFixed(6));
// Linked inputs: combine the gradient with your own correlation.
const u = [0.001, 0, 0.01];
const rho = [[1, 0, 0.5], [0, 1, 0], [0.5, 0, 1]];
let variance = 0;
for (let i = 0; i < 3; i++) {
  for (let j = 0; j < 3; j++) variance += r.gradient[i] * r.gradient[j] * u[i] * u[j] * rho[i][j];
}
console.log(Math.sqrt(variance).toFixed(6));
