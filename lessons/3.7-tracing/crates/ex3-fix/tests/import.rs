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

use trace_fix::{Cue, Track, import};

#[test]
fn warns_with_index_and_lang() {
    let t = Track {
        lang: "de".into(),
        cues: vec![
            Cue {
                start_ms: 0,
                end_ms: 10,
            },
            Cue {
                start_ms: 50,
                end_ms: 20,
            },
            Cue {
                start_ms: 60,
                end_ms: 70,
            },
        ],
    };
    let mut n = 0;
    let logs = capture(|| n = import(&t));
    assert_eq!(n, 2);
    let w = line_with(&logs, "skipping cue");
    assert!(
        w.contains("WARN") && w.contains("index=1") && w.contains("lang=de"),
        "{w}"
    );
}
