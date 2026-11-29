// Runs ext/background.js in Node with a stand-in chrome and a fake wasm package.
import assert from 'node:assert/strict';
import { copyFileSync, mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const dir = mkdtempSync(join(tmpdir(), 'rustdub-bg-'));
mkdirSync(join(dir, 'pkg'));
writeFileSync(join(dir, 'package.json'), '{"type":"module"}');
writeFileSync(join(dir, 'pkg', 'rustdub.js'), `
let started = 0;
export default async function init() { started += 1; }
export function convert(text, to) {
  if (started !== 1) throw new Error('init() must run exactly once before convert');
  return to + ':' + text;
}`);
copyFileSync('ext/background.js', join(dir, 'background.js'));

let listener;
globalThis.chrome = { runtime: { onMessage: { addListener: (f) => { listener = f; } } } };
await import(pathToFileURL(join(dir, 'background.js')).href);
assert.equal(typeof listener, 'function', 'background.js must add a chrome.runtime.onMessage listener');

for (const text of ['Hi', 'Bye']) {
  const reply = await new Promise((resolve, reject) => {
    const keep = listener({ text, to: 'vtt' }, {}, resolve);
    if (keep !== true) reject(new Error('the listener must return true to reply later'));
  });
  assert.deepEqual(reply, { text: 'vtt:' + text });
}
console.log('background.js ok');
