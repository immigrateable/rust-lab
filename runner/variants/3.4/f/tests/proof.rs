use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;
use variant::Cache;

#[test]
fn builds_once_per_key() {
    let cache = Cache::default();
    let made = AtomicUsize::new(0);
    thread::scope(|s| {
        for i in 0..16 {
            let (cache, made) = (&cache, &made);
            s.spawn(move || {
                let key = if i % 2 == 0 { "a" } else { "b" };
                let v = cache.get_or_insert(key, || {
                    made.fetch_add(1, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(20));
                    format!("value {key}")
                });
                assert_eq!(v, format!("value {key}"));
            });
        }
    });
    assert_eq!(made.load(Ordering::SeqCst), 2);
    assert_eq!(cache.get_or_insert("a", || unreachable!()), "value a");
}
