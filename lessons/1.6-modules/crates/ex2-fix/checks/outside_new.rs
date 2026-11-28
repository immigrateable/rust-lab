// Calling Cue::new from outside the crate, skipping parse_line
#[test]
fn outside_new() {
    let _ = mod_visibility::cue::Cue::new(1, "x");
}
