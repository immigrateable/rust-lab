//! 1.3-ex3 · Fix the bugs: one compile error, one logic bug.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Play,
    Pause,
    Seek { to_ms: u64 },
    End,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Player {
    Stopped,
    Playing { at_ms: u64 },
    Paused { at_ms: u64 },
}

/// The player's next state.
/// - End, from any state: Stopped.
/// - Stopped + Play: Playing at 0.
/// - Playing + Pause: Paused at the same position.
/// - Paused + Play: Playing at the same position.
/// - Seek while Playing: Playing at `to_ms`. Seek while Paused or Stopped: Paused at `to_ms`.
/// - Every other pair: unchanged.
pub fn next(p: Player, e: Event) -> Player {
    match (p, e) {
        (_, Event::End) => Player::Stopped,
        (Player::Stopped, Event::Play) => Player::Playing { at_ms: 0 },
        (Player::Playing { at_ms }, Event::Pause) => Player::Paused { at_ms },
        (Player::Paused { .. }, Event::Play) => Player::Playing { at_ms: 0 },
        (Player::Playing { .. }, Event::Seek { to_ms }) => Player::Playing { at_ms: to_ms },
        (Player::Paused { .. } | Player::Stopped, Event::Seek { to_ms }) => {
            Player::Paused { at_ms: to_ms }
        }
    }
}
