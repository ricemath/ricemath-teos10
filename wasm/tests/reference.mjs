// Compare the WebAssembly wrappers of the functions of the 2026-12-22 expansion with the reference
// files of tests/data/ (read in place) at the tolerance of the Rust tests: |y - o| <= k * eps * scale.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, Teos10Error } from '../js/teos10.js';

const camel = name => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const files = {
  'ct_props2.tsv': ['alpha_on_beta'],
  'ct_props3.tsv': ['ct_maxdensity', 'dynamic_enthalpy', 'sa_from_rho', 'specvol_anom_standard'],
  'freezing_air.tsv': ['ct_freezing_air', 't_freezing_air'],
  'freezing2.tsv': ['latentheat_melting', 'sa_freezing_from_t', 't_freezing_dp', 't_freezing_dsa'],
  'freezing3.tsv': ['ct_freezing_first_derivatives', 'pot_enthalpy_ice_freezing', 'pressure_freezing_ct', 'sa_freezing_from_ct'],
  'melting.tsv': ['melting_ice_equilibrium_sa_ct_ratio', 'melting_ice_into_seawater', 'melting_ice_sa_ct_ratio'],
  'turner.tsv': ['stability_ratio', 'turner_angle'],
};
const kinds = { InvalidInput: 'invalid_input', NoValue: 'no_value' };

try {
  const module = await WebAssembly.compile(readFileSync(process.argv[2]));
  const m = await load(module);
  const f = m.f64;
  const count = {};
  const wrong = [];
  const seen = new Map();
  for (const [file, names] of Object.entries(files)) {
    const lines = readFileSync(new URL(`../../tests/data/${file}`, import.meta.url), 'utf8')
      .split('\n').filter(l => l && !l.startsWith('#'));
    const header = lines[0].split('\t');
    const col = Object.fromEntries(header.map((h, i) => [h, i]));
    const first = header[1] === 'variant' ? 2 : 1;
    const argCount = header.indexOf('error') - first;
    for (const line of lines.slice(1)) {
      const c = line.split('\t');
      const name = c[0];
      if (!names.includes(name)) continue;
      const args = c.slice(first, first + argCount).filter(v => v !== '-').map(Number);
      const key = `${name}\t${args.join(',')}`;
      const occurrence = seen.get(key) ?? 0;
      seen.set(key, occurrence + 1);
      const error = c[col.error];
      const run = () => f[camel(name)](...args);
      count[name] = (count[name] ?? 0) + 1;
      if (error !== '-') {
        const [kind, field] = error.split(':');
        try { run(); wrong.push(`${line}: no error`); } catch (e) {
          const ok = e instanceof Teos10Error && e.kindName === kinds[kind] && (field === undefined || e.field === field);
          if (!ok) wrong.push(`${line}: got ${e.message}`);
        }
        continue;
      }
      let y;
      try { y = run(); } catch (e) { wrong.push(`${line}: ${e.message}`); continue; }
      if (Array.isArray(y)) y = y[c[col.variant] === 'ct' ? 1 : c[col.variant] === 'sa' ? 0 : occurrence % y.length];
      const bound = Number(c[col.k]) * Number.EPSILON * Number(c[col.scale]);
      if (!(Math.abs(y - Number(c[col.o])) <= bound)) wrong.push(`${line}: got ${y}, bound ${bound}`);
    }
  }
  assert.deepEqual(wrong.slice(0, 5), [], `${wrong.length} rows differ`);
  for (const name of Object.values(files).flat()) assert((count[name] ?? 0) >= 5, `${name}: too few rows`);
  // turner_profile: each pair equals the single-pair functions; two invalid inputs.
  const sa = [35, 35.1, 35.2], ct = [10, 9.5, 8], p = [0, 100, 200];
  const t = f.turnerProfile(sa, ct, p);
  for (let i = 0; i < 2; i++) {
    assert.equal(t.tu[i], f.turnerAngle(sa[i], ct[i], p[i], sa[i + 1], ct[i + 1], p[i + 1]));
    assert.equal(t.rsubrho[i], f.stabilityRatio(sa[i], ct[i], p[i], sa[i + 1], ct[i + 1], p[i + 1]));
    assert.equal(t.pMid[i], (p[i] + p[i + 1]) / 2);
  }
  assert.throws(() => f.turnerProfile([35], [10], [0]), e => e instanceof Teos10Error && e.kindName === 'invalid_input');
  assert.throws(() => f.turnerProfile([35, 35.1], [10, 9], [0]), e => e instanceof Teos10Error && e.kindName === 'bad_call');
  console.log(`wasm reference: ${Object.values(count).reduce((a, b) => a + b, 0)} rows of ${Object.keys(count).length} functions, turner_profile`);
} catch (error) {
  console.error(`wasm reference failed: ${error.message}`);
  process.exitCode = 1;
}
