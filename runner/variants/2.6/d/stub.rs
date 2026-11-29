//! Prove 2.6 (variant d)

#[derive(Clone)]
pub struct Sender {
    // your fields
}

pub struct Inbox {
    // your fields
}

/// A connected Sender and Inbox.
pub fn channel() -> (Sender, Inbox) {
    todo!()
}

impl Sender {
    /// Queues `text` for the Inbox.
    pub fn send(&self, text: &str) {
        todo!("{text}")
    }
}

impl Inbox {
    /// Everything sent so far that wasn't taken yet, oldest first. Leaves the inbox empty.
    pub fn take(&self) -> Vec<String> {
        todo!()
    }
}
