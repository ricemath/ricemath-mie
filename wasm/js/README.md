# @ricemath/mie

JavaScript wrapper of the ricemath-mie WebAssembly module: Mie scattering by a homogeneous sphere.
The package contains the module (`mie.wasm`); the wrapper computes nothing itself.

```sh
npm install @ricemath/mie
```

Node 22 or later:

```js
import { load } from "@ricemath/mie";

// With no argument, load() reads the mie.wasm file of the package.
const mie = await load();
console.log(mie.version);

// Extinction efficiency of a water sphere, size parameter 5, refractive index 1.33 + 0i.
const q = mie.f64.qExt(5, { re: 1.33, im: 0 });
console.log(q);
```

In a browser, `load()` fetches `mie.wasm` from the URL of `mie.js`. You can also pass the bytes or a
compiled `WebAssembly.Module`: `load(bytes)`.

Full documentation of the functions, the error codes and the f32 interface: [docs/wasm.md](https://github.com/ricemath/ricemath-mie-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
