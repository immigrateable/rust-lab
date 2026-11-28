// Changing a field of a valid Cue from outside the crate
#[test]
fn change_field() {
    if let Some(mut c) = types_cue::Cue::new(1, 2, String::new()) {
        c.end_ms = 0;
    }
}
