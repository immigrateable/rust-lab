use variant::{Kind, label, labels, name_or_label};

struct Style {
    tag: &'static str,
}

#[test]
fn labels_are_static() {
    let s = Style {
        tag: label(Kind::Sound),
    };
    assert_eq!(s.tag, "[sound]");
    assert_eq!(label(Kind::Dialogue), "Dialogue");
    assert_eq!(label(Kind::Song), "Song");
}

#[test]
fn name_wins_when_present() {
    let n = String::from("Narrator");
    assert_eq!(name_or_label(Some(&n), Kind::Dialogue), "Narrator");
    assert_eq!(name_or_label(Some(""), Kind::Song), "Song");
    assert_eq!(name_or_label(None, Kind::Sound), "[sound]");
}

#[test]
fn labels_outlive_the_kinds() {
    let all: Vec<&'static str> = {
        let kinds = vec![Kind::Song, Kind::Sound, Kind::Dialogue];
        labels(&kinds)
    };
    assert_eq!(all, ["Song", "[sound]", "Dialogue"]);
}
