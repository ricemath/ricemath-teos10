// Check the npm package @ricemath/teos10: build, npm pack, install from the tarball, load() with no argument.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const packageDir = join(root, 'wasm', 'js');
const manifest = JSON.parse(readFileSync(join(packageDir, 'package.json'), 'utf8'));
const cargoVersion = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m)?.[1];
// Cargo installs to CARGO_HOME/bin, which a plain shell may not have on PATH (tools/gate.sh adds it).
const env = { ...process.env, CARGO_OFFLINE: '1',
  PATH: `${process.env.PATH}${delimiter}${join(process.env.CARGO_HOME ?? join(homedir(), '.cargo'), 'bin')}` };
const run = (command, args, options = {}) =>
  execFileSync(command, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], env, ...options });

const scratch = new DataView(new ArrayBuffer(8));
const bits = value => {
  scratch.setFloat64(0, value, true);
  return scratch.getBigUint64(0, true).toString(16).padStart(16, '0');
};
const fromBits = hex => {
  scratch.setBigUint64(0, BigInt(`0x${hex}`), true);
  return scratch.getFloat64(0, true);
};

test('package.json is publishable and matches the crate', () => {
  assert.equal(Object.hasOwn(manifest, 'private'), false, 'no "private" key');
  assert.equal(manifest.name, '@ricemath/teos10');
  assert.equal(manifest.version, cargoVersion, 'version equals the root Cargo.toml version');
  assert.deepEqual([...manifest.files].sort(), ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md',
    'number-forms.d.ts', 'number-forms.js', 'teos10.d.ts', 'teos10.js', 'teos10.wasm']);
  assert.deepEqual(manifest.publishConfig, { access: 'public' });
  assert.equal(manifest.engines.node, '>=22');
  assert.equal(manifest.repository.directory, 'wasm/js');
});

test('package.json repository, homepage and bugs name the repository of the root Cargo.toml', () => {
  const cargoRepository = readFileSync(join(root, 'Cargo.toml'), 'utf8')
    .match(/^repository\s*=\s*"([^"]+)"/m)?.[1];
  assert.ok(cargoRepository, 'root Cargo.toml has a repository field');
  assert.equal(manifest.repository?.url, `git+${cargoRepository}.git`, 'repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(manifest.repository.directory, 'wasm/js', 'repository.directory');
  assert.ok(manifest.homepage?.startsWith(cargoRepository), 'homepage must start with the Cargo.toml repository');
  assert.ok(manifest.bugs?.url?.startsWith(cargoRepository), 'bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.length > 0, 'keywords must be a non-empty list');
  assert.ok(manifest.keywords.includes('webassembly') && manifest.keywords.includes('wasm'), 'keywords must include webassembly and wasm');
});

test('npm pack tarball installs and load() works with and without bytes', async () => {
  run('bash', [join(root, 'wasm', 'build-npm.sh')]);
  for (const file of ['teos10.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert(existsSync(join(packageDir, file)), `build-npm.sh made wasm/js/${file}`);
  }
  for (const file of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.equal(readFileSync(join(packageDir, file), 'utf8'), readFileSync(join(root, file), 'utf8'), file);
  }
  const ignored = run('git', ['-C', root, 'check-ignore', 'wasm/js/teos10.wasm', 'wasm/js/LICENSE-MIT',
    'wasm/js/LICENSE-APACHE', 'wasm/js/NOTICE']).trim().split('\n');
  assert.equal(ignored.length, 4, 'the copied files are git-ignored');

  const work = mkdtempSync(join(tmpdir(), 'teos10-npm-'));
  const packed = JSON.parse(run('npm', ['pack', '--json', '--ignore-scripts', '--pack-destination', work],
    { cwd: packageDir }));
  const listed = packed[0].files.map(entry => entry.path).sort();
  assert.deepEqual(listed, [...manifest.files, 'package.json'].sort(), 'tarball holds exactly the "files" list');
  const tarball = join(work, packed[0].filename);
  const installed = join(work, 'node_modules', '@ricemath', 'teos10');
  mkdirSync(installed, { recursive: true });
  run('tar', ['-xzf', tarball, '-C', installed, '--strip-components=1']);
  for (const file of listed) {
    const text = readFileSync(join(installed, file), 'latin1');
    assert.equal(text.includes('ricemath-teos10-rust'), false, `tarball file ${file} must not contain ricemath-teos10-rust`);
  }
  const probe = join(work, 'probe.mjs');
  writeFileSync(probe, "export { load } from '@ricemath/teos10';\n");
  const { load } = await import(pathToFileURL(probe).href);

  const results = run('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-teos10-wasm',
    '--example', 'fixture_results'], { cwd: root, maxBuffer: 1 << 28 });
  const row = results.split('\n').map(line => line.split('\t'))
    .find(parts => parts[0] === 'R' && parts[1] === 'f64' && parts[2] === 'rho_t' && parts[5] === '0');
  assert(row, 'a recorded f64 rho_t row');
  const args = row[4].split(',').map(fromBits);

  const packagedModule = await load();
  assert.equal(packagedModule.version, cargoVersion, 'module version');
  assert.equal(bits(packagedModule.f64.rhoT(...args)), row[6], 'load() result equals the recorded bits');

  const fromBytes = await load(readFileSync(join(installed, 'teos10.wasm')));
  assert.equal(bits(fromBytes.f64.rhoT(...args)), row[6], 'load(bytes) result equals the recorded bits');
});
