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

use trace_mixed::upper_dir;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn batch_with_logs() {
    let d = temp_dir("trace-batch");
    std::fs::write(d.join("a.txt"), "hello").unwrap();
    std::fs::write(d.join("b.txt"), "").unwrap();
    std::fs::write(d.join("c.txt"), [0xff, 0xfe]).unwrap();
    std::fs::write(d.join("d.srt"), "skip me").unwrap();
    let mut result = None;
    let logs = capture(|| result = Some(upper_dir(&d)));
    assert_eq!(result.unwrap().unwrap(), (1, 2));
    assert_eq!(std::fs::read_to_string(d.join("a.up")).unwrap(), "HELLO");
    let warn = line_with(&logs, "empty file");
    assert!(warn.contains("WARN") && warn.contains("b.txt"), "{warn}");
    let err = line_with(&logs, "read failed");
    assert!(
        err.contains("ERROR") && err.contains("c.txt") && err.contains("error="),
        "{err}"
    );
    let done = line_with(&logs, "done");
    assert!(
        done.contains("converted=1") && done.contains("skipped=2"),
        "{done}"
    );
    std::fs::remove_dir_all(&d).unwrap();
    assert!(upper_dir(&d).is_err());
}
