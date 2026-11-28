use mod_render::{Line, render};

fn dialogue(speaker: &str, text: &str) -> Line {
    Line::Dialogue {
        speaker: speaker.to_string(),
        text: text.to_string(),
    }
}

#[test]
fn renders_all_kinds() {
    assert_eq!(render(&dialogue("ANA", "hola")), "ANA: hola");
    assert_eq!(render(&dialogue("", "hola")), "hola");
    assert_eq!(
        render(&Line::Sound("door slams".to_string())),
        "[door slams]"
    );
    assert_eq!(render(&Line::Blank), "");
}
