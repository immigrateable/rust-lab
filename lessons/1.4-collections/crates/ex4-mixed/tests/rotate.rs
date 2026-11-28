use coll_rotate::rotate;

fn list() -> Vec<String> {
    ["a", "b", "c"].map(String::from).to_vec()
}

#[test]
fn rotates() {
    let mut p = list();
    rotate(&mut p, 1);
    assert_eq!(p, ["b", "c", "a"]);
}

#[test]
fn bigger_than_len_and_empty() {
    let mut p = list();
    rotate(&mut p, 5);
    assert_eq!(p, ["c", "a", "b"]);
    let mut empty: Vec<String> = Vec::new();
    rotate(&mut empty, 3);
    assert!(empty.is_empty());
}

#[test]
fn moves_not_copies() {
    let mut p = list();
    let a = p[0].as_ptr();
    rotate(&mut p, 1);
    assert_eq!(p[2].as_ptr(), a);
}
