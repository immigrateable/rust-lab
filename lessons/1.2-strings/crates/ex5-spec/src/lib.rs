//! 1.2-ex5 · Write from spec
//!
//! Write a public function `normalize_spaces` that takes text (`&str`) and returns a
//! new `String` in which every run of whitespace (spaces, tabs, newlines) becomes a
//! single space, with no space at the start or the end.
//!
//! `normalize_spaces("  hola \t\n  mundo ")` is `"hola mundo"`.
//!
//! It must allocate exactly once for non-empty input. The tests count allocations.
