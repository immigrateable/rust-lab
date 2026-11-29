const DEFAULTS = { fontSize: 24, enabled: true, offsetMs: 0 };

// 4.7-ex1 · Parsons problem: replace this comment with these lines in the right order.
//
//   return { ...DEFAULTS, ...(stored.settings ?? {}) };
// }
// async function loadSettings() {
//   const stored = await chrome.storage.local.get('settings');
