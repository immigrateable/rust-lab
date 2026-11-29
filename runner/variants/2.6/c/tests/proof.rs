use std::rc::Rc;
use variant::assign;

#[test]
fn speakers_and_texts() {
    let out = assign(&["Ana", "Ben"], &[(0, "hi"), (1, "yo"), (0, "bye")]);
    let got: Vec<(&str, &str)> = out.iter().map(|l| (&*l.speaker, l.text.as_str())).collect();
    assert_eq!(got, [("Ana", "hi"), ("Ben", "yo"), ("Ana", "bye")]);
}

#[test]
fn one_name_shared_per_speaker() {
    let out = assign(
        &["Ana", "Ben"],
        &[(0, "hi"), (1, "yo"), (0, "bye"), (0, "again")],
    );
    assert!(Rc::ptr_eq(&out[0].speaker, &out[2].speaker));
    assert!(Rc::ptr_eq(&out[0].speaker, &out[3].speaker));
    assert!(!Rc::ptr_eq(&out[0].speaker, &out[1].speaker));
    assert_eq!(Rc::strong_count(&out[0].speaker), 3);
    assert_eq!(Rc::strong_count(&out[1].speaker), 1);
}

#[test]
fn no_lines() {
    assert!(assign(&["Ana"], &[]).is_empty());
}
