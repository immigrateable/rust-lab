use std::thread;
use variant::Counter;

#[test]
fn counts_across_threads() {
    let c = Counter::default();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let c = c.clone();
            thread::spawn(move || {
                for _ in 0..10_000 {
                    c.incr();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(c.get(), 80_000);
    assert_eq!(Counter::default().get(), 0);
}
