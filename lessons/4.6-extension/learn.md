# 4.6 A Chrome extension (Manifest V3)

**TL;DR:** An extension is a folder with a `manifest.json` and files Chrome loads: a service worker (background logic, no DOM), content scripts (run inside matching pages, can touch the DOM), and an optional popup. In Manifest V3 the worker can be an ES module that imports your wasm package, provided the CSP allows `'wasm-unsafe-eval'`. Parts talk by messages. Load it unpacked from chrome://extensions while you develop.

## The idea

| Web app | Extension (MV3) |
| --- | --- |
| `index.html` + bundle | `manifest.json` tells Chrome what to load where |
| your page's JS | content script: runs in *other people's* pages (YouTube), isolated from their JS |
| a server | service worker: event-driven background code, may be stopped when idle |
| `fetch` to your API | `chrome.runtime.sendMessage` to the worker, which answers |
| localStorage | `chrome.storage.local` (next skill) |

```text
rustdub/
  manifest.json
  background.js      service worker: loads wasm, converts and looks up cues
  content.js         in the video page: draws the overlay, asks the worker
  pkg/rustdub.js     from wasm-pack build --target web
  pkg/rustdub_bg.wasm
```

## Worked example

```json
{
  "manifest_version": 3,
  "name": "RustDub",
  "version": "0.1.0",
  "action": { "default_title": "RustDub" },
  "background": { "service_worker": "background.js", "type": "module" },
  "content_scripts": [
    { "matches": ["https://www.youtube.com/*"], "js": ["content.js"] }
  ],
  "permissions": ["storage"],
  "host_permissions": ["https://www.youtube.com/*"],
  "content_security_policy": {
    "extension_pages": "script-src 'self' 'wasm-unsafe-eval'; object-src 'self'"
  },
  "web_accessible_resources": [
    { "resources": ["pkg/*"], "matches": ["https://www.youtube.com/*"] }
  ]
}
```

```js
// background.js (a module)
import init, { convert } from './pkg/rustdub.js';

const ready = init(); // start loading the wasm once

chrome.runtime.onMessage.addListener((msg, _sender, reply) => {
  ready.then(() => reply({ text: convert(msg.text, msg.to) }));
  return true; // we'll reply later
});
```

```js
// content.js (classic script, in the page)
chrome.runtime.sendMessage({ text: '1\n00:00:01,000 --> 00:00:02,000\nHi\n', to: 'vtt' })
  .then((answer) => console.log(answer.text));
```

The course can't drive a real Chrome in each check, so the tests read your manifest, run your JavaScript in Node with a stand-in `chrome` object, and check the wiring. Load the folder in Chrome yourself to see it live.

<!-- second-example -->
Checking manifests from Rust with serde: a small linter you can run before every release.

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct Manifest {
    manifest_version: u8,
    version: String,
    background: Option<Background>,
    #[serde(default)]
    content_scripts: Vec<ContentScript>,
}

#[derive(Deserialize)]
struct Background {
    service_worker: Option<String>,
    scripts: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct ContentScript {
    matches: Vec<String>,
}

pub fn problems(json: &str) -> Vec<String> {
    let m: Manifest = match serde_json::from_str(json) {
        Ok(m) => m,
        Err(e) => return vec![format!("not a manifest: {e}")],
    };
    let mut out = Vec::new();
    if m.manifest_version != 3 {
        out.push("manifest_version must be 3".into());
    }
    if m.background.as_ref().is_some_and(|b| b.scripts.is_some() || b.service_worker.is_none()) {
        out.push("background needs service_worker, not scripts".into());
    }
    if m.content_scripts.iter().any(|c| c.matches.is_empty()) {
        out.push("every content script needs matches".into());
    }
    if m.version.is_empty() {
        out.push("version is empty".into());
    }
    out
}
```
