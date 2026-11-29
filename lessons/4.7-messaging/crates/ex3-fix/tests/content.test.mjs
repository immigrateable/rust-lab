import assert from 'node:assert/strict';
import { fakeStorage, load } from './harness.mjs';

const storage = fakeStorage();
const runtime = {
  sendMessage: async (msg) => {
    await new Promise((r) => setTimeout(r, 5));
    return msg.type === 'textAt' && msg.ms < 1000 ? { text: 'Hello' } : { text: null };
  },
};
const ctx = load('ext/content.js', { storage: { local: storage.local, onChanged: storage.onChanged }, runtime });

assert.equal(await ctx.caption(500), 'Hello');
assert.equal(await ctx.caption(5000), '');

await storage.local.set({ other: 1 });
assert.deepEqual({ ...ctx.currentSettings() }, { fontSize: 24 }, 'other keys must not replace the settings');
await storage.local.set({ settings: { fontSize: 32 } });
assert.deepEqual({ ...ctx.currentSettings() }, { fontSize: 32 });
console.log('content ok');
