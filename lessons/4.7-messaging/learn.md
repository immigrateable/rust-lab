# 4.7 Messaging and chrome.storage

**TL;DR:** The parts of an extension don't share memory. They send messages: a content script calls `chrome.runtime.sendMessage(msg)` and awaits the reply; the service worker answers in an `onMessage` listener. Persistent state lives in `chrome.storage.local`, which every part can read and write, and which fires `onChanged` so all parts stay in sync. Everything is asynchronous: await it. Give messages a `type`, and in Rust model them as a tagged enum.

## The idea

| Web app habit | Extension |
| --- | --- |
| call a function in another module | `await chrome.runtime.sendMessage({ type: 'textAt', ms })` |
| export a function | `chrome.runtime.onMessage.addListener((msg, sender, reply) => ...)` |
| `localStorage.getItem` (sync) | `await chrome.storage.local.get('settings')` (async, an object of keys) |
| state in a variable | state in storage; listen with `chrome.storage.onChanged` |
| one global store | the worker can be stopped any time; reload state from storage when it starts |

## Worked example

```js
// background.js: the worker answers typed messages.
const DEFAULTS = { offsetMs: 0, fontSize: 24, enabled: true };

chrome.runtime.onMessage.addListener((msg, _sender, reply) => {
  switch (msg.type) {
    case 'getSettings':
      loadSettings().then(reply);
      return true;                       // reply comes later
    case 'setOffset':
      loadSettings()
        .then((s) => chrome.storage.local.set({ settings: { ...s, offsetMs: msg.ms } }))
        .then(() => reply({ ok: true }));
      return true;
    default:
      reply({ error: 'unknown message ' + msg.type });
      return false;
  }
});

async function loadSettings() {
  const { settings } = await chrome.storage.local.get('settings');
  return { ...DEFAULTS, ...settings };   // old saves miss new keys: defaults fill them
}
```

```js
// content.js: ask once, then follow changes.
async function start() {
  let settings = await chrome.runtime.sendMessage({ type: 'getSettings' });
  chrome.storage.onChanged.addListener((changes, area) => {
    if (area === 'local' && changes.settings) settings = changes.settings.newValue;
  });
  return settings;
}
```

Tests in this skill run your scripts in Node with stand-ins for `chrome.runtime` and `chrome.storage` that behave like Chrome's.

<!-- second-example -->
The same protocol in Rust, for logic that lives in the wasm side:

```rust
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Msg {
    TextAt { ms: u32 },
    SetOffset { ms: i32 },
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum Reply {
    Text { text: Option<String> },
    Ok { ok: bool },
    Error { error: String },
}

pub struct State {
    pub offset_ms: i32,
    pub cues: Vec<(u32, u32, String)>,
}

pub fn handle(json: &str, state: &mut State) -> String {
    let reply = match serde_json::from_str::<Msg>(json) {
        Ok(Msg::TextAt { ms }) => {
            let t = ms.saturating_add_signed(-state.offset_ms);
            let text = state.cues.iter().find(|c| c.0 <= t && t < c.1).map(|c| c.2.clone());
            Reply::Text { text }
        }
        Ok(Msg::SetOffset { ms }) => {
            state.offset_ms = ms;
            Reply::Ok { ok: true }
        }
        Err(e) => Reply::Error { error: e.to_string() },
    };
    serde_json::to_string(&reply).unwrap()
}
```
