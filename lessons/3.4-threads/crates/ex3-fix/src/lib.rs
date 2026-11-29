//! 3.4-ex3 · Fix the bug
//!
//! Two bugs: a compile error, then results in the wrong order.

use std::rc::Rc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// ">> " + each text uppercased, one thread per text, in the input order.
pub fn shout_all(texts: Vec<String>) -> Vec<String> {
    let prefix = Rc::new(String::from(">> "));
    let n = texts.len();
    let (tx, rx) = mpsc::channel();
    for (i, text) in texts.into_iter().enumerate() {
        let tx = tx.clone();
        let prefix = Rc::clone(&prefix);
        thread::spawn(move || {
            // Pretend the early texts are slow to process.
            thread::sleep(Duration::from_millis(5 * (n - i) as u64));
            tx.send(format!("{prefix}{}", text.to_uppercase())).unwrap();
        });
    }
    drop(tx);
    rx.iter().collect()
}
