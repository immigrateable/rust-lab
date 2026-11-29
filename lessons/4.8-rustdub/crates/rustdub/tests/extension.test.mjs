// Runs ext/background.js (with the real wasm package) and ext/content.js (with a stand-in page).
import assert from 'node:assert/strict';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import vm from 'node:vm';

const realPkg = process.argv[2];
const SRT = '1\n00:00:01,000 --> 00:00:02,500\nHello\n\n2\n00:00:03,000 --> 00:00:04,000\nBye\n';

// chrome.storage.local stand-in
const data = {};
const storage = {
  local: {
    async get(k) { return k in data ? { [k]: data[k] } : {}; },
    async set(items) { Object.assign(data, items); },
  },
};

// ---- background.js
const dir = mkdtempSync(join(tmpdir(), 'rustdub-ext-'));
mkdirSync(join(dir, 'pkg'));
writeFileSync(join(dir, 'package.json'), '{"type":"module"}');
writeFileSync(join(dir, 'pkg', 'rustdub.js'), `
import { createRequire } from 'node:module';
const real = createRequire(import.meta.url)(${JSON.stringify(realPkg)});
let inits = 0;
export default async function init() { inits += 1; if (inits > 1) throw new Error('init() called twice'); }
export const Track = real.Track;
export const convert = real.convert;
`);
copyFileSync('ext/background.js', join(dir, 'background.js'));
let listener;
globalThis.chrome = { storage, runtime: { onMessage: { addListener: (f) => { listener = f; } } } };
await import(pathToFileURL(join(dir, 'background.js')).href);
assert.equal(typeof listener, 'function', 'background.js must add a runtime.onMessage listener');

const send = (msg) => new Promise((resolve, reject) => {
  const keep = listener(msg, {}, resolve);
  if (keep !== true) reject(new Error(`listener must return true (message ${msg.type})`));
});

assert.deepEqual(await send({ type: 'textAt', ms: 1500 }), { text: null }, 'nothing loaded yet');
assert.deepEqual(await send({ type: 'load', text: SRT }), { count: 2 });
assert.deepEqual(await send({ type: 'textAt', ms: 1500 }), { text: 'Hello' });
const bad = await send({ type: 'load', text: '1\nnope\nx\n' });
assert.equal(bad.error, 'line 2: bad timing');
assert.deepEqual(await send({ type: 'textAt', ms: 3500 }), { text: 'Bye' }, 'a failed load keeps the old track');
assert.deepEqual(await send({ type: 'shift', ms: 1000 }), { offsetMs: 1000 });
assert.deepEqual(await send({ type: 'shift', ms: -250 }), { offsetMs: 750 });
assert.equal(data.offsetMs, 750);
assert.deepEqual(await send({ type: 'textAt', ms: 1900 }), { text: 'Hello' });

// ---- content.js
function el(tag) {
  return { tag, className: '', textContent: '', children: [], appendChild(c) { this.children.push(c); return c; } };
}
const handlers = {};
const parent = el('div');
const video = { currentTime: 0, parentElement: parent, addEventListener: (t, f) => { handlers[t] = f; } };
const doc = { createElement: el, querySelector: () => null };
const ctx = vm.createContext({
  document: doc,
  console,
  chrome: { runtime: { sendMessage: (msg) => new Promise((r) => listener(msg, {}, r)) } },
});
vm.runInContext(readFileSync('ext/content.js', 'utf8'), ctx, { filename: 'content.js' });
assert.equal(typeof ctx.attach, 'function', 'content.js must define `function attach(video, doc)`');
const box = ctx.attach(video, doc);
assert.equal(box.className, 'rustdub-caption');
assert.equal(parent.children[0], box, 'the caption goes into the video\'s parent');
assert.equal(typeof handlers.timeupdate, 'function', 'listen to timeupdate');
video.currentTime = 1.9;
await handlers.timeupdate();
assert.equal(box.textContent, 'Hello');
video.currentTime = 3.3;
await handlers.timeupdate();
assert.equal(box.textContent, '');
console.log('extension ok');
