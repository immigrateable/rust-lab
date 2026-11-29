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

use variant::load_all;

#[test]
fn keeps_going() {
    let load = |s: &str| {
        if s.starts_with('x') {
            Err(format!("{s} is broken"))
        } else {
            Ok(s.len())
        }
    };
    let mut t = 0;
    let logs = capture(|| t = load_all(&["ab", "xyz", "c", "xx"], load));
    assert_eq!(t, 3);
    let errs: Vec<&str> = logs.lines().filter(|l| l.contains("load failed")).collect();
    assert_eq!(errs.len(), 2, "{logs}");
    assert!(
        errs[0].contains("ERROR")
            && errs[0].contains("item=xyz")
            && errs[0].contains("error=xyz is broken"),
        "{}",
        errs[0]
    );
    let f = line_with(&logs, "finished");
    assert!(f.contains("loaded=2") && f.contains("failed=2"), "{f}");
}
