# 5.1 Tauri commands

**TL;DR:** Tauri builds desktop apps with a web frontend and a Rust backend, using the OS's own webview instead of shipping Chrome. The frontend calls Rust through commands: functions marked `#[tauri::command]`, registered with `generate_handler!`, called from JS with `invoke(name, args)`. Arguments and results travel as JSON, so they use serde; errors must be serializable too. Keep commands thin and your logic in plain Rust (like `subcore`).

## The idea

| Electron / web | Tauri |
| --- | --- |
| Node backend in the main process | Rust backend in `src-tauri/` |
| `ipcRenderer.invoke('shift', args)` | `invoke('shift', { offsetMs: -500 })` from `@tauri-apps/api/core` |
| `ipcMain.handle('shift', fn)` | `#[tauri::command] fn shift(offset_ms: i64)` + `generate_handler!` |
| bundled Chromium (100+ MB) | system webview (a few MB) |
| errors thrown in Node | `Err(e)` rejects the promise, `e` serialized |

A Tauri 2 project:

```text
my-app/
  src/                  frontend (index.html, main.js)
  src-tauri/
    Cargo.toml          tauri, tauri-build, serde ...
    build.rs            tauri_build::build()
    tauri.conf.json     name, identifier, windows, bundle
    capabilities/       which commands and plugins each window may use
    src/lib.rs          commands and setup
    src/main.rs         runs the app
```

`cargo install tauri-cli` then `cargo tauri dev` runs it with live reload.

## Worked example

```rust
// src-tauri/src/lib.rs
pub mod commands {
    use serde::{Deserialize, Serialize};

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct Stats {
        pub cue_count: usize,
        pub words: usize,
    }

    /// JS: await invoke('stats', { text })
    #[tauri::command]
    pub fn stats(text: String) -> Stats {
        Stats {
            cue_count: text.lines().filter(|l| l.contains("-->")).count(),
            words: text.split_whitespace().count(),
        }
    }

    /// JS: await invoke('shift', { text, offsetMs: -500 }); rejects with a message on bad input.
    #[tauri::command]
    pub fn shift(text: String, offset_ms: i64) -> Result<String, String> {
        let format = subcore::detect(&text);
        let mut cues = format.parse(&text).map_err(|e| e.to_string())?;
        subcore::shift(&mut cues, offset_ms);
        Ok(format.write(&cues))
    }

    #[derive(Deserialize)]
    pub struct Job {
        pub text: String,
        pub to: String,
    }

    /// Long work: async, so the window stays responsive. JS: invoke('convert', { job: {text, to} })
    #[tauri::command]
    pub async fn convert(job: Job) -> Result<String, String> {
        subcore::convert(&job.text, &job.to).map_err(|e| e.to_string())
    }
}

/// Generic over the runtime so tests can use the mock one.
pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        commands::stats,
        commands::shift,
        commands::convert
    ])
}
```

```rust
// src-tauri/src/main.rs
fn main() {
    my_app::setup(tauri::Builder::default())
        .run(tauri::generate_context!())
        .expect("error while running the app");
}
```

```js
// frontend
import { invoke } from '@tauri-apps/api/core';
const s = await invoke('stats', { text });
try { await invoke('shift', { text, offsetMs: -500 }); } catch (msg) { alert(msg); }
```

<!-- second-example -->
Testing commands the way JS calls them, with the course's helper over `tauri::test`:

```rust
use serde_json::json;

#[test]
fn shift_from_js() {
    let t = testkit::tauri::app(my_app::setup);   // mock runtime, no window on screen
    let out = t.invoke("shift", json!({ "text": "1\n00:00:01,000 --> 00:00:02,000\nHi\n", "offsetMs": 500 }));
    assert!(out.unwrap().as_str().unwrap().contains("00:00:01,500"));
    assert_eq!(t.invoke("shift", json!({ "text": "nope", "offsetMs": 0 })), Err(json!("line 1: bad index")));
    assert!(t.invoke("missing", json!({})).is_err()); // not registered
}
```

A command's error type must implement `Serialize`. For your own error enums, serialize the message:

```rust
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("file {0} not found")]
    NotFound(String),
}

impl serde::Serialize for Error {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}
```
