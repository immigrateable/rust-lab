# Project: subtool

**Goal.** Write `subtool`, a real command-line program over your `subcore` library: convert and shift files, inspect them, convert a whole folder in parallel, and download subtitles over HTTP. The tests build the binary and run it like a user would: arguments in, exit code, standard output, standard error and files out.

You use phase 3: clap (3.2), files and paths (3.3), threads (3.4), HTTP (3.6, with reqwest's blocking client), tracing (3.7), and your `subcore` from phase 2, which this crate depends on by path (a workspace, 3.1).

**Rules.** `src/main.rs` is done: it calls `subtool::run` and exits with its code. Write `run` in `src/lib.rs`. Check with `cargo course check 3.8-subtool --watch`. Your `subcore` must pass its own check first.

**Commands** (program name `subtool`, every command has `--help`):

| Command | Does |
| --- | --- |
| `convert <INPUT> --to <FORMAT> [-o <OUT>]` | Reads INPUT (format detected), writes it in FORMAT to OUT, or to standard output when there's no `-o` |
| `shift <INPUT> --by <MS> [-o <OUT>]` | Moves every cue by MS (may be negative, times stop at 0), keeps the format |
| `info <INPUT>...` | One line per file: `<path as given>: <srt or vtt>, <N> cues` |
| `batch <DIR> --to <FORMAT>` | Converts every `.srt` and `.vtt` file directly in DIR that isn't already in FORMAT, writing `<name>.<FORMAT>` next to it, one thread per file. Prints `converted <N>, failed <M>` |
| `fetch <URL> -o <OUT>` | Downloads URL, checks that it parses as SRT or VTT, saves it to OUT, prints `saved <N> cues to <OUT>` |

A global `-v`/`--verbose` turns logging up from warnings to debug. Logs go to standard error.

**Exit codes and errors.**

- 0: success, and also `--help` and `--version`.
- 2: bad arguments (clap's message on standard error).
- 1: anything else, with one line `error: <message>` on standard error. The message names the file when one is involved (`<path>: <reason>`). An unknown format gives subcore's `unknown format `ass``. A download that answers with a non-2xx status gives `server answered <code>`. `batch` with any failed file exits 1 with `error: converted <N>, failed <M>`, and logs each failure with `tracing::error!` (the file's path in it).
