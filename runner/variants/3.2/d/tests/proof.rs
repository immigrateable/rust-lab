use clap::error::ErrorKind;
use variant::parse;

#[test]
fn in_range() {
    let a = parse(&["p"]).unwrap();
    assert_eq!((a.font_size, a.lines), (16, None));
    let a = parse(&["p", "--font-size", "72", "--lines", "3"]).unwrap();
    assert_eq!((a.font_size, a.lines), (72, Some(3)));
    assert_eq!(parse(&["p", "--font-size", "8"]).unwrap().font_size, 8);
}

#[test]
fn out_of_range() {
    for args in [
        ["p", "--font-size", "7"],
        ["p", "--font-size", "73"],
        ["p", "--lines", "0"],
        ["p", "--lines", "4"],
    ] {
        assert_eq!(
            parse(&args).err().map(|e| e.kind()),
            Some(ErrorKind::ValueValidation),
            "{args:?}"
        );
    }
}
