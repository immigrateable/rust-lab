# Project: subcore

**Goal.** Write `subcore`, the library every later phase builds on: the CLI in phase 3, the browser extension in phase 4 and the desktop app in phase 5 all call it. It reads and writes SRT and VTT subtitles, converts between them, shifts timings and finds the cue showing at a given moment.

You use every phase 2 skill: a `Format` trait with one type per format (2.1), `Box<dyn Format>` chosen at run time (2.6), iterators and closures to parse (2.3, 2.4), lifetimes on `at` (2.5), and serde for the JSON the browser will read (2.7). Errors are values (1.5).

**Rules.** `lessons/2.8-subcore/crates/subcore/src/lib.rs` has every public type and signature with `todo!()`. Keep the signatures; split the code into modules if you like (`mod srt;` and `pub use`). The tests are in `tests/`, one file per milestone. Run `cargo course check 2.8-subcore --watch` and work through them in order.

**Milestone 1: SRT** (`tests/srt.rs`). `Srt.parse` and `Srt.write`.

```text
1
00:00:01,000 --> 00:00:02,500
Hello
there

2
00:00:03,000 --> 00:00:04,000
Bye
```

- Blocks are separated by blank lines; Windows line endings and a leading BOM (`\u{feff}`) are allowed.
- A block is an index line, a timing line `HH:MM:SS,mmm --> HH:MM:SS,mmm`, then one or more text lines, joined with `\n`.
- Errors carry the 1-based line number of the bad line: `"bad index"` (the index line), `"bad timing"` (the timing line, also when the end is before the start, minutes or seconds are 60 or more, or any part has the wrong number of digits), `"no timing"` (a block with only an index line: the line after it), `"no text"` (the line after the timing).
- `write` numbers cues from 1, each block ends with `\n`, blocks are separated by one blank line.

**Milestone 2: VTT** (`tests/vtt.rs`). `Vtt.parse` and `Vtt.write`.

- The first line starts with `WEBVTT`, otherwise `"missing WEBVTT header"` at line 1. Header lines after it, up to the first blank line, are ignored.
- Blocks starting with `NOTE`, `STYLE` or `REGION` are skipped.
- A cue may have an identifier line before the timing line. Times use `.` before the milliseconds, and hours may be left out (`01:02.500`). Anything after the end time (cue settings like `align:start`) is ignored.
- `write` gives `WEBVTT\n`, then for each cue a blank line, `HH:MM:SS.mmm --> HH:MM:SS.mmm`, the text and `\n`.

**Milestone 3: tools** (`tests/tools.rs`). `format_for` (by name, any case), `detect` (VTT when the input starts with `WEBVTT`, after an optional BOM; SRT otherwise), `convert`, `shift` (negative offsets stop at 0) and `at` (the cue with `start_ms <= ms < end_ms`, borrowed from the slice).

**Milestone 4: JSON** (`tests/json.rs`). `to_json` and `from_json` with camelCase keys: `[{"startMs":1000,"endMs":2500,"text":"Hi"}]`. This is what the browser extension will receive.
