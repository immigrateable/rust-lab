# 3.5 Async with tokio

**TL;DR:** An `async fn` returns a Future: a paused computation that runs when awaited. A runtime (tokio) drives many futures on a few threads, so thousands of waiting tasks (network, timers) cost almost nothing. Use `.await` to wait, `join!` to run several at once, `tokio::spawn` for background tasks, `select!` and `timeout` to race and limit them. Never block inside async code: use tokio's sleep, files and channels.

## The idea

| JavaScript | Rust + tokio |
| --- | --- |
| `async function f()` returns a Promise that starts at once | `async fn f()` returns a Future that does nothing until awaited |
| The event loop is built in | You choose a runtime: `#[tokio::main]` |
| `await Promise.all([a, b])` | `tokio::join!(a, b)` (`try_join!` stops at the first Err) |
| `Promise.race([a, b])` | `tokio::select! { x = a => ..., y = b => ... }` |
| `setTimeout` promise | `tokio::time::sleep(Duration::from_millis(500)).await` |
| fire-and-forget | `tokio::spawn(async move { ... })`, a `JoinHandle` to await later |

Cargo.toml: `tokio = { version = "1", features = ["full"] }` (`"test-util"` too for paused time in tests).

## Worked example

```rust
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

async fn fetch_len(name: &str) -> usize {
    sleep(Duration::from_millis(100)).await; // pretend network
    name.len()
}

pub async fn demo() {
    // One after the other: about 200 ms.
    let a = fetch_len("a.srt").await;
    let b = fetch_len("b.srt").await;

    // At the same time: about 100 ms.
    let (c, d) = tokio::join!(fetch_len("c.srt"), fetch_len("d.srt"));

    // Many spawned tasks, results as they finish.
    let mut set = JoinSet::new();
    for name in ["x", "yy", "zzz"] {
        set.spawn(async move { fetch_len(name).await });
    }
    let mut total = 0;
    while let Some(r) = set.join_next().await {
        total += r.unwrap(); // Err only if the task panicked
    }

    // A time limit.
    match timeout(Duration::from_millis(50), fetch_len("slow")).await {
        Ok(n) => println!("{n}"),
        Err(_) => println!("gave up"),
    }
    println!("{a} {b} {c} {d} {total}");
}

#[tokio::main]
async fn main() {
    demo().await;
}
```

Tests: `#[tokio::test(start_paused = true)]` freezes the clock; it jumps ahead whenever all tasks are waiting, so a test of a 10-second timeout runs instantly and gives exact timings with `tokio::time::Instant`.

<!-- second-example -->
Channels and limits:

```rust
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Semaphore, mpsc};
use tokio::time::{Instant, sleep, timeout_at};

// Producers send, one consumer collects until a deadline.
pub async fn gather(jobs: Vec<(String, u64)>, limit_ms: u64) -> Vec<String> {
    let (tx, mut rx) = mpsc::channel(4);
    for (name, ms) in jobs {
        let tx = tx.clone();
        tokio::spawn(async move {
            sleep(Duration::from_millis(ms)).await;
            let _ = tx.send(name).await; // the receiver may be gone: fine
        });
    }
    drop(tx);
    let deadline = Instant::now() + Duration::from_millis(limit_ms);
    let mut out = Vec::new();
    while let Ok(Some(name)) = timeout_at(deadline, rx.recv()).await {
        out.push(name);
    }
    out
}

// At most 3 at once.
pub async fn download_all(urls: Vec<String>) {
    let permits = Arc::new(Semaphore::new(3));
    let mut handles = Vec::new();
    for url in urls {
        let permits = Arc::clone(&permits);
        handles.push(tokio::spawn(async move {
            let _permit = permits.acquire().await.unwrap(); // released when dropped
            sleep(Duration::from_millis(100)).await; // download(url)
            url.len()
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
}
```
