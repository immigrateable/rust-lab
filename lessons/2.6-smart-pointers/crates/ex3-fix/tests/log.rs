use smart_fix::{Player, new_log};

#[test]
fn players_share_the_log() {
    let log = new_log();
    let ana = Player::new("Ana", &log);
    let ben = Player::new("Ben", &log);
    ana.say("hi");
    ben.say("hello");
    assert_eq!(ana.last().as_deref(), Some("Ben: hello"));
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn last_of_an_empty_log() {
    let log = new_log();
    assert_eq!(Player::new("Ana", &log).last(), None);
}

#[test]
fn tally_counts_own_lines() {
    let log = new_log();
    let ana = Player::new("Ana", &log);
    let ben = Player::new("Ben", &log);
    ana.say("one");
    ben.say("two");
    ana.say("three");
    ana.tally();
    ben.tally();
    assert_eq!(ana.last().as_deref(), Some("Ben said 1"));
    assert_eq!(
        *log.borrow(),
        [
            "Ana: one",
            "Ben: two",
            "Ana: three",
            "Ana said 2",
            "Ben said 1"
        ]
    );
}
