//! Prove 2.7 (variant c)

use serde_json::Value;

/// Every string value whose key is "text", at any depth, in document order (object keys in
/// the order they appear, arrays in order).
pub fn texts(v: &Value) -> Vec<&str> {
    todo!("{v}")
}

/// How many object keys there are in total, at any depth.
pub fn count_keys(v: &Value) -> usize {
    todo!("{v}")
}
