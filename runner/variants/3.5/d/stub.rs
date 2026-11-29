//! Prove 3.5 (variant d)

use tokio::sync::mpsc::Sender;
use tokio::task::JoinHandle;

/// A sender for texts and a handle to the counting task. The task adds up the
/// whitespace-separated words of every text, and ends with the total once every sender is
/// dropped.
pub fn spawn_counter() -> (Sender<String>, JoinHandle<usize>) {
    todo!()
}
