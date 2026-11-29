use variant::{Cmd, parse};

#[test]
fn each_subcommand() {
    assert_eq!(
        parse(&["subtool", "convert", "a.srt", "--to", "vtt"]).unwrap(),
        Cmd::Convert {
            input: "a.srt".into(),
            to: "vtt".into()
        }
    );
    assert_eq!(
        parse(&["subtool", "shift", "--by", "-250", "a.srt"]).unwrap(),
        Cmd::Shift {
            input: "a.srt".into(),
            by: -250
        }
    );
    assert_eq!(
        parse(&["subtool", "info", "a", "b", "--json"]).unwrap(),
        Cmd::Info {
            inputs: vec!["a".into(), "b".into()],
            json: true
        }
    );
}

#[test]
fn errors() {
    assert!(parse(&["subtool"]).is_err());
    assert!(parse(&["subtool", "info"]).is_err());
    assert!(parse(&["subtool", "convert", "a"]).is_err());
    assert!(parse(&["subtool", "shift", "a", "--by", "soon"]).is_err());
}
