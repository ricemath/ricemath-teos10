// The WebAssembly bulk call: one call for a whole Float64Array column (loop inside the module).
// Given / When / Then, as in tests/features/bulk_wasm.feature. Run: node wasm/tests/bulk.mjs <wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, Teos10Error } from '../js/teos10.js';

const camel = name => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const files = ['fixtures/values.tsv', 'data/ct_props2.tsv', 'data/ct_props3.tsv'];
const m = await load(await WebAssembly.compile(readFileSync(process.argv[2])));
const f = m.f64;
const number = s => (s === 'NaN' ? NaN : Number(s));

// Given the reference rows, when the bulk call replays them, then every result and status equals the reference.
let checked = 0;
let bad = 0;
for (const file of files) {
  const lines = readFileSync(new URL(`../../tests/${file}`, import.meta.url), 'utf8')
    .split('\n').filter(l => l && !l.startsWith('#')).map(l => l.split('\t'));
  const col = Object.fromEntries(lines[0].map((h, i) => [h, i]));
  const groups = new Map();
  for (const row of lines.slice(1)) {
    if (row[col.variant] !== '-') continue;
    if (!groups.has(row[col.function])) groups.set(row[col.function], []);
    groups.get(row[col.function]).push(row);
  }
  for (const [name, rows] of groups) {
    const id = m.functionNames.indexOf(name);
    const n = id < 0 ? -1 : m.exports.rm_teos10_wasm_bulk_inputs(id);
    if (n < 1 || n > 3) continue;
    const columns = Array.from({ length: n }, (_, k) =>
      Float64Array.from(rows, row => number(row[col[`a${k + 1}`]])));
    const { values, status } = f.bulk(name, ...columns);
    rows.forEach((row, i) => {
      if (row[col.error] !== '-') {
        assert.notEqual(status[i], 0, `${file} ${name} row ${i} must be marked`);
        assert(Number.isNaN(values[i]));
        bad += 1;
        return;
      }
      assert.equal(status[i], 0, `${file} ${name} row ${i}`);
      const [o, scale, k] = [number(row[col.o]), number(row[col.scale]), number(row[col.k])];
      assert(Math.abs(values[i] - o) <= k * 2 ** -52 * scale, `${file} ${name} row ${i}`);
      checked += 1;
    });
  }
}
assert(checked >= 100 && bad >= 1, `replayed ${checked} rows, ${bad} bad rows`);

// Given the reference rows with one bad row, when the bulk call runs, then good rows equal the plain call.
{
  const sa = Float64Array.of(35, 35, -1, 35);
  const ct = Float64Array.of(10, -5, 10, 20);
  const p = Float64Array.of(0, 1000, 0, 4000);
  const { values, status } = f.bulk('rho', sa, ct, p);
  assert.deepEqual(Array.from(status), [0, 0, 1, 0]);
  assert(Number.isNaN(values[2]));
  for (const i of [0, 1, 3]) assert.equal(Object.is(values[i], f.rho(sa[i], ct[i], p[i])), true);
}

// Given a constant input, when the bulk call runs, then a column of length 1 is used for every row.
{
  const { values, status } = f.bulk('rho', Float64Array.of(35), Float64Array.of(1, 5, 9), [0]);
  assert.deepEqual(Array.from(status), [0, 0, 0]);
  [1, 5, 9].forEach((ct, i) => assert.equal(values[i], f.rho(35, ct, 0)));
}

// Given a bad call, when the bulk call runs, then it throws and no result is returned.
for (const args of [['nope', []], ['rho', [[1], [2]]], ['rho', [[1, 2], [1, 2, 3], [1]]]]) {
  assert.throws(() => f.bulk(args[0], ...args[1]), Teos10Error);
}
assert.equal(f.bulk('rho', new Float64Array(0), new Float64Array(0), new Float64Array(0)).values.length, 0);
console.log(`bulk: ${checked} reference rows, ${bad} bad rows`);
