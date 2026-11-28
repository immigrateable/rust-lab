use types_player::{Event, Player, next};

#[test]
fn play_pause_resume_keeps_position() {
    let p = next(Player::Stopped, Event::Play);
    let p = next(p, Event::Seek { to_ms: 4200 });
    let p = next(p, Event::Pause);
    assert_eq!(p, Player::Paused { at_ms: 4200 });
    assert_eq!(next(p, Event::Play), Player::Playing { at_ms: 4200 });
}

#[test]
fn seek_while_stopped_pauses_there() {
    assert_eq!(
        next(Player::Stopped, Event::Seek { to_ms: 10 }),
        Player::Paused { at_ms: 10 }
    );
}

#[test]
fn end_stops() {
    assert_eq!(
        next(Player::Playing { at_ms: 5 }, Event::End),
        Player::Stopped
    );
}

#[test]
fn other_pairs_unchanged() {
    let p = Player::Playing { at_ms: 7 };
    assert_eq!(next(p, Event::Play), p);
    assert_eq!(next(Player::Stopped, Event::Pause), Player::Stopped);
}
