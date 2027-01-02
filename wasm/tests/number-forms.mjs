// Verify generated F32 and Ratio number forms against docs/number-forms.tsv.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, Teos10Error } from '../js/teos10.js';

const camel = name => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());

/** Functions in docs/number-forms.tsv that have f32/ratio forms in Rust but are not in wasm/. */
const notInWasm = new Set([
  'enthalpy',
  'grav',
  'internal_energy',
  'kappa',
  'sa_from_sp_batch',
  'sp_from_sr_batch',
  'sr_from_sp_batch',
]);

/** Leading integer derivative-order argument count. */
const orderCounts = { gibbs: 3, gibbs_ice: 2 };

/** Parse a Rust numeric literal from docs/number-forms.tsv into a JS number. */
function parseNumber(token) {
  return Number(token.replace(/_f(?:32|64)$/, '').replaceAll('_', ''));
}

/** Parse a Rust numeric literal into an exact bigint or { num, den } ratio. */
function parseExact(token) {
  const clean = token.replace(/_f(?:32|64)$/, '').replaceAll('_', '');
  if (!clean.includes('.')) return BigInt(clean);
  const neg = clean.startsWith('-');
  const body = neg ? clean.slice(1) : clean;
  const [whole, frac] = body.split('.');
  const scale = 10n ** BigInt(frac.length);
  const digits = BigInt(whole + frac);
  if (digits % scale === 0n) {
    const intVal = digits / scale;
    return neg ? -intVal : intVal;
  }
  return { num: neg ? -digits : digits, den: scale };
}

/** Parse the example column of docs/number-forms.tsv for a scalar/array function. */
function parseScalarExample(raw) {
  return raw.split(',').map(part => part.trim()).filter(Boolean);
}

/** Parse a profile example (&[...], &[...], &[...], ...) into JS arguments. */
function parseProfileExample(name, raw) {
  const lists = [...raw.matchAll(/&\[([^\]]*)\]/g)].map(m =>
    m[1].split(',').map(s => parseNumber(s.trim())));
  if (name === 'n_squared_profile') {
    const afterLists = raw.replace(/&mut\s+\[[^\]]*\]/g, '').replace(/&\[[^\]]*\]/g, '');
    const scalars = afterLists.split(',').map(s => s.trim()).filter(Boolean).map(parseNumber);
    return [lists[0], lists[1], lists[2], scalars[0]];
  }
  return [lists[0], lists[1], lists[2]];
}

const scratch = new DataView(new ArrayBuffer(8));
const bits = value => {
  scratch.setFloat64(0, value, true);
  return scratch.getBigUint64(0, true).toString(16).padStart(16, '0');
};

function assertSameResult(actual, expected, label) {
  if (Array.isArray(expected)) {
    assert(Array.isArray(actual), `${label}: expected array`);
    assert.deepEqual(actual.map(bits), expected.map(bits), label);
    return;
  }
  if (typeof expected === 'object' && expected !== null) {
    assert.deepEqual(Object.keys(actual), Object.keys(expected), label);
    for (const key of Object.keys(expected)) {
      assert.deepEqual(Array.from(actual[key], bits), Array.from(expected[key], bits), `${label}.${key}`);
    }
    return;
  }
  assert.equal(bits(actual), bits(expected), label);
}

function assertSinglePrecision(value, label) {
  if (Array.isArray(value)) {
    for (const item of value) assert.equal(Math.fround(item), item, label);
    return;
  }
  if (typeof value === 'object' && value !== null) {
    for (const arr of Object.values(value)) {
      for (const item of arr) assert.equal(Math.fround(item), item, label);
    }
    return;
  }
  assert.equal(Math.fround(value), value, label);
}

