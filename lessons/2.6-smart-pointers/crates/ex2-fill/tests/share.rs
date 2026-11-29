use smart_fill::{Cue, Track, filtered, owners};
use std::rc::Rc;

fn cue(text: &str) -> Rc<Cue> {
    Rc::new(Cue {
        text: text.to_string(),
    })
}

#[test]
fn two_tracks_share_one_cue() {
    let hi = cue("hi");
    let mut a = Track::default();
    let mut b = Track::default();
    a.add(&hi);
    b.add(&hi);
    assert!(Rc::ptr_eq(&a.cues[0], &b.cues[0]));
    assert_eq!(owners(&hi), 3);
    drop(a);
    assert_eq!(owners(&hi), 2);
    assert_eq!(b.texts(), ["hi"]);
}

#[test]
fn filtered_shares_instead_of_copying() {
    let (one, two, three) = (cue("one"), cue("two"), cue("three"));
    let mut t = Track::default();
    for c in [&one, &two, &three] {
        t.add(c);
    }
    let f = filtered(&t, "o");
    assert_eq!(f.texts(), ["one", "two"]);
    assert!(Rc::ptr_eq(&f.cues[0], &one));
    assert_eq!(owners(&one), 3);
    assert_eq!(owners(&three), 2);
    assert!(filtered(&t, "zzz").texts().is_empty());
}
