// Build and run as described in docs/wasm.md.
import { readFileSync } from 'node:fs';
import { load, Teos10Error } from './teos10.js';

const m = await load(readFileSync(process.argv[2]));
const print = (name, value, precision = 15) =>
  console.log(`${name}: ${value.toPrecision(precision)}`);
const sa = m.f64.saFromSp(35, 0);
print('sa_from_sp', sa);
print('rho_t', m.f64.rhoT(sa, 10, 1000));
const ct = m.f64.ctFromT(sa, 10, 1000);
print('ct_from_t', ct);
print('rho', m.f64.rho(sa, ct, 1000));
print('t_freezing', m.f64.tFreezing(sa, 1000));
print('n_squared', m.f64.nSquared(sa, 10, 0, sa, 5, 1000, 9.81));
print('rho_t_f32', m.f32.rhoT(sa, 10, 1000), 7);
const { n2, pMid } = m.f64.nSquaredProfile(
  [35, 35.1, 35.2], [10, 8, 6], [0, 500, 1000], 9.81,
);
for (const [i, value] of n2.entries()) print(`n2[${i}]`, value);
for (const [i, value] of pMid.entries()) print(`pMid[${i}]`, value);
try {
  m.f64.rhoT(-1, 10, 1000);
  throw new Error('expected invalid salinity to fail');
} catch (error) {
  if (!(error instanceof Teos10Error)) throw error;
  console.log(`error: code=${error.code} kind=${error.kind} kindName=${error.kindName} position=${error.position} field=${error.field}`);
}
