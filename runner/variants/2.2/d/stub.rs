//! Prove 2.2 (variant d)
//!
//! "a=1, b=2" for any BTreeMap whose keys and values print. Use a `where` clause.

use std::collections::BTreeMap;

pub fn describe<K, V>(map: &BTreeMap<K, V>) -> String {
    todo!("{}", map.len())
}
