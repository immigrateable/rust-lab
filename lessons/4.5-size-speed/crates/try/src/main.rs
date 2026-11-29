// Try 4.5: run it (`course try`), read the message, guess the fix.
// `is_song` runs for every cue on every frame. Count what it costs.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

fn is_song(kind: &str) -> bool {
    kind.to_lowercase() == "song"
}

fn main() {
    let kinds = ["Song", "dialogue", "SONG", "sfx"];
    let before = ALLOCS.load(Ordering::Relaxed);
    let n = kinds.iter().filter(|k| is_song(k)).count();
    let used = ALLOCS.load(Ordering::Relaxed) - before;
    println!("{n} songs, {used} allocations");
    assert_eq!(used, 0, "is_song allocates on every call");
}
