//! Prove 4.7 (variant e)

use serde_json::{Map, Value};

/// For every key in either object whose value differs: `{ "oldValue": old, "newValue": new }`,
/// leaving out oldValue when the key is new and newValue when it was removed.
pub fn changes(old: &Map<String, Value>, new: &Map<String, Value>) -> Map<String, Value> {
    todo!("{} {}", old.len(), new.len())
}
