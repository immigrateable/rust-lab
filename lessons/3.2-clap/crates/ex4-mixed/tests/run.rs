use cli_mixed::run;

const INPUT: &str = "1000 Hello there\n\n2500 Bye\n";

#[test]
fn count_and_shift() {
    assert_eq!(run(&["cues", "count"], INPUT), (0, "2\n".to_string()));
    assert_eq!(
        run(&["cues", "shift", "--by", "500"], INPUT),
        (0, "1500 Hello there\n3000 Bye\n".to_string())
    );
    assert_eq!(
        run(&["cues", "shift", "--by", "-1000"], INPUT),
        (0, "0 Hello there\n1500 Bye\n".to_string())
    );
    assert_eq!(run(&["cues", "count"], ""), (0, "0\n".to_string()));
}

#[test]
fn input_errors_exit_1() {
    assert_eq!(
        run(&["cues", "shift", "--by", "-1001"], INPUT),
        (1, "line 1: would be negative".to_string())
    );
    assert_eq!(
        run(&["cues", "count"], "1 a\n\nsoon b\n"),
        (1, "line 3: bad time".to_string())
    );
}

#[test]
fn argument_errors_exit_2() {
    let (code, out) = run(&["cues", "nope"], INPUT);
    assert_eq!(code, 2);
    assert!(out.contains("unrecognized subcommand"), "{out}");
    assert_eq!(run(&["cues", "shift"], INPUT).0, 2);
    assert_eq!(run(&["cues", "shift", "--by", "x"], INPUT).0, 2);
}

#[test]
fn help_exits_0() {
    let (code, out) = run(&["cues", "--help"], INPUT);
    assert_eq!(code, 0);
    assert!(out.contains("Count the cues"), "{out}");
    assert_eq!(run(&["cues", "--version"], INPUT).0, 0);
}
