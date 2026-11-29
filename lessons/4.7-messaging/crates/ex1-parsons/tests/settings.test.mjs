import assert from 'node:assert/strict';
import { fakeStorage, load } from './harness.mjs';

const empty = fakeStorage();
let ctx = load('ext/settings.js', { storage: empty });
assert.equal(typeof ctx.loadSettings, 'function', 'define `async function loadSettings()`');
assert.deepEqual({ ...(await ctx.loadSettings()) }, { fontSize: 24, enabled: true, offsetMs: 0 });

const old = fakeStorage({ settings: { fontSize: 30 } });
ctx = load('ext/settings.js', { storage: old });
assert.deepEqual({ ...(await ctx.loadSettings()) }, { fontSize: 30, enabled: true, offsetMs: 0 });
console.log('settings ok');
