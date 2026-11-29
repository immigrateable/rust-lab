# 5.3 Plugins, file access and permissions

**TL;DR:** Tauri 2 is locked down by default: a window can only call what a capability grants it. Plugins add features (dialogs, file system, updater) as crates you register with `.plugin(...)` and permit in `src-tauri/capabilities/*.json`. Your own commands are yours to secure: anything coming from the frontend is untrusted, so file names must be checked before they touch the disk. Keep app files in the app data folder.

## The idea

| Electron | Tauri 2 |
| --- | --- |
| `nodeIntegration`, contextIsolation flags | capabilities: per window, a list of allowed permissions |
| `require('fs')` in the renderer | no direct fs; your commands or the fs plugin, within scopes |
| `dialog.showOpenDialog` | `tauri-plugin-dialog`, permission `dialog:allow-open` |
| npm module for native features | a plugin: Rust crate + JS package + permissions |
| `app.getPath('userData')` | `app.path().app_data_dir()` |

```json
// src-tauri/capabilities/default.json
{
  "identifier": "default",
  "windows": ["main"],
  "permissions": ["core:default", "dialog:allow-open", "dialog:allow-save"]
}
```

## Worked example

```rust
use std::path::{Component, Path, PathBuf};

/// A file name from the frontend, made safe: no absolute paths, no `..`.
pub fn resolve_in(base: &Path, name: &str) -> Result<PathBuf, String> {
    let rel = Path::new(name);
    if rel.is_absolute() {
        return Err("absolute paths are not allowed".into());
    }
    if rel.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("`..` is not allowed".into());
    }
    Ok(base.join(rel))
}

pub struct Library(pub PathBuf);

pub mod commands {
    use super::*;
    use tauri::State;

    /// JS: invoke('read_sub', { name: 'film.srt' })
    #[tauri::command]
    pub fn read_sub(name: String, lib: State<'_, Library>) -> Result<String, String> {
        let path = resolve_in(&lib.0, &name)?;
        std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))
    }
}

pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    use tauri::Manager;
    builder
        .setup(|app| {
            let dir = app.path().app_data_dir()?.join("library");
            std::fs::create_dir_all(&dir)?;
            app.manage(Library(dir));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![commands::read_sub])
}
```

Symlinks can still lead out of the folder. For extra safety, `canonicalize` the joined path and check it `starts_with` the canonical base.

<!-- second-example -->
Your own plugin: a crate-sized feature with its own commands and state.

```rust
use std::sync::atomic::{AtomicU32, Ordering};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime, State};

#[derive(Default)]
pub struct Loads(AtomicU32);

mod commands {
    use super::*;

    /// JS: invoke('plugin:subs|count_cues', { text })
    #[tauri::command]
    pub fn count_cues(text: String, loads: State<'_, Loads>) -> usize {
        loads.0.fetch_add(1, Ordering::Relaxed);
        text.lines().filter(|l| l.contains("-->")).count()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("subs")
        .invoke_handler(tauri::generate_handler![commands::count_cues])
        .setup(|app, _api| {
            app.manage(Loads::default());
            Ok(())
        })
        .build()
}

// in the app: tauri::Builder::default().plugin(subs::init())
// and grant it in a capability: "permissions": ["core:default", "subs:default"]
```

Plugin commands go through the permission system, so the course tests plugin logic directly and the app wiring by building it.
