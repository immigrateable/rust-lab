use variant::cue_count;

#[test]
fn reads_count() {
    assert_eq!(cue_count("COUNT=12\n1\n").ok(), Some(12));
}

#[test]
fn errors_with_context() {
    assert_eq!(cue_count("").unwrap_err().to_string(), "empty file");
    assert_eq!(
        cue_count("12").unwrap_err().to_string(),
        "expected COUNT= on line 1"
    );
    assert_eq!(
        format!("{:#}", cue_count("COUNT=x").unwrap_err()),
        "cue count line \"COUNT=x\": invalid digit found in string"
    );
}
