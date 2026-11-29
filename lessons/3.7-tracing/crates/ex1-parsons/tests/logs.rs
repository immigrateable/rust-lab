use std::io::Write;
use std::sync::{Arc, Mutex};

struct Buf(Arc<Mutex<Vec<u8>>>);

impl Write for Buf {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Everything `f` logs at any level, as plain text lines.
fn capture(f: impl FnOnce()) -> String {
    let buf = Arc::new(Mutex::new(Vec::new()));
    let w = Arc::clone(&buf);
    let sub = tracing_subscriber::fmt()
        .with_writer(move || Buf(Arc::clone(&w)))
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .with_max_level(tracing::Level::TRACE)
        .finish();
    tracing::subscriber::with_default(sub, f);
    String::from_utf8(buf.lock().unwrap().clone()).unwrap()
}

/// The first captured line containing `needle`, or a failure listing everything captured.
fn line_with<'a>(logs: &'a str, needle: &str) -> &'a str {
    logs.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("no log line contains {needle:?}; captured:\n{logs}"))
}

use trace_parsons::convert;

#[test]
fn logs_count_with_span() {
    let mut n = 0;
    let logs = capture(|| {
        n = convert(
            "a.srt",
            "1\n00:00 --> 00:01\nHi\n\n2\n00:02 --> 00:03\nBye\n",
        )
    });
    assert_eq!(n, 2);
    let line = line_with(&logs, "converted");
    assert!(
        line.contains("INFO") && line.contains("cues=2") && line.contains("a.srt"),
        "{line}"
    );
    assert!(!logs.contains("WARN"), "{logs}");
}

#[test]
fn warns_when_empty() {
    let logs = capture(|| {
        convert("b.srt", "nothing here");
    });
    let warn = line_with(&logs, "no cues found");
    assert!(warn.contains("WARN") && warn.contains("b.srt"), "{warn}");
    assert!(line_with(&logs, "converted").contains("cues=0"));
}
