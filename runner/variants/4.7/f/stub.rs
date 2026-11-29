//! Prove 4.7 (variant f)

use serde_json::Value;

/// Handlers get the whole message and return the reply.
pub type Handler = Box<dyn Fn(&Value) -> Value>;

#[derive(Default)]
pub struct Dispatcher {
    // your fields
}

impl Dispatcher {
    /// Registers `f` for messages whose "type" is `kind`; a second registration replaces the first.
    pub fn on(&mut self, kind: &str, f: Handler) {
        let _ = (kind, f);
        todo!()
    }

    /// The handler's reply; `{"error":"bad JSON"}` when `json` doesn't parse as an object with
    /// a string "type"; `{"error":"unknown type <t>"}` when no handler is registered.
    pub fn dispatch(&self, json: &str) -> Value {
        todo!("{json}")
    }
}
