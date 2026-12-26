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

// Given the reference rows of BULK-4 (one bad row), when the options object asks for statistics, then the fields are those of the Rust core.
{
  const sp = Float64Array.of(35, 36, -1, 34, 35.5);
  const r = f.bulk('sr_from_sp', sp, { statistics: { limits: [35.16], histogram: { low: 34, high: 36.5, bins: 5 }, groups: [0, 1, 0, 1, 0], groupCount: 2 } });
  const plain = f.bulk('sr_from_sp', sp);
  assert.deepEqual(Array.from(r.status), Array.from(plain.status));
  assert.deepEqual(Array.from(r.values), Array.from(plain.values));
  const s = r.statistics;
  const good = [0, 1, 3, 4].map(i => plain.values[i]);
  assert.equal(s.count, 4);
  assert.equal(s.failed, 1);
  assert(Math.abs(s.mean - good.reduce((a, b) => a + b) / 4) < 1e-12);
  assert.deepEqual(s.min, { row: 3, value: Math.min(...good) });
  assert.deepEqual(s.max, { row: 1, value: Math.max(...good) });
  assert.equal(s.limits[0].below + s.limits[0].atOrAbove, 4);
  assert.equal(s.histogram.counts.reduce((a, b) => a + b, 0) + s.histogram.below + s.histogram.above, 4);
  assert.equal(s.groups[0].count + s.groups[1].count, 4);
  assert.equal(s.groups[0].failed, 1);
  assert.equal(s.nextRow, 5);
  // Given no statistics in the options, then the result is that of the call with no options.
  assert.equal(f.bulk('sr_from_sp', sp, {}).statistics, undefined);
  assert.equal(f.bulk('sr_from_sp', sp, { values: false }).statistics, undefined);
  // Given two chunks, when the merge joins them, then it equals the statistics of the whole run.
  const spec = { limits: [35.16], histogram: { low: 34, high: 36.5, bins: 5 } };
  const whole = f.bulk('sr_from_sp', sp, { statistics: spec }).statistics;
  const a = f.bulk('sr_from_sp', sp.subarray(0, 2), { statistics: { ...spec, firstRow: 0 } }).statistics;
  const b = f.bulk('sr_from_sp', sp.subarray(2), { statistics: { ...spec, firstRow: a.nextRow }, values: false });
  assert.equal(b.values.length, 0);
  const joined = f.mergeBulkStatistics(a, b.statistics);
  assert.equal(joined.count, whole.count);
  assert.equal(joined.failed, whole.failed);
  assert(Math.abs(joined.mean - whole.mean) < 1e-12 && Math.abs(joined.m2 - whole.m2) < 1e-12);
  assert.deepEqual(joined.min, whole.min);
  assert.deepEqual(joined.max, whole.max);
  assert.deepEqual(joined.limits, whole.limits);
  assert.deepEqual(joined.histogram, whole.histogram);
  assert.equal(joined.nextRow, 5);
  // Given other limits, then the merge throws.
  const other = f.bulk('sr_from_sp', sp, { statistics: { limits: [1] , histogram: spec.histogram } }).statistics;
  assert.throws(() => f.mergeBulkStatistics(a, other), Teos10Error);
  // Given a bad group number or bad bins, then the call throws.
  assert.throws(() => f.bulk('sr_from_sp', sp, { statistics: { groups: [0, 5, 0, 0, 0], groupCount: 2 } }), Teos10Error);
  assert.throws(() => f.bulk('sr_from_sp', sp, { statistics: { histogram: { low: 1, high: 0, bins: 3 } } }), Teos10Error);
}
console.log('bulk statistics: ok');
