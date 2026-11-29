# 5.2 App state and events

**TL;DR:** A Tauri app keeps backend state in managed values: `.manage(x)` once, then any command can take `State<'_, T>`. Commands run on many threads, so state uses `Mutex`, `RwLock` or atomics. To tell the frontend something changed, emit an event (`app.emit(name, payload)`) instead of making it poll. The frontend listens with `listen(name, ...)`; Rust code can listen too.

## The idea

| Web app | Tauri |
| --- | --- |
| a store module (Redux, Pinia) on the client | managed state in Rust: `State<'_, Mutex<Editor>>` |
| `fetch` to read it | a command that locks and returns a copy |
| WebSocket push from server | `app.emit("cues-changed", count)` |
| `socket.on('cues-changed', ...)` | `listen('cues-changed', (e) => ...)` from `@tauri-apps/api/event` |
| app startup code | `.setup(|app| { ...; Ok(()) })` |

## Worked example

```rust
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Runtime, State};

#[derive(Default)]
pub struct Editor {
    pub cues: Vec<String>,
}

pub mod commands {
    use super::*;

    /// JS: invoke('add_cue', { text }) gives the new count; emits "cues-changed" with it.
    #[tauri::command]
    pub fn add_cue<R: Runtime>(text: String, editor: State<'_, Mutex<Editor>>, app: AppHandle<R>) -> Result<usize, String> {
        let count = {
            let mut e = editor.lock().map_err(|e| e.to_string())?;
            e.cues.push(text);
            e.cues.len()
        }; // the lock ends here, before anyone reacts to the event
        app.emit("cues-changed", count).map_err(|e| e.to_string())?;
        Ok(count)
    }

    /// JS: invoke('cues') gives a copy of the list.
    #[tauri::command]
    pub fn cues(editor: State<'_, Mutex<Editor>>) -> Vec<String> {
        editor.lock().map(|e| e.cues.clone()).unwrap_or_default()
    }
}

pub fn setup<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
        .manage(Mutex::new(Editor::default()))
        .invoke_handler(tauri::generate_handler![commands::add_cue, commands::cues])
}
```

```js
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
await listen('cues-changed', (e) => { countLabel.textContent = e.payload; });
await invoke('add_cue', { text: 'Hello' });
```

`AppHandle<R>` and `State` parameters are filled in by Tauri; JS only passes `text`. Making the command generic over `R: Runtime` lets the same code run in tests on the mock runtime.

<!-- second-example -->
Startup work and backend listeners:

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use tauri::{Listener, Manager, Runtime};

pub struct Pings(pub AtomicU32);

pub fn setup<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.setup(|app| {
        app.manage(Pings(AtomicU32::new(0)));
        let handle = app.handle().clone();
        app.listen_any("ping", move |_event| {
            handle.state::<Pings>().0.fetch_add(1, Ordering::Relaxed);
        });
        Ok(())
    })
}
```

In tests, `testkit::tauri::app(setup)` builds the app on the mock runtime; `t.app.listen_any(...)` records events, and `t.app.emit(...)` sends them.
