//! The system allocator, declared as the global one as the others declare
//! theirs: without a declaration every allocation goes through `std`'s
//! default shims (`__rdl_alloc`, `__rdl_realloc`), which are not inlined and
//! cost about 420 instructions a task here - a difference of the declaration,
//! not of the strategy. With the `peak` feature it counts the bytes asked
//! for and not yet given back (`malloc`'s own headers not included).

#[path = "../peak.rs"]
mod peak;
#[path = "../workload.rs"]
mod workload;

use std::alloc::{GlobalAlloc, Layout, System};

struct Heap;

unsafe impl GlobalAlloc for Heap {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        peak::add(layout.size());
        unsafe { System.alloc(layout) }
    }
    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        peak::add(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        peak::sub(layout.size());
        unsafe { System.dealloc(ptr, layout) }
    }
    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        peak::sub(layout.size());
        peak::add(size);
        unsafe { System.realloc(ptr, layout, size) }
    }
}

#[global_allocator]
static HEAP: Heap = Heap;

struct Nothing;

impl workload::Tasks for Nothing {
    fn begin(&self) {}
    fn end(&self) {}
}

fn main() {
    workload::run(workload::tasks(), &Nothing);
    peak::report();
}
