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

use variant::check_gap;

fn logged(a: i64, b: i64) -> (i64, String) {
    let mut g = 0;
    let logs = capture(|| g = check_gap(a, b));
    (g, logs)
}

#[test]
fn levels() {
    let (g, logs) = logged(1_000, 800);
    assert_eq!(g, -200);
    let l = line_with(&logs, "overlap");
    assert!(l.contains("ERROR") && l.contains("overlap_ms=200"), "{l}");

    let (g, logs) = logged(0, 6_000);
    assert_eq!(g, 6_000);
    assert!(line_with(&logs, "long gap").contains("WARN"));

    let (_, logs) = logged(0, 5_000);
    let l = line_with(&logs, "gap ok");
    assert!(l.contains("TRACE") && l.contains("gap_ms=5000"), "{l}");
}
