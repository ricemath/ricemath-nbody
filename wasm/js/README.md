# @ricemath/nbody

Gravitational N-body functions of the Rust crate `ricemath-nbody`, compiled to one WebAssembly
module with a small JavaScript wrapper. The wrapper copies arguments and results; all computation
happens in the module.

```sh
npm install @ricemath/nbody
```

Node 22 or later (ES module):

```js
import { load } from "@ricemath/nbody";

const m = await load(); // no argument: loads the nbody.wasm file in this package
const mu = [1, 0.1];
const pos = [0, 0, 0, 1, 0, 0];
const vel = [0, 0, 0, 0, 1, 0];

console.log("energy", m.f64.energy(2, 0, mu, pos, vel));
console.log("version", m.version);
```

`load(bytes)` still accepts your own module bytes or a compiled `WebAssembly.Module`. In a
browser, `load()` fetches `nbody.wasm` next to `nbody.js`.

Functions, argument slots and error kinds:
[docs/wasm.md](https://github.com/ricemath/ricemath-nbody-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
