#[test]
fn both_modules_clean() {
    assert_eq!(variant::text::srt::line(" - hola "), "hola");
    assert_eq!(variant::vtt::cue("ANA", "- sí"), "<v ANA>sí");
}
