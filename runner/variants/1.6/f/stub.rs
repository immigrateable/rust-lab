//! Prove 1.6 (variant f)
//!
//! `items` is an internal detail: code outside this crate must not touch it, but
//! `stats` still reads it. Add `pub fn count(&self) -> usize` to `Library`.

pub mod library {
    #[derive(Default)]
    pub struct Library {
        pub items: Vec<String>,
    }

    impl Library {
        pub fn new() -> Library {
            Library::default()
        }

        pub fn add(&mut self, title: &str) {
            self.items.push(title.into());
        }
    }
}

pub mod stats {
    use crate::library::Library;

    /// Length in bytes of the longest title, 0 when empty.
    pub fn longest(lib: &Library) -> usize {
        lib.items.iter().map(|s| s.len()).max().unwrap_or(0)
    }
}
