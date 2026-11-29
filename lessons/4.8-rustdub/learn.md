# Project: the RustDub extension

**Goal.** Ship RustDub: a Chrome extension that shows your own subtitles over any video on YouTube, with timing and conversion done by your `subcore`, compiled to WebAssembly. You load a subtitle file from the popup; the service worker parses it in Rust; the content script draws the current line over the video and can nudge the timing.

You use phase 4: wasm-bindgen exports (4.1), errors across the boundary (4.2), DOM work kept thin (4.3), fast lookups (4.5), MV3 (4.6) and messaging and storage (4.7), all on top of `subcore` (2.8).

**What to build** in `lessons/4.8-rustdub/crates/rustdub/`:

1. `src/lib.rs`, the wasm API (the tests call it natively, then again through Node from the real .wasm):
   - `#[wasm_bindgen] pub struct Track` with `Track::parse(text)` (JS: `Track.parse`, a static method returning `Result<Track, String>`, the error being subcore's message), `text_at(ms: f64) -> Option<String>` (JS: `textAt`), `shift(&mut self, ms: i32)`, `to_format(&self, name: &str) -> Result<String, String>` (JS: `toFormat`) and a `count` getter.
   - `#[wasm_bindgen] pub fn convert(text: &str, to: &str) -> Result<String, String>`.
2. `ext/manifest.json`: MV3, a module service worker `background.js`, the content script `content.js` on `https://www.youtube.com/*`, an action with `default_popup` `popup.html`, the `storage` permission, the wasm CSP, and `pkg/*` web-accessible for YouTube.
3. `ext/background.js`: imports `init, { Track }` from `./pkg/rustdub.js`, calls `init()` once, holds the loaded track, and answers messages (always `return true` and reply when done):
   - `{type: "load", text}`: parse it; reply `{count}` or `{error}`. A failed load keeps the previous track.
   - `{type: "textAt", ms}`: reply `{text}` (null when nothing shows or nothing is loaded).
   - `{type: "shift", ms}`: shift the track, add `ms` to the stored `offsetMs` in `chrome.storage.local` (starting from 0), reply `{offsetMs}`.
4. `ext/content.js`: a classic script with `function attach(video, doc)` that creates a `div` with class `rustdub-caption`, appends it to the video's parent, and on every `timeupdate` asks the worker for `textAt` (ms = round(currentTime * 1000)) and puts the text (or "") into the div. It returns the div. At the end: `const v = document.querySelector('video'); if (v) attach(v, document);`.
5. `ext/popup.html` and `ext/popup.js`: a file input; on change, read the file's text and send `{type: "load", text}`; show the reply.

**Check** with `cargo course check 4.8-rustdub --watch`. It runs the Rust API tests, builds for wasm32, then builds the real package with wasm-bindgen and runs `background.js` and `content.js` in Node against it (stand-ins for `chrome` and the page). Your `subcore` must pass its own check first.

**Try it for real.** Build the web package into `ext/pkg` (`wasm-pack build --target web --out-dir ext/pkg`), open chrome://extensions, turn on Developer mode, Load unpacked, choose `ext/`, open a YouTube video, load an .srt from the popup.