try {
  const m = await load(readFileSync(process.argv[2]));
  const tsvText = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8').trimEnd();
  const [headerLine, ...dataLines] = tsvText.split('\n');
  const headers = headerLine.split('\t');
  const rows = dataLines.map(line => {
    const cols = line.split('\t');
    return Object.fromEntries(headers.map((h, i) => [h, cols[i] ?? '']));
  });
  const readme = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');
  const numberTypesStart = readme.indexOf('\n## Number types\n');
  assert(numberTypesStart > 0, 'wasm/js/README.md must have a Number types section');
  const numberTypesEnd = readme.indexOf('\n## ', numberTypesStart + 5);
  const numberTypesSection = readme.slice(numberTypesStart, numberTypesEnd);

  const wasmSet = new Set(m.functionNames);
  let f32Checked = 0;
  let ratioChecked = 0;

  // Coverage test: every form in docs/number-forms.tsv must exist in wasm/ or be documented on the page.
  for (const row of rows) {
    const name = row.function;
    const hasF32 = row.f32 !== '-';
    const hasRatio = row.ratio !== '-';
    if (!wasmSet.has(name)) {
      if (hasF32 || hasRatio) {
        assert(notInWasm.has(name), `unexpected missing wasm function with number forms: ${name}`);
        assert(numberTypesSection.includes(name), `README Number types must name excluded function ${name}`);
      }
      continue;
    }
    const member = camel(name);
    const f32Name = `${member}F32`;
    const ratioName = `${member}Ratio`;

    if (hasF32) {
      assert.equal(typeof m.f64[f32Name], 'function', `missing F32 form ${f32Name}`);
      assert.equal(typeof m.f32[f32Name], 'function', `missing F32 form on f32: ${f32Name}`);
      const args = (name === 'n_squared_profile' || name === 'turner_profile')
        ? parseProfileExample(name, row.example)
        : parseScalarExample(row.example).map(parseNumber);
      const actual = m.f64[f32Name](...args);
      const expected = m.f32[member](...args);
      assertSameResult(actual, expected, f32Name);
      assertSinglePrecision(actual, f32Name);
      f32Checked += 1;
    } else {
      assert.equal(m.f64[f32Name], undefined, `unexpected F32 form ${f32Name}`);
      assert(numberTypesSection.includes(member), `README Number types must name ${member} (no F32 form)`);
    }

    if (hasRatio) {
      assert.equal(typeof m.f64[ratioName], 'function', `missing Ratio form ${ratioName}`);
      assert.equal(typeof m.f32[ratioName], 'function', `missing Ratio form on f32: ${ratioName}`);
      const tokens = parseScalarExample(row.example);
      const orders = orderCounts[name] ?? 0;
      const plainArgs = tokens.map(parseNumber);
      const ratioArgs = tokens.map((tok, idx) => (idx < orders ? parseNumber(tok) : parseExact(tok)));
      const actual = m.f64[ratioName](...ratioArgs);
      const expected = m.f64[member](...plainArgs);
      assertSameResult(actual, expected, ratioName);
      ratioChecked += 1;
    } else {
      assert.equal(m.f64[ratioName], undefined, `unexpected Ratio form ${ratioName}`);
      assert(numberTypesSection.includes(member), `README Number types must name ${member} (no Ratio form)`);
    }
  }

  assert.equal(f32Checked, 92, 'expected 92 F32 forms in wasm');
  assert.equal(ratioChecked, 90, 'expected 90 Ratio forms in wasm');

  // Mixed bigint and { num, den } inputs.
  const mixed = m.f64.rhoTRatio({ num: 3516504n, den: 100000n }, 10n, 1000n);
  assert.equal(bits(mixed), bits(m.f64.rhoT(35.16504, 10, 1000)), 'mixed bigint and ratio');

  // Exact 2^53 succeeds in f64; 2^53 + 1 is refused as an error.
  const exact2p53 = 9007199254740992n;
  const inexact2p53p1 = 9007199254740993n;
  assert.equal(bits(m.f64.srFromSpRatio(exact2p53)), bits(m.f64.srFromSp(Number(exact2p53))), '2^53 exact');
  assert.throws(
    () => m.f64.srFromSpRatio(inexact2p53p1),
    err => err instanceof Teos10Error && err.kindName === 'invalid_input',
    '2^53 + 1 must fail',
  );
  assert.throws(
    () => m.f64.rhoTRatio(inexact2p53p1, 10n, 1000n),
    err => err instanceof Teos10Error && err.kindName === 'invalid_input',
    '2^53 + 1 in rhoTRatio must fail',
  );

  // Denominator of 0 is an error.
  assert.throws(
    () => m.f64.rhoTRatio({ num: 35n, den: 0n }, 10n, 1000n),
    err => err instanceof Teos10Error && err.kindName === 'invalid_input',
    'den === 0n must fail',
  );
  assert.throws(
    () => m.f64.srFromSpRatio({ num: 1n, den: 0n }),
    err => err instanceof Teos10Error && err.kindName === 'invalid_input',
    'den === 0n in srFromSpRatio must fail',
  );

  // Bigint outside signed 64-bit integer range is an error.
  for (const outOfRange of [1n << 63n, -(1n << 63n) - 1n, 1n << 100n]) {
    assert.throws(
      () => m.f64.srFromSpRatio(outOfRange),
      err => err instanceof Teos10Error && err.kindName === 'invalid_input',
      `bigint out of i64 range (${outOfRange}) must fail`,
    );
    assert.throws(
      () => m.f64.srFromSpRatio({ num: outOfRange, den: 1n }),
      err => err instanceof Teos10Error && err.kindName === 'invalid_input',
      `ratio num out of i64 range (${outOfRange}) must fail`,
    );
    assert.throws(
      () => m.f64.srFromSpRatio({ num: 1n, den: outOfRange }),
      err => err instanceof Teos10Error && err.kindName === 'invalid_input',
      `ratio den out of i64 range (${outOfRange}) must fail`,
    );
  }

  // Value above the range of f32 overflows Math.fround to Infinity and fails.
  assert.throws(
    () => m.f64.srFromSpF32(1e40),
    err => err instanceof Teos10Error && err.kindName === 'invalid_input',
    'value above f32 max in srFromSpF32 must fail',
  );
  assert.throws(
    () => m.f64.rhoTF32(1e40, 10, 1000),
    err => err instanceof Teos10Error && err.kindName === 'invalid_input',
    'value above f32 max in rhoTF32 must fail',
  );

  console.log(`wasm number forms: ${f32Checked} F32 forms, ${ratioChecked} Ratio forms, all edge cases passed`);
} catch (error) {
  console.error(`wasm number forms failed: ${error.message}`);
  process.exitCode = 1;
}
