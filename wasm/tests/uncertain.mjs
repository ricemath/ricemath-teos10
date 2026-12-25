// Uncertain calls of the WebAssembly wrappers. Each block names the criterion it proves.
// Run: node wasm/tests/uncertain.mjs <module.wasm>
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, Teos10Error } from '../js/teos10.js';

const camel = name => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const bits = x => new BigUint64Array(new Float64Array([x]).buffer)[0];
const near = (a, b, scale) => Math.abs(a - b) <= 1e-9 * Math.abs(b) + 1e-11 * scale;

/** Run fn with console.warn recorded. */
function warned(fn) {
  const seen = [];
  const original = console.warn;
  console.warn = (...args) => seen.push(args.join(' '));
  try { return [fn(), seen]; } finally { console.warn = original; }
}

try {
  const m = await load(readFileSync(process.argv[2]));
  const f = m.f64;

  // Scenario 'Plain JavaScript calls do not change': types, bits, error messages.
  assert.equal(typeof f.rho(35, 10, 1000), 'number');
  assert(Array.isArray(f.ctFirstDerivatives(35, 10)));
  assert.equal(bits(f.rho(35, 10, 1000)), bits(f.call('rho', [35, 10, 1000])[0]));
  assert.throws(() => f.rho('a', 10, 1000), { message: 'bad_call (code 100): unknown function name or invalid arguments' });
  assert.throws(() => f.rho(35, 10), { message: 'bad_call (code 100): wrong argument count' });
  assert.throws(() => f.rho(-1, 10, 1000), { kindName: 'invalid_input', field: 'sa' });

  // Scenario 'JavaScript agrees with the reference': value bits, stdDev and gradient.
  const lines = readFileSync(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8')
    .split('\n').filter(l => l && !l.startsWith('#')).slice(1);
  let count = 0;
  const original = console.warn;
  console.warn = () => {};
  for (const line of lines) {
    const c = line.split('\t');
    let name = c[0];
    const sw = name.startsWith('sw:');
    let orders = [];
    if (sw) name = name.slice(3);
    const gibbs = /^gibbs_ice_(\d)_(\d)$/.exec(name);
    if (gibbs) { orders = [Number(gibbs[1]), Number(gibbs[2])]; name = 'gibbs_ice'; }
    const x = c.slice(1).map(Number);
    let inputs, want;
    if (sw) { inputs = x.slice(0, 3); want = x.slice(4, 7); }
    else if (name === 'pt_from_t_ice') { inputs = x.slice(0, 3); want = x.slice(4, 7); }
    else { inputs = x.slice(0, 2); want = x.slice(4, 6); }
    const value = sw ? x[3] : x[3];
    const fn = f[camel(name)];
    const plain = fn(...orders, ...inputs);
    const devs = inputs.map((_, i) => 0.01 * (i + 1));
    const full = fn(...orders, ...inputs.map((v, i) => ({ value: v, stdDev: devs[i] })));
    assert.equal(bits(full.value), bits(plain), `${line}: value bits`);
    assert(near(full.value, value, Math.abs(value)), `${line}: value`);
    const scale = Math.max(...want.map(Math.abs));
    want.forEach((w, i) => assert(near(full.gradient[i], w, scale), `${line}: gradient ${i}`));
    const variance = want.reduce((a, g, i) => a + (g * devs[i]) ** 2, 0);
    assert(Math.abs(full.stdDev - Math.sqrt(variance)) <= 1e-8 * Math.sqrt(variance) + 1e-12, `${line}: stdDev`);
    // Mixed: the first input is a plain number and the second has stdDev 0: only the others count.
    const mixed = fn(...orders, ...inputs.map((v, i) => (i === 0 ? v : { value: v, stdDev: i === 1 ? 0 : devs[i] })));
    assert.equal(bits(mixed.value), bits(plain));
    const exact = fn(...orders, ...inputs.map(v => ({ value: v, stdDev: 0 })));
    assert.equal(exact.stdDev, 0);
    count += 1;
  }
  console.warn = original;
  assert.equal(count, lines.length);
  assert(count >= 180, 'rows replayed');

  // Scenario 'JavaScript warns near a limit or corner'.
  const [result, logged] = warned(() => f.rhoT({ value: 0.001, stdDev: 0.01 }, 10, 1000));
  assert(Number.isFinite(result.value) && Number.isFinite(result.stdDev));
  assert.deepEqual(result.warnings, ['near_limit: sa']);
  assert.deepEqual(logged, ['near_limit: sa']);
  const [far, quiet] = warned(() => f.rhoT({ value: 35, stdDev: 0.01 }, 10, 1000));
  assert.deepEqual([far.warnings, quiet], [[], []]);
  const [corner] = warned(() => f.frazilProperties(35, { value: -7612.14, stdDev: 100 }, 0));
  assert.deepEqual(corner.warnings, ['near_limit: h_bulk']);

  // Scenario 'JavaScript rejects input it cannot use'.
  class Uncertain {}
  assert.throws(() => f.rho(new Uncertain(), 10, 1000), /Uncertain object/);
  for (const stdDev of [-1, Infinity, NaN]) {
    assert.throws(() => f.rho({ value: 35, stdDev }, 10, 1000),
      e => e instanceof Teos10Error && e.kindName === 'invalid_std_dev' && e.field === 'stdDev' && e.message.includes('stdDev'));
  }
  assert.throws(() => f.rho({ value: -1, stdDev: 0.1 }, 10, 1000), { kindName: 'invalid_input', field: 'sa' });
  assert.throws(() => f.rho({ value: 35 }, 10, 1000), /value and stdDev/);

  // Scenario 'JavaScript gives no wrong uncertainty at a jump'. The scope document lists no
  // jump for the in-scope functions; the unavailable path ends in an error when no output is left.
  assert.throws(() => f.ctFreezingAir({ value: 0, stdDev: 0.5 }, 0, { value: 0.01, stdDev: 0.05 }),
    { kindName: 'std_dev_unavailable' });
  assert.deepEqual(far.unavailable, {});
  assert.deepEqual(corner.unavailable, {});


  // Scenario 'Type declarations put the plain signature first'.
  const types = readFileSync(new URL('../js/teos10.d.ts', import.meta.url), 'utf8');
  const scope = new Set(m.functionNames.filter(n => !/profile|^geo_strf_/.test(n)).map(camel));
  let overloaded = 0;
  for (const name of scope) {
    const rows = types.split('\n').filter(l => l.startsWith(`  ${name}(`));
    assert.equal(rows.length, 2, `${name}: plain and record signatures`);
    assert(!rows[0].includes('Measured') && /: (number|number\[\]);$/.test(rows[0]), `${name}: plain first`);
    assert(rows[1].includes('Measured') && rows[1].includes('Uncertain'), `${name}: record signature second`);
    overloaded += 1;
  }
  assert.equal(overloaded, 90);

  // Scenario 'JavaScript pages show the plain call first'.
  for (const page of ['../js/README.md', '../../docs/wasm.md']) {
    const text = readFileSync(new URL(page, import.meta.url), 'utf8');
    const section = text.indexOf('\n## Uncertainty\n');
    assert(section > 0, `${page}: uncertainty section`);
    assert(!/uncertain/i.test(text.slice(0, section)), `${page}: no word about uncertainty before the section`);
    assert(text.slice(0, section).includes('rhoT('), `${page}: plain example first`);
    const body = text.slice(section, text.indexOf('\n## ', section + 5));
    for (const need of ['Plain calls do not change.', 'The inputs count as independent.', 'r.gradient', 'rhoT(35, 10, 1000)',
      'stdDev: 0.01 }']) assert(body.includes(need), `${page}: ${need}`);
  }

  // The f32 form takes the same records.
  assert(Number.isFinite(m.f32.rho({ value: 35, stdDev: 0.01 }, 10, 1000).stdDev));
  console.log(`uncertain.mjs: ${count} reference rows ok`);
} catch (e) {
  console.error(e);
  process.exit(1);
}
