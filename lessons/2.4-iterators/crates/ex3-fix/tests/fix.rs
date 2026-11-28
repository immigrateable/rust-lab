use iter_fix::{Cue, gaps, parse_starts};

#[test]
fn parses_and_skips_blanks() {
    assert_eq!(
        parse_starts("0\n\n 1500 \n3000\n"),
        Ok(vec![0, 1_500, 3_000])
    );
    assert_eq!(parse_starts(""), Ok(vec![]));
}

#[test]
fn bad_line_is_an_error() {
    assert!(parse_starts("0\nabc\n100").is_err());
    assert!(parse_starts("-5").is_err());
}

fn cue(start_ms: u64, end_ms: u64) -> Cue {
    Cue { start_ms, end_ms }
}

#[test]
fn gaps_between_neighbours() {
    let cues = [
        cue(0, 1_000),
        cue(1_500, 2_000),
        cue(1_800, 3_000),
        cue(3_000, 3_500),
    ];
    assert_eq!(gaps(&cues), [500, 0, 0]);
    assert_eq!(gaps(&[cue(0, 10)]), Vec::<u64>::new());
    assert!(gaps(&[]).is_empty());
}
