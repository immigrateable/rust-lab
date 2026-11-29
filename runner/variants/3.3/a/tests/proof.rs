use std::io::Cursor;
use variant::last_lines;

#[test]
fn tail() {
    let text = "1\n2\n3\n4\n5\n";
    assert_eq!(last_lines(Cursor::new(text), 2).unwrap(), ["4", "5"]);
    assert_eq!(
        last_lines(Cursor::new(text), 9).unwrap(),
        ["1", "2", "3", "4", "5"]
    );
    assert!(last_lines(Cursor::new(text), 0).unwrap().is_empty());
    assert!(last_lines(Cursor::new(""), 3).unwrap().is_empty());
}

#[test]
fn big_input() {
    let text: String = (0..100_000).map(|i| format!("line {i}\n")).collect();
    assert_eq!(last_lines(Cursor::new(text), 1).unwrap(), ["line 99999"]);
}

#[test]
fn errors() {
    assert!(last_lines(Cursor::new(vec![0xff, b'\n']), 1).is_err());
}
