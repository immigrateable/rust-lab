import assert from 'node:assert/strict';
import { fakeStorage, load } from './harness.mjs';

const storage = fakeStorage();
let listener;
load('ext/background.js', { storage, runtime: { onMessage: { addListener: (f) => { listener = f; } } } });
assert.equal(typeof listener, 'function');

// Resolves with the reply and what the listener returned, whether it replies at once or later.
function send(msg) {
  return new Promise((resolve) => {
    const result = {};
    const keep = listener(msg, {}, (r) => {
      result.r = r;
      result.got = true;
      if ('keep' in result) resolve(result);
    });
    result.keep = keep;
    if (result.got || !keep) resolve(result);
  });
}

let { r, keep } = await send({ type: 'textAt', ms: 500 });
assert.deepEqual({ ...r }, { text: 'Hello' });
({ r, keep } = await send({ type: 'setOffset', ms: -250 }));
assert.equal(keep, true, 'setOffset must return true');
assert.deepEqual({ ...r }, { ok: true });
assert.equal(storage.data.offsetMs, -250);
({ r } = await send({ type: 'nope' }));
assert.match(r.error, /unknown message nope/);
console.log('background ok');
