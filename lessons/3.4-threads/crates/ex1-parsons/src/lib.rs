//! 3.4-ex1 · Parsons problem
//!
//! Put these lines inside `total_len` in the right order.
//!
//! ```text
//!         }
//!             handles.push(s.spawn(move || chunk.iter().map(|t| t.len()).sum::<usize>()));
//!     thread::scope(|s| {
//!         handles.into_iter().map(|h| h.join().unwrap()).sum()
//!         let mut handles = Vec::new();
//!     })
//!         for chunk in chunks {
//! ```

use std::thread;

/// The total length of all texts, one thread per chunk.
pub fn total_len(chunks: &[Vec<String>]) -> usize {
    let _ = thread::current;
    todo!("arrange the lines above: {}", chunks.len())
}
