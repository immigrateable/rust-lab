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

use std::path::Path;
use trace_fill::report;

#[test]
fn fields_and_levels() {
    let logs = capture(|| report(Path::new("film/a.srt"), 3, Some(-500)));
    let loaded = line_with(&logs, "loaded");
    assert!(loaded.contains("INFO"), "{loaded}");
    assert!(
        loaded.contains("path=film/a.srt"),
        "Display form, no quotes: {loaded}"
    );
    assert!(
        loaded.contains("cues=3") && loaded.contains("offset=Some(-500)"),
        "{loaded}"
    );
    assert!(line_with(&logs, "details").contains("DEBUG"));
}
