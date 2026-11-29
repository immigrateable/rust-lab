// 4.7-ex3 · Fix the bug: two bugs, see the task.
let settings = { fontSize: 24 };

function currentSettings() {
  return settings;
}

chrome.storage.onChanged.addListener((changes, area) => {
  if (area === 'local') settings = changes.settings;
});

function caption(ms) {
  const reply = chrome.runtime.sendMessage({ type: 'textAt', ms });
  return reply.text ?? '';
}
