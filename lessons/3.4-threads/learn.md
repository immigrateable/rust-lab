# 3.4 Threads, channels and Arc<Mutex>

**TL;DR:** `thread::spawn` runs a closure on a new OS thread; `join` waits and gives back its result. A spawned thread can't borrow your locals, so `move` data into it, or use `thread::scope`, whose threads can borrow because they all finish before the scope ends. Threads talk through channels (`mpsc`) or share state through `Arc<Mutex<T>>`. The compiler refuses to send non-thread-safe types (`Rc`, `RefCell`) to another thread, so data races are compile errors.

## The idea

| JavaScript | Rust |
| --- | --- |
| One thread; Web Workers share nothing | Real threads that may share memory, checked by the compiler |
| `new Worker(...)` + `postMessage` | `thread::spawn(move || ...)` + `mpsc::channel()` |
| `await Promise.all(jobs)` | `thread::scope(|s| { for j in jobs { s.spawn(...); } })` |
| `SharedArrayBuffer` + `Atomics` | `Arc<AtomicUsize>` |
| (no equivalent) | `Arc<Mutex<T>>`: shared, one writer at a time |

`Send`: safe to move to another thread. `Sync`: safe to share `&T` between threads. You rarely write them; the compiler works them out and tells you when a type isn't (`Rc`, `RefCell`, raw pointers).

## Worked example

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

// Scoped threads may borrow `texts`; all join when the scope ends.
pub fn total_words(texts: &[String]) -> usize {
    thread::scope(|s| {
        let handles: Vec<_> = texts
            .iter()
            .map(|t| s.spawn(move || t.split_whitespace().count()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

// A channel: workers send (index, result); the receiver puts each in its place.
pub fn upper_all(texts: Vec<String>) -> Vec<String> {
    let (tx, rx) = mpsc::channel();
    let n = texts.len();
    for (i, text) in texts.into_iter().enumerate() {
        let tx = tx.clone();
        thread::spawn(move || tx.send((i, text.to_uppercase())).unwrap());
    }
    drop(tx); // otherwise `rx` waits forever for our copy of the sender
    let mut out = vec![String::new(); n];
    for (i, s) in rx {
        out[i] = s;
    }
    out
}

// Shared state: Arc to share, Mutex to change.
pub fn tally(words: Vec<String>) -> HashMap<String, usize> {
    let counts = Arc::new(Mutex::new(HashMap::new()));
    let handles: Vec<_> = words
        .into_iter()
        .map(|w| {
            let counts = Arc::clone(&counts);
            thread::spawn(move || *counts.lock().unwrap().entry(w).or_insert(0) += 1)
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    Arc::try_unwrap(counts).unwrap().into_inner().unwrap()
}
```

Keep a lock for as short as possible: take what you need and let the guard drop before slow work.

<!-- second-example -->
```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock, mpsc};
use std::thread;

// A worker pool: workers share one Receiver of jobs.
pub fn squares(jobs: Vec<u64>, workers: usize) -> u64 {
    let (job_tx, job_rx) = mpsc::channel::<u64>();
    let job_rx = Arc::new(Mutex::new(job_rx));
    let (res_tx, res_rx) = mpsc::channel();
    for _ in 0..workers {
        let (job_rx, res_tx) = (Arc::clone(&job_rx), res_tx.clone());
        thread::spawn(move || loop {
            let job = job_rx.lock().unwrap().recv(); // the guard drops at the end of this line
            match job {
                Ok(n) => res_tx.send(n * n).unwrap(),
                Err(_) => break, // the sender is gone: no more jobs
            }
        });
    }
    drop(res_tx);
    for j in jobs {
        job_tx.send(j).unwrap();
    }
    drop(job_tx);
    res_rx.iter().sum()
}

// Atomics for counters, RwLock for read-mostly data.
let done = Arc::new(AtomicUsize::new(0));
done.fetch_add(1, Ordering::Relaxed);
let names = RwLock::new(vec!["Ana".to_string()]);
let first = names.read().unwrap()[0].clone(); // many readers at once
names.write().unwrap().push("Ben".to_string()); // one writer
```
