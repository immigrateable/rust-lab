use std::rc::Rc;
use variant::Group;

#[test]
fn tree_and_paths() {
    let root = Group::new("film");
    let act = Group::new("act1");
    let scene = Group::new("scene2");
    Group::adopt(&root, &act);
    Group::adopt(&act, &scene);
    Group::adopt(&root, &Group::new("act2"));
    assert_eq!(scene.path(), "film/act1/scene2");
    assert_eq!(scene.parent_name().as_deref(), Some("act1"));
    assert_eq!(root.parent_name(), None);
    assert_eq!(root.child_names(), ["act1", "act2"]);
}

#[test]
fn children_do_not_own_parents() {
    let root = Group::new("film");
    let act = Group::new("act1");
    Group::adopt(&root, &act);
    assert_eq!(Rc::strong_count(&root), 1);
    assert_eq!(Rc::strong_count(&act), 2);
    drop(root);
    assert_eq!(act.parent_name(), None);
    assert_eq!(act.path(), "act1");
    assert_eq!(Rc::strong_count(&act), 1);
}
