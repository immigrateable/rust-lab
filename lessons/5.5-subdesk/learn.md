# Project: SubDesk

**Goal.** Build SubDesk, a desktop subtitle editor over your `subcore`: open an SRT or VTT file, edit lines, shift timings, undo, and save in either format. The same `subcore` already runs in your CLI (phase 3) and your browser extension (phase 4); here it powers a native app.

You use phase 5: commands (5.1), state and events (5.2), confined file access and capabilities (5.3), and a release-ready config (5.4).

**What's given** in `lessons/5.5-subdesk/crates/subdesk/`: `src/main.rs` (runs the app), `build.rs`, `tauri.conf.json`, `capabilities/default.json`, an icon, and a small frontend in `dist/`. The tests build the real app shell, so these must keep compiling.

**What to write:** `src/lib.rs`, with `pub fn setup<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R>` that manages one document and registers these commands (JS names):

| Command | Does | Returns |
| --- | --- | --- |
| `open({ path })` | read and parse the file (format detected) | the cues |
| `cues()` | | the cues |
| `edit_text({ index, text })` | change one cue's text; `no cue <index>` when out of range | the cues |
| `shift({ ms })` | move every cue (times stop at 0) | the cues |
| `undo()` | restore the cues before the last change; `nothing to undo` | the cues |
| `save({ path?, format? })` | write to `path`, or to the opened file when missing (`no file to save to` if neither); format `srt`/`vtt`, or from the path's extension when missing | the path written |
| `summary()` | | `{ path, count, dirty }` |

Cues are subcore's (`{ startMs, endMs, text }`). Errors are strings: subcore's message for parse errors, `<path>: <io error>` for file errors. Opening a file clears the history and `dirty`; `edit_text`, `shift` and `undo` set `dirty`; `save` clears it. After every successful command that changes the document (open, edit, shift, undo, save), emit `doc-changed` with the summary. A failed command changes nothing and emits nothing.

**Check** with `cargo course check 5.5-subdesk --watch`. Your `subcore` must pass its own check first. **Run it** with `cargo install tauri-cli` and `cargo tauri dev` in the crate folder.
