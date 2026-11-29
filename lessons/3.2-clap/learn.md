# 3.2 A CLI with clap

**TL;DR:** clap turns a struct into a command-line parser. Derive `Parser`, describe each field with `#[arg(...)]`, and doc comments become the help text. Subcommands are an enum deriving `Subcommand`; fixed choices are an enum deriving `ValueEnum`. In tests, call `try_parse_from` with a list of strings: it returns a `Result` instead of exiting the process.

## The idea

| JavaScript (commander / yargs) | Rust (clap derive) |
| --- | --- |
| `.option('-o, --output <file>')` | `#[arg(short, long)] output: Option<String>` |
| `.option('--speed <n>', 'speed', 1)` | `#[arg(long, default_value_t = 1.0)] speed: f64` |
| `.argument('<input>')` | a field with no `#[arg]`: `input: String` (positional) |
| `.command('shift')` | `#[derive(Subcommand)] enum Cmd { Shift { ... } }` |
| `.choices(['srt', 'vtt'])` | `#[derive(ValueEnum)] enum Format { Srt, Vtt }` |
| `--help` text in strings | `///` doc comments |
| values are strings you convert | fields are typed; a bad value is a clear error |

Cargo.toml: `clap = { version = "4", features = ["derive"] }`.

## Worked example

```rust
use clap::{Parser, Subcommand, ValueEnum};

/// Fix and convert subtitle files.
#[derive(Parser, Debug)]
#[command(name = "subtool", version, about)]
pub struct Cli {
    /// Print what happens.
    #[arg(short, long)]
    pub verbose: bool,
    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Subcommand, Debug)]
pub enum Cmd {
    /// Move every cue by some milliseconds.
    Shift {
        /// The file to change.
        input: String,
        /// Milliseconds, may be negative.
        #[arg(long, allow_negative_numbers = true)]
        by: i64,
    },
    /// Write the file in another format.
    Convert {
        input: String,
        #[arg(short, long, value_enum, default_value_t = Format::Vtt)]
        to: Format,
        /// Standard output when missing.
        #[arg(short, long)]
        output: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, ValueEnum)]
pub enum Format {
    Srt,
    Vtt,
}

// In main: `let cli = Cli::parse();` prints errors and exits by itself.
// In tests: try_parse_from, the first item is the program name.
let cli = Cli::try_parse_from(["subtool", "shift", "a.srt", "--by", "-500"]).unwrap();
assert!(matches!(cli.cmd, Cmd::Shift { by: -500, .. }));

let err = Cli::try_parse_from(["subtool", "convert", "a.srt", "--to", "ass"]).unwrap_err();
assert_eq!(err.kind(), clap::error::ErrorKind::InvalidValue);
```

`subtool --help` and `subtool shift --help` are generated from the doc comments. `Cli::command().debug_assert()` checks the definition itself (for example, two arguments wanting `-o`); clap runs it in debug builds anyway.

<!-- second-example -->
Exit codes and your own value parser:

```rust
use clap::{Parser, error::ErrorKind};
use std::process::ExitCode;

/// "1.5s", "500ms" or "2m" to milliseconds.
fn parse_duration(s: &str) -> Result<u64, String> {
    let (num, unit) = s
        .find(|c: char| c.is_ascii_alphabetic())
        .map(|i| s.split_at(i))
        .ok_or("add a unit: ms, s or m")?;
    let n: f64 = num.parse().map_err(|_| format!("bad number `{num}`"))?;
    let scale = match unit {
        "ms" => 1.0,
        "s" => 1_000.0,
        "m" => 60_000.0,
        _ => return Err(format!("unknown unit `{unit}`")),
    };
    Ok((n * scale).round() as u64)
}

#[derive(Parser)]
struct Args {
    #[arg(long, value_parser = parse_duration)]
    delay: u64,
    #[arg(long, value_parser = clap::value_parser!(u8).range(8..=72))]
    font_size: Option<u8>,
}

fn main() -> ExitCode {
    let args = match Args::try_parse() {
        Ok(a) => a,
        Err(e) => {
            let _ = e.print(); // help and version are "errors" too
            return match e.kind() {
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => ExitCode::SUCCESS,
                _ => ExitCode::from(2),
            };
        }
    };
    println!("delay {} ms", args.delay);
    ExitCode::SUCCESS
}
```
