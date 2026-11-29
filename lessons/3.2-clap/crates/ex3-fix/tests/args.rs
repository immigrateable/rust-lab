use clap::CommandFactory;
use cli_fix::{Args, parse};

#[test]
fn definition_is_valid() {
    Args::command().debug_assert();
}

#[test]
fn positive_and_output() {
    let a = parse(&["shift", "--offset", "250", "-o", "out.srt", "in.srt"]).unwrap();
    assert_eq!(
        (a.offset, a.output.as_deref(), a.input.as_str()),
        (250, Some("out.srt"), "in.srt")
    );
}

#[test]
fn negative_offsets() {
    assert_eq!(
        parse(&["shift", "--offset", "-500", "in.srt"])
            .unwrap()
            .offset,
        -500
    );
    assert_eq!(
        parse(&["shift", "-b", "-20", "in.srt"]).unwrap().offset,
        -20
    );
}
