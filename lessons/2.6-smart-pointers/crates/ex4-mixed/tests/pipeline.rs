use smart_mixed::{MaxLen, Pipeline, Recorder, Upper};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn empty_pipeline_passes_lines() {
    assert_eq!(Pipeline::default().run(&["a", "b"]), ["a", "b"]);
}

#[test]
fn filters_run_in_order() {
    let p = Pipeline::default().with(MaxLen(5)).with(Upper);
    assert_eq!(p.run(&["hi", "too long", "héllo"]), ["HI", "HÉLLO"]);
}

#[test]
fn recorder_shares_what_it_saw() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let kept = {
        let p = Pipeline::default()
            .with(Upper)
            .with(Recorder {
                seen: Rc::clone(&seen),
            })
            .with(MaxLen(3));
        p.run(&["one", "three", "two"])
    };
    assert_eq!(kept, ["ONE", "TWO"]);
    assert_eq!(*seen.borrow(), ["ONE", "THREE", "TWO"]);
    assert_eq!(Rc::strong_count(&seen), 1);
}

#[test]
fn a_dropped_line_skips_later_filters() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let p = Pipeline::default().with(MaxLen(2)).with(Recorder {
        seen: Rc::clone(&seen),
    });
    assert_eq!(p.run(&["ok", "nope"]), ["ok"]);
    assert_eq!(*seen.borrow(), ["ok"]);
}
