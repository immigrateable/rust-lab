# 3.3 Files, BufRead and paths

**TL;DR:** Every file operation returns `io::Result`, because files can be missing, locked or unreadable: pass errors up with `?` and match on `e.kind()` when one case (like NotFound) is fine. Read small files whole with `fs::read_to_string`, big ones line by line with `BufReader::lines()`. Write through `BufWriter`. Build paths with `Path` and `PathBuf` instead of string concatenation. Functions that take `impl BufRead` or `impl Write` can be tested without touching the disk.

## The idea

| JavaScript (Node) | Rust |
| --- | --- |
| `fs.readFileSync(p, 'utf8')` throws | `fs::read_to_string(p)?` returns `io::Result<String>` |
| `readline.createInterface(...)` | `BufReader::new(File::open(p)?).lines()` |
| `fs.writeFileSync(p, text)` | `fs::write(p, text)?` |
| `fs.appendFileSync` | `OpenOptions::new().append(true).create(true).open(p)?` |
| `path.join(dir, 'a.srt')` | `dir.join("a.srt")` |
| `path.extname(p)` | `p.extension()`, an `Option<&OsStr>` |
| `err.code === 'ENOENT'` | `e.kind() == io::ErrorKind::NotFound` |
| `fs.readdirSync(dir)` | `fs::read_dir(dir)?`, each entry an `io::Result<DirEntry>` |

## Worked example

```rust
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

// Works on a file, stdin, or a Cursor in tests.
pub fn count_cues<R: BufRead>(reader: R) -> io::Result<usize> {
    let mut count = 0;
    let mut in_block = false;
    for line in reader.lines() {
        let blank = line?.trim().is_empty();
        if !blank && !in_block {
            count += 1;
        }
        in_block = !blank;
    }
    Ok(count)
}

// The .srt files in a folder, sorted: read_dir has no order.
pub fn srt_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) == Some("srt") {
            out.push(path);
        }
    }
    out.sort();
    Ok(out)
}

pub fn write_report(dir: &Path, out: &Path) -> io::Result<()> {
    let mut w = BufWriter::new(File::create(out)?);
    for path in srt_files(dir)? {
        let n = count_cues(BufReader::new(File::open(&path)?))?;
        writeln!(w, "{}\t{n}", path.display())?;
    }
    w.flush() // report a failed final write instead of losing it on drop
}

// In a test, no files needed:
assert_eq!(count_cues(io::Cursor::new("1\n00:00\nHi\n\n2\n00:01\nBye\n")).unwrap(), 2);
```

<!-- second-example -->
Errors that say which file:

```rust
use std::fmt;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct FileError {
    pub path: PathBuf,
    pub source: io::Error,
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.source)
    }
}

impl std::error::Error for FileError {}

/// The settings text, or "" when there is no settings file yet.
pub fn read_settings(path: &Path) -> Result<String, FileError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(source) => Err(FileError { path: path.to_path_buf(), source }),
    }
}
```

Tests that need real files make their own folder under `std::env::temp_dir()` and remove it at the end.
