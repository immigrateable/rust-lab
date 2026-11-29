// Loads a classic extension script into a fresh JS context with a stand-in `chrome`.
// Top-level `function` declarations become properties of the returned context.
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

export function load(file, chrome) {
  const ctx = vm.createContext({ chrome, console, structuredClone, setTimeout });
  vm.runInContext(readFileSync(file, 'utf8'), ctx, { filename: file });
  return ctx;
}

/// A chrome.storage.local stand-in backed by a plain object, with onChanged events.
export function fakeStorage(initial = {}) {
  const data = structuredClone(initial);
  const listeners = [];
  const local = {
    async get(keys) {
      const list = keys == null ? Object.keys(data) : [].concat(keys);
      return Object.fromEntries(list.filter((k) => k in data).map((k) => [k, structuredClone(data[k])]));
    },
    async set(items) {
      const changes = {};
      for (const [k, v] of Object.entries(items)) {
        changes[k] = { oldValue: data[k], newValue: structuredClone(v) };
        data[k] = structuredClone(v);
      }
      for (const f of listeners) f(changes, 'local');
    },
  };
  return { data, local, onChanged: { addListener: (f) => listeners.push(f) } };
}
