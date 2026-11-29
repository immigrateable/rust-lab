//! 3.4-ex2 · Fill the gap: a shared log
//!
//! This doesn't compile until you fill in the three `___`.

use std::sync::{Arc, Mutex};
use std::thread;

/// Worker `i` appends "worker {i}: {job}" for each of its jobs to a shared log.
/// Returns the whole log, sorted.
pub fn run_workers(jobs: Vec<Vec<String>>) -> Vec<String> {
    let log: ___ = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    for (i, list) in jobs.into_iter().enumerate() {
        let log = ___;
        handles.push(thread::spawn(move || {
            for job in list {
                log.___.unwrap().push(format!("worker {i}: {job}"));
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let mut out = log.lock().unwrap().clone();
    out.sort();
    out
}
