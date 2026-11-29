use cli_parsons::describe;

#[test]
fn subcommands() {
    assert_eq!(
        describe(&["subtool", "shift", "--by", "-500"]).unwrap(),
        "shift by -500 ms"
    );
    assert_eq!(describe(&["subtool", "info"]).unwrap(), "info");
}

#[test]
fn errors_come_back() {
    assert!(describe(&["subtool", "nope"]).is_err());
    assert!(describe(&["subtool", "shift"]).is_err());
}
