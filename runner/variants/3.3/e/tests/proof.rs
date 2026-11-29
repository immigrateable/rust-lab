use std::io::{self, Cursor, Write};
use variant::number_lines;

#[test]
fn numbers() {
    let mut out = Vec::new();
    assert_eq!(number_lines(Cursor::new("a\n\nb"), &mut out).unwrap(), 3);
    assert_eq!(String::from_utf8(out).unwrap(), "1: a\n2: \n3: b\n");
    let mut out = Vec::new();
    assert_eq!(number_lines(Cursor::new(""), &mut out).unwrap(), 0);
    assert!(out.is_empty());
}

struct Broken;
impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("disk full"))
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn errors_from_both_sides() {
    assert!(number_lines(Cursor::new("a\n"), Broken).is_err());
    assert!(number_lines(Cursor::new(vec![0xff]), Vec::new()).is_err());
}
