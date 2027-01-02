// Check wasm/js/README.md (the npm page): its Node example runs and prints the output of its comments, sections, links.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const packageDir = join(root, 'wasm', 'js');
const readmePath = join(packageDir, 'README.md');
const sectionOrder = ['# @ricemath/teos10, for JavaScript and TypeScript', '## Install', '## Quick start', '## Uncertainty', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

/** Run the README text checks; returns a list of failure messages. */
const problems = text => {
  const found = [];
  const headings = [];
  let fenced = false;
  text.split('\n').forEach((line, index) => {
    if (line.startsWith('```')) fenced = !fenced;
    if (!fenced && /^#{1,2} /.test(line)) headings.push(line);
    if (line.includes('ricemath-teos10-rust')) found.push(`line ${index + 1} names ricemath-teos10-rust`);
    for (const link of line.match(/(?:https?|ftp|file):\/\/[^\s)>`]+|\]\([^)]*\)/g) ?? []) {
      const target = link.startsWith('](') ? link.slice(2, -1) : link;
      if (!target.startsWith('https://') && !target.startsWith('#')) found.push(`line ${index + 1} has a link that does not start with https://: ${target}`);
    }
  });
  if (JSON.stringify(headings) !== JSON.stringify(sectionOrder)) {
    found.push(`sections are ${JSON.stringify(headings)}, expected ${JSON.stringify(sectionOrder)}`);
  }
  return found;
};

/** The code of each complete program of the Quick start (it has an import line and expected output in comments). */
const programs = text => [...text.matchAll(/```js\n(import [^]*?)\n```/g)].map(match => match[1] + '\n').filter(code => code.includes('// prints: '));

/** The example blocks of the function sections: a js block, then the text block with its printed result. */
const examples = text => [...text.matchAll(/^ {2}```js\n([^]*?)\n {2}```\n\n {2}```text\n([^]*?)\n {2}```$/gm)]
  .map(match => ({ code: match[1].replace(/^ {2}/gm, ''), output: match[2].replace(/^ {2}/gm, '') }));

/** A scratch folder with teos10.js and the built module, like the npm tarball. */
const scratch = () => {
  const wasm = [join(packageDir, 'teos10.wasm'), join(root, 'target', 'wasm', 'ricemath_teos10_wasm.wasm'),
    join(root, 'target', 'wasm32-unknown-unknown', 'release', 'ricemath_teos10_wasm.wasm')].find(existsSync);
  assert.ok(wasm, 'a built module: run wasm/build-npm.sh or the gate build step');
  const work = mkdtempSync(join(tmpdir(), 'teos10-readme-'));
  copyFileSync(join(packageDir, 'teos10.js'), join(work, 'teos10.js'));
  copyFileSync(join(packageDir, 'number-forms.js'), join(work, 'number-forms.js'));
  copyFileSync(wasm, join(work, 'teos10.wasm'));
  return work;
};

test('sections are in order, links start with https://, no line names ricemath-teos10-rust', () => {
  assert.deepEqual(problems(readFileSync(readmePath, 'utf8')), []);
});

test('the checker names a line that names ricemath-teos10-rust, and a link that is not https', () => {
  const bad = readFileSync(readmePath, 'utf8').replace('\n- Use Node 22',
    '\nSee https://github.com/ricemath/ricemath-teos10-rust and [x](docs/wasm.md).\n- Use Node 22');
  const found = problems(bad);
  assert.ok(found.some(message => /^line \d+ names ricemath-teos10-rust$/.test(message)), found.join('\n'));
  assert.ok(found.some(message => message.includes('docs/wasm.md')), found.join('\n'));
});

test('each complete program of the Quick start prints the output of its comments', () => {
  const work = scratch();
  const found = programs(readFileSync(readmePath, 'utf8'));
  assert.ok(found.length >= 2, 'a result program and an error program');
  found.forEach((code, index) => {
    const expected = [...code.matchAll(/\/\/ prints: (.*)$/gm)].map(match => match[1]);
    const script = join(work, `program${index}.mjs`);
    writeFileSync(script, code.replace('"@ricemath/teos10"', JSON.stringify(pathToFileURL(join(work, 'teos10.js')).href)));
    const out = execFileSync(process.execPath, [script], { encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  });
});

test('each function example prints the result that the page shows', () => {
  const work = scratch();
  const found = examples(readFileSync(readmePath, 'utf8'));
  assert.ok(found.length >= 38, `one example for each of 38 functions, found ${found.length}`);
  const header = `import { load } from ${JSON.stringify(pathToFileURL(join(work, 'teos10.js')).href)};\nconst teos10 = await load();\n`;
  const script = join(work, 'examples.mjs');
  writeFileSync(script, header + found.map((example, index) => `console.log('@@${index}');\n{\n${example.code}\n}\n`).join(''));
  const out = execFileSync(process.execPath, [script], { encoding: 'utf8' }).split('\n');
  found.forEach((example, index) => {
    const start = out.indexOf(`@@${index}`) + 1;
    const end = index + 1 < found.length ? out.indexOf(`@@${index + 1}`) : out.length;
    assert.equal(out.slice(start, end).join('\n').trim(), example.output, `example ${index}: ${example.code}`);
  });
});
