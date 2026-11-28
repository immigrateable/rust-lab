//! Prove 2.1 (variant b)
//!
//! - Add to `Voice` a default method `fn label(&self) -> String` returning the name
//!   uppercased plus ':' ("ana" -> "ANA:").
//! - `impl Voice for Narrator`: name is "narrator", keeps the default label.
//! - `impl Voice for Character`: name is its `name` field; label overrides the default
//!   with "<name> (<actor>):", e.g. "Ana (Lucía Gil):".

pub trait Voice {
    fn name(&self) -> String;
}

pub struct Narrator;

pub struct Character {
    pub name: String,
    pub actor: String,
}
