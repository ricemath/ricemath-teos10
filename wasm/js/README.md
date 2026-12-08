# @ricemath/teos10

TEOS-10 seawater and ice thermodynamics in WebAssembly, from the Rust crate `ricemath-teos10`.
The package holds the module `teos10.wasm` and a thin JavaScript wrapper. Node 22 or later.

```sh
npm install @ricemath/teos10
```

```js
import { load } from "@ricemath/teos10";

// load() with no argument reads the teos10.wasm file of the package.
const teos10 = await load();
const sa = 35.16504; // absolute salinity, g/kg
const t = 10;        // in-situ temperature, deg C
const p = 1000;      // sea pressure, dbar
console.log(teos10.version);
console.log(teos10.f64.rhoT(sa, t, p)); // in-situ density, kg/m^3
```

`load(bytes)` also takes module bytes or a compiled `WebAssembly.Module`. A browser loads the
packaged file with `fetch`. The functions, the units and the errors are in
[docs/wasm.md](https://github.com/ricemath/ricemath-teos10-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
