// 4.7-ex2 · Fill the gap: fill in the three ___.

// The worker: answers "textAt" at once, and "setOffset" after saving it.
function textAt(ms) {
  return ms < 1000 ? 'Hello' : null;
}

chrome.runtime.onMessage.addListener((msg, _sender, reply) => {
  switch (msg.___) {
    case 'textAt':
      reply({ text: textAt(msg.ms) });
      return false;
    case 'setOffset':
      chrome.storage.___.set({ offsetMs: msg.ms }).then(() => reply({ ok: true }));
      return ___;
    default:
      reply({ error: 'unknown message ' + msg.type });
      return false;
  }
});
