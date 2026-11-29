//! Prove 3.4 (variant f)

/// A cache shared by threads (`&Cache` from several threads at once).
#[derive(Default)]
pub struct Cache {
    // your fields
}

impl Cache {
    /// The value for `key`; on the first request for it, `make()` builds it. `make` runs at
    /// most once per key, whatever the threads do.
    pub fn get_or_insert(&self, key: &str, make: impl FnOnce() -> String) -> String {
        let _ = make;
        todo!("{key}")
    }
}
