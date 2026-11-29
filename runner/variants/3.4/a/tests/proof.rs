use std::collections::HashSet;
use std::sync::Mutex;
use std::thread::ThreadId;
use variant::par_map;

static SEEN: Mutex<Option<HashSet<ThreadId>>> = Mutex::new(None);

fn tagged(s: &str) -> String {
    SEEN.lock()
        .unwrap()
        .get_or_insert_with(HashSet::new)
        .insert(std::thread::current().id());
    std::thread::sleep(std::time::Duration::from_millis(1));
    s.to_uppercase()
}

#[test]
fn order_kept_and_threads_used() {
    let items: Vec<String> = (0..40).map(|i| format!("item{i}")).collect();
    let out = par_map(&items, tagged, 4);
    let want: Vec<String> = items.iter().map(|s| s.to_uppercase()).collect();
    assert_eq!(out, want);
    assert!(
        SEEN.lock().unwrap().as_ref().unwrap().len() >= 2,
        "should run on several threads"
    );
    assert!(par_map(&[], tagged, 3).is_empty());
    assert_eq!(par_map(&items[..1], tagged, 0), ["ITEM0"]);
}
