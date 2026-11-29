use life_parsons::{Line, parse_line};

#[test]
fn splits_and_trims() {
    assert_eq!(
        parse_line("Ana:  hello there "),
        Some(Line {
            speaker: "Ana",
            text: "hello there"
        })
    );
    assert_eq!(
        parse_line(" Ben :yes: really"),
        Some(Line {
            speaker: "Ben",
            text: "yes: really"
        })
    );
    assert_eq!(
        parse_line("Cy:"),
        Some(Line {
            speaker: "Cy",
            text: ""
        })
    );
}

#[test]
fn rejects_missing_colon_and_blank_speaker() {
    assert_eq!(parse_line("no colon here"), None);
    assert_eq!(parse_line(": hi"), None);
    assert_eq!(parse_line("   : hi"), None);
}

#[test]
fn fields_are_slices_of_the_input() {
    let raw = String::from("Ana: hi");
    let line = parse_line(&raw).unwrap();
    assert!(raw.as_ptr() <= line.text.as_ptr());
    assert!(line.text.as_ptr() < raw.as_ptr().wrapping_add(raw.len()));
}
