use variant::{Character, Narrator, Voice};

#[test]
fn narrator_keeps_default() {
    assert_eq!(Narrator.name(), "narrator");
    assert_eq!(Narrator.label(), "NARRATOR:");
}

#[test]
fn character_overrides() {
    let c = Character {
        name: "Ana".into(),
        actor: "Lucía Gil".into(),
    };
    assert_eq!(c.name(), "Ana");
    assert_eq!(c.label(), "Ana (Lucía Gil):");
}

struct Ñu;

impl Voice for Ñu {
    fn name(&self) -> String {
        "ñu".into()
    }
}

#[test]
fn default_works_for_new_types() {
    assert_eq!(Ñu.label(), "ÑU:");
}
