//! Helpers used by course tests: count heap allocations made by the code under test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

/// Allocator that counts allocations per thread, so parallel tests don't mix counts.
pub struct CountingAlloc;

// SAFETY: every call is forwarded unchanged to the system allocator.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        // SAFETY: same contract as this function's caller.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: same contract as this function's caller.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        // SAFETY: same contract as this function's caller.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

/// Put `testkit::install_counting_allocator!();` at the top of a test file.
#[macro_export]
macro_rules! install_counting_allocator {
    () => {
        #[global_allocator]
        static COURSE_ALLOC: $crate::CountingAlloc = $crate::CountingAlloc;
    };
}

/// Runs `f` and returns its result plus how many heap allocations it made on this thread.
/// Only meaningful in a test binary that installed the counting allocator.
pub fn count_allocs<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = COUNT.with(Cell::get);
    let out = f();
    let after = COUNT.with(Cell::get);
    (out, after - before)
}
