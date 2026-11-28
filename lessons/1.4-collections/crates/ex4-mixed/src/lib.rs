//! 1.4-ex4

/// Moves the first `n` cues to the end of the playlist, keeping their order.
/// `n` may be larger than the playlist. No cue may be copied.
pub fn rotate(playlist: &mut Vec<String>, n: usize) {
    for _ in 0..n {
        let first = playlist[0];
        playlist.remove(0);
        playlist.push(first);
    }
}
