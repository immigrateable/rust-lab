use coll_group::group_by_speaker;

#[test]
fn groups_and_sorts() {
    let lines = [
        ("ZOE", "hola"),
        ("ANA", "¿qué?"),
        ("ZOE", "nada"),
        ("ANA", "vale"),
    ];
    let g = group_by_speaker(&lines);
    let speakers: Vec<&str> = g.keys().copied().collect();
    assert_eq!(speakers, ["ANA", "ZOE"]);
    assert_eq!(g["ANA"], ["¿qué?", "vale"]);
    assert_eq!(g["ZOE"], ["hola", "nada"]);
}

#[test]
fn empty() {
    assert!(group_by_speaker(&[]).is_empty());
}
