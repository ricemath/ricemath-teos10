// Check handwritten declarations against the live module using Node alone.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as js from '../js/teos10.js';

try {
  const source = readFileSync(new URL('../js/teos10.js', import.meta.url), 'utf8');
  const types = readFileSync(new URL('../js/teos10.d.ts', import.meta.url), 'utf8');
  const formTypes = readFileSync(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
  const sorted = names => [...names].sort();
  assert(!/^export\s+(?:\{|default\b)/m.test(source), 'unsupported export syntax');
  const values = [...source.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)]
    .map(match => match[1]);
  assert.deepEqual(sorted(values), sorted(Object.keys(js)), 'JavaScript value exports');
  const declarations = [...types.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  const declaredValues = declarations.filter(match => !['interface', 'type'].includes(match[1]))
    .map(match => match[2]);
  assert.deepEqual(sorted(declaredValues), sorted(values), 'declaration value exports');
  const m = await js.load(readFileSync(process.argv[2]));
  function members(name, src = types) {
    const body = src.match(new RegExp(`^export interface ${name}(?: extends [^{]+)? \\{([^}]+)\\}`, 'm'));
    assert(body, `missing interface ${name}`);
    return [...new Set([...body[1].matchAll(/^\s*([A-Za-z_$][\w$]*)\s*[:(]/gm)].map(match => match[1]))];
  }
  const allFunctions = [...new Set([...members('Functions'), ...members('NumberForms', formTypes)])];
  for (const precision of ['f64', 'f32']) {
    assert.deepEqual(sorted(allFunctions), sorted(Object.keys(m[precision])),
      `Functions members (${precision})`);
  }
  assert.deepEqual(sorted(members('Teos10')), sorted(Object.keys(m)), 'Teos10 members');
  const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
  assert(!Object.hasOwn(pkg, 'private'), 'publishable package: no "private" key');
  assert.equal(pkg.name, '@ricemath/teos10', 'package name');
  assert.equal(pkg.type, 'module', 'ES module package');
  assert(!Object.hasOwn(pkg, 'dependencies'), 'package must have no dependencies');
  console.log(`types check: ${values.length} exports, ${declarations.length} declarations, ${members('Functions').length + members('Teos10').length} members match`);
} catch (error) {
  console.error(`types check failed: ${error.message}`);
  process.exitCode = 1;
}
