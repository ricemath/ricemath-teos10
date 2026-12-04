// Replay native fixture results through the raw WebAssembly exports.
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, Teos10Error } from '../js/teos10.js';

try {
  const module = await WebAssembly.compile(readFileSync(process.argv[2]));
  assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
  const m = await load(module);
  const e = m.exports;
  const scratch = new DataView(new ArrayBuffer(8));
  const bits = value => {
    scratch.setFloat64(0, value, true);
    return scratch.getBigUint64(0, true).toString(16).padStart(16, '0');
  };
  const fromBits = hex => {
    assert.match(hex, /^[0-9a-f]{16}$/, 'invalid f64 bits');
    scratch.setBigUint64(0, BigInt(`0x${hex}`), true);
    return scratch.getFloat64(0, true);
  };
  function raw(precision, name, args) {
    const id = m.functionNames.indexOf(name);
    assert(id >= 0, `unknown function ${name}`);
    const address = e.rm_teos10_wasm_args(args.length);
    new Float64Array(e.memory.buffer, address, args.length).set(args);
    const code = precision === 'f64' ? e.rm_teos10_wasm_call(id) : e.rm_teos10_wasm_call_f32(id);
    const pointer = e.rm_teos10_wasm_result_ptr();
    const length = e.rm_teos10_wasm_result_len();
    const values = Array.from(new Float64Array(e.memory.buffer, pointer, length));
    const detail = e.rm_teos10_wasm_detail_ptr();
    assert.equal(new DataView(e.memory.buffer).getInt32(detail, true), code, 'detail code');
    const bytes = new Uint8Array(e.memory.buffer, detail + 48, 32);
    const end = bytes.indexOf(0);
    const field = new TextDecoder().decode(bytes.subarray(0, end < 0 ? bytes.length : end));
    return { code, values, field };
  }
  const counts = { f64: 0, f32: 0 };
  const seen = new Set();
  const rows = new Set();
  const differences = [];
  let end;
  const original = readFileSync(0, 'utf8').trimEnd();
  const ice = execFileSync(fileURLToPath(new URL('../../target/debug/examples/fixture_results', import.meta.url)), ['--ice'], { encoding: 'utf8' }).trimEnd();
  assert.equal(original.split('\n').at(-1), 'END 8268');
  assert.equal(ice.split('\n').at(-1), 'END 1922');
  const combined = [...original.split('\n').slice(0, -1), ...ice.split('\n').slice(0, -1), 'END 10190'];
  for (const line of combined) {
    if (line.startsWith('END ')) {
      assert.equal(end, undefined, 'duplicate END');
      assert.match(line, /^END \d+$/);
      end = Number(line.slice(4));
      continue;
    }
    assert.equal(end, undefined, 'row after END');
    const parts = line.split('\t');
    assert.equal(parts.length, 8, 'R column count');
    const [tag, precision, name, row, args, code, results, field] = parts;
    assert.equal(tag, 'R');
    assert(Object.hasOwn(counts, precision), `unknown precision ${precision}`);
    assert(!rows.has(`${precision}:${row}`), `duplicate row ${row}`);
    rows.add(`${precision}:${row}`);
    counts[precision]++;
    seen.add(`${precision}:${name}`);
    try {
      const inputs = args.split(',').map(fromBits);
      const actual = raw(precision, name, inputs);
      const member = name.replace(/_([a-z])/g, (_, letter) => letter.toUpperCase());
      assert.equal(actual.code, Number(code), 'status code');
      if (actual.code === 0) {
        assert.deepEqual(actual.values.map(bits), results.split(','), 'result count/bits');
        const wrapped = m[precision][member](...inputs);
        const wrappedBits = Array.isArray(wrapped) ? wrapped.map(bits) : [bits(wrapped)];
        assert.deepEqual(wrappedBits, results.split(','), 'named wrapper bits');
      } else {
        assert.equal(actual.field, field === '-' ? '' : field, 'error field');
        assert.throws(() => m[precision][member](...inputs), error =>
          error instanceof Teos10Error && error.code === Number(code) && error.field === actual.field,
          'named wrapper error');
      }
    } catch (error) {
      differences.push(`${precision} ${name} ${row}: ${error.message}`);
    }
  }
  const total = counts.f64 + counts.f32;
  assert.equal(total, end, 'R count must equal END');
  assert.equal(total, 10190, 'fixture row count');
  for (const precision of Object.keys(counts)) {
    assert.equal(counts[precision], 5095, `${precision} fixture count`);
    for (const name of m.functionNames.filter(name => name !== 'n_squared_profile')) {
      assert(seen.has(`${precision}:${name}`), `missing fixture function ${precision} ${name}`);
    }
  }
  if (differences.length) {
    console.error(differences.slice(0, 20).join('\n'));
    throw new Error(`${differences.length} fixture differences`);
  }
  let checks = 0;
  for (const precision of Object.keys(counts)) {
    const f = m[precision];
    for (const [member, name, args] of [
      ['rhoT', 'rho_t', [35.16504, 10, 1000]],
      ['ctFromT', 'ct_from_t', [35.16504, 10, 1000]],
      ['gibbs', 'gibbs', [0, 1, 0, 35.16504, 10, 1000]],
      ['nSquared', 'n_squared', [35, 10, 100, 36, 9, 200, 9.81]],
      ['gibbsIce', 'gibbs_ice', [0, 0, -10, 1000]],
      ['tFreezing', 't_freezing', [35.16504, 1000]],
    ]) {
      const actual = raw(precision, name, args);
      assert.equal(actual.code, 0, `${precision} ${member} raw status`);
      assert.deepEqual(Array.from(f.call(name, args), bits), actual.values.map(bits));
      assert.equal(bits(f[member](...args)), bits(actual.values[0]), `${precision} ${member}`);
      checks++;
    }
    const sa = [35, 35.1, 35.2, 35.3, 35.4];
    const ct = [10, 9, 8, 7, 6];
    const p = [0, 100, 200, 300, 400];
    const profile = f.nSquaredProfile(sa, ct, p, 9.81);
    assert.equal(profile.n2.length, 4);
    assert.equal(profile.pMid.length, 4);
    for (let i = 0; i < 4; i++) {
      assert.equal(bits(profile.n2[i]), bits(f.nSquared(sa[i], ct[i], p[i], sa[i + 1], ct[i + 1], p[i + 1], 9.81)), `${precision} profile pair ${i}`);
      checks++;
    }
  }
  assert.throws(() => m.f64.rhoT(-1, 10, 1000),
    error => error instanceof Teos10Error && error.code === 257 && error.field === 'sa');
  checks++;
  const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  assert.equal(m.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1], 'core version');
  checks++;
  console.log(`wasm replay: ${total} fixture rows with equal bits (f64 ${counts.f64}, f32 ${counts.f32}), ${checks} wrapper checks`);
} catch (error) {
  console.error(`wasm replay failed: ${error.message}`);
  process.exitCode = 1;
}
