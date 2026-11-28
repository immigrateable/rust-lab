use variant::{Command, parse_command};

#[test]
fn commands() {
    assert_eq!(parse_command(" seek 90 "), Some(Command::Seek { to_s: 90 }));
    assert_eq!(
        parse_command("speed 150"),
        Some(Command::Speed { percent: 150 })
    );
    assert_eq!(parse_command("mute"), Some(Command::Mute));
}

#[test]
fn rejects() {
    assert_eq!(parse_command("speed 20"), None);
    assert_eq!(parse_command("seek soon"), None);
    assert_eq!(parse_command("jump 3"), None);
    assert_eq!(parse_command(""), None);
}
