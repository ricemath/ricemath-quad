# @ricemath/quad

Numerical integration in JavaScript: the ricemath-quad Rust library compiled to WebAssembly.
The package contains the module (`quad.wasm`), a thin wrapper (`quad.js`) and its types
(`quad.d.ts`). The wrapper computes nothing; every result comes from the module.

```sh
npm install @ricemath/quad
```

Node 22 or later:

```js
import { load } from '@ricemath/quad';

const quad = await load(); // loads quad.wasm from the package
const f = x => 1 / (1 + x * x);
const r = quad.f64.qags(f, 0, 1);
console.log(r.value, r.abserr, r.status);
// load(bytes) also accepts your own module bytes or a WebAssembly.Module.
const single = quad.f32.tanhSinh(f, 0, 1);
console.log(single.value);
```

In a browser, `load()` fetches `quad.wasm` from the URL next to `quad.js`.

The full interface, the units of each value and the error codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-quad-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
