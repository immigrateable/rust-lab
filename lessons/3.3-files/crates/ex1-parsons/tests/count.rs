use files_parsons::count_text_lines;
use std::io::{BufReader, Cursor};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("rustdub-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn counts_from_memory() {
    assert_eq!(count_text_lines(Cursor::new("a\n\n  \nb\r\nc")).unwrap(), 3);
    assert_eq!(count_text_lines(Cursor::new("")).unwrap(), 0);
}

#[test]
fn counts_from_a_file() {
    let dir = temp_dir("count-file");
    let p = dir.join("a.srt");
    std::fs::write(&p, "1\n00:00:01,000 --> 00:00:02,000\nHi\n\n").unwrap();
    let n = count_text_lines(BufReader::new(std::fs::File::open(&p).unwrap())).unwrap();
    assert_eq!(n, 3);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bad_utf8_is_an_error() {
    assert!(count_text_lines(Cursor::new(vec![b'a', b'\n', 0xff, b'\n'])).is_err());
}
