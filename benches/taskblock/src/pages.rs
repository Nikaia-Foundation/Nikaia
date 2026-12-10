//! **A block of pages, a page given back when nothing in it is held**
//! (ADR-327 D10): the block is pages of 4 KiB. An allocation moves a pointer
//! through the current page, as the bump block does, and adds one to the
//! page's count of what it holds; a free takes one off. A page whose count
//! drops to nothing is free again: the current page starts over from its
//! first byte, any other goes back to the block's free pages. A larger
//! allocation takes a run of free pages. A task takes pages never cut before
//! only when no free page is left (`fresh`), so starting a task resets only
//! what the last one touched. No page left ends the task (D6). Outside a task
//! the system allocator answers.
//!
//! The block is 4 MiB so that the tree turn's depth 16 (2 MiB of nodes) fits;
//! a short request touches its first page only.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// The block's size: what a task may hold.
pub const BLOCK: usize = 4 * 1024 * 1024;

/// A page's size.
pub const PAGE: usize = 4 * 1024;

/// Pages in a block.
const PAGES: usize = BLOCK / PAGE;

/// Words of the free bits.
const WORDS: usize = PAGES / 64;

/// A task's block, kept per thread.
pub struct State {
    /// Where the block starts, null outside a task.
    start: Cell<*mut u8>,
    /// One bit per page below `fresh` that is free.
    free: [Cell<u64>; WORDS],
    /// The first page this task has not cut from yet.
    fresh: Cell<usize>,
    /// The page allocations are cut from.
    current: Cell<usize>,
    /// How far into it they have come.
    offset: Cell<usize>,
    /// Where the last allocation cut starts in the block, which may grow
    /// where it is.
    last: Cell<usize>,
    /// What each page holds: allocations started in it, and a run's pages
    /// beyond its first are counted in its first.
    held: [Cell<u32>; PAGES],
}

thread_local! {
    pub static STATE: State = const {
        State {
            start: Cell::new(std::ptr::null_mut()),
            free: [const { Cell::new(0) }; WORDS],
            fresh: Cell::new(0),
            current: Cell::new(0),
            offset: Cell::new(0),
            last: Cell::new(usize::MAX),
            held: [const { Cell::new(0) }; PAGES],
        }
    };
}

#[cold]
#[inline(never)]
fn full() -> ! {
    panic!("the task's block is full");
}

impl State {
    /// `size` bytes aligned to `align` from the current page, a fresh one
    /// where it is too short, or a run of pages for more than a page.
    #[inline(always)]
    fn take(&self, size: usize, align: usize) -> *mut u8 {
        let start = self.start.get();
        let page = self.current.get();
        let base = page * PAGE;
        let at =
            (start as usize + base + self.offset.get()).next_multiple_of(align) - start as usize;
        if at + size <= base + PAGE {
            self.offset.set(at + size - base);
            self.last.set(at);
            self.held[page].set(self.held[page].get() + 1);
            return unsafe { start.add(at) };
        }
        self.take_slow(size, align)
    }

    #[cold]
    fn take_slow(&self, size: usize, align: usize) -> *mut u8 {
        let start = self.start.get();
        if size > PAGE || align > PAGE {
            return self.run(size.div_ceil(PAGE));
        }
        // The current page is too full. Where it holds nothing (an alignment
        // did not fit), it is free again; else its count frees it later.
        let old = self.current.get();
        if self.held[old].get() == 0 {
            self.set_free(old);
        }
        let page = self.free_page();
        self.current.set(page);
        let base = page * PAGE;
        let at = (start as usize + base).next_multiple_of(align) - start as usize;
        self.offset.set(at + size - base);
        self.last.set(at);
        self.held[page].set(1);
        unsafe { start.add(at) }
    }

    fn set_free(&self, page: usize) {
        let word = &self.free[page / 64];
        word.set(word.get() | (1 << (page % 64)));
    }

    /// The lowest free page, else a fresh one.
    fn free_page(&self) -> usize {
        for (at, word) in self.free[..self.fresh.get().div_ceil(64)]
            .iter()
            .enumerate()
        {
            let bits = word.get();
            if bits != 0 {
                let bit = bits.trailing_zeros() as usize;
                word.set(bits & !(1 << bit));
                return at * 64 + bit;
            }
        }
        let page = self.fresh.get();
        if page == PAGES {
            full();
        }
        self.fresh.set(page + 1);
        self.note();
        page
    }

    /// The bytes of the pages held now.
    #[allow(dead_code)]
    pub fn held_bytes(&self) -> usize {
        let free: u32 = self.free.iter().map(|w| w.get().count_ones()).sum();
        (self.fresh.get() - free as usize) * PAGE
    }

    /// The bytes of the pages held now, for the peak.
    #[inline(always)]
    fn note(&self) {
        #[cfg(feature = "peak")]
        crate::peak::note(self.held_bytes());
    }

    /// A run of `pages` free pages, held as one allocation of its first: free
    /// pages aligned to the run's size rounded up to a power of two, else
    /// fresh ones.
    #[cold]
    pub fn run(&self, pages: usize) -> *mut u8 {
        if pages <= 64 {
            let step = pages.next_power_of_two();
            let aligned = if step == 64 {
                u64::MAX
            } else {
                (1u64 << step) - 1
            };
            let want = if pages == 64 {
                u64::MAX
            } else {
                (1u64 << pages) - 1
            };
            for (w, word) in self.free[..self.fresh.get().div_ceil(64)]
                .iter()
                .enumerate()
            {
                let bits = word.get();
                let mut j = 0;
                while j < 64 {
                    if (bits >> j) & aligned == aligned {
                        word.set(bits & !(want << j));
                        let first = w * 64 + j;
                        self.held[first].set(1);
                        return unsafe { self.start.get().add(first * PAGE) };
                    }
                    j += step;
                }
            }
        }
        let first = self.fresh.get();
        if first + pages > PAGES {
            full();
        }
        self.fresh.set(first + pages);
        self.held[first].set(1);
        self.note();
        unsafe { self.start.get().add(first * PAGE) }
    }

    /// Give back an allocation of `size` bytes at `ptr`.
    #[inline(always)]
    pub fn give(&self, ptr: *mut u8, size: usize) {
        let at = ptr as usize - self.start.get() as usize;
        let page = at / PAGE;
        let now = self.held[page].get() - 1;
        self.held[page].set(now);
        if now == 0 {
            self.emptied(page, size);
        }
    }

    /// A page that holds nothing any more: the current one starts over, any
    /// other is free again, a run with all its pages.
    #[inline(always)]
    fn emptied(&self, page: usize, size: usize) {
        if size > PAGE {
            for p in page..page + size.div_ceil(PAGE) {
                self.set_free(p);
            }
        } else if page == self.current.get() {
            self.offset.set(0);
            self.last.set(usize::MAX);
        } else {
            self.set_free(page);
        }
    }

    /// Whether `ptr` is in the running task's block.
    #[inline(always)]
    pub fn ours(&self, ptr: *mut u8) -> bool {
        let start = self.start.get();
        !start.is_null() && ptr >= start && (ptr as usize) < start as usize + BLOCK
    }

    /// The page `ptr` is in, which must be ours.
    #[allow(dead_code)]
    #[inline(always)]
    pub fn page(&self, ptr: *mut u8) -> usize {
        (ptr as usize - self.start.get() as usize) / PAGE
    }

    /// Start a task on `block`: the free bits the last task touched cleared,
    /// the first page the one it starts cutting from.
    pub fn begin(&self, block: *mut u8) {
        for word in &self.free[..self.fresh.get().div_ceil(64)] {
            word.set(0);
        }
        self.start.set(block);
        self.fresh.set(1);
        self.current.set(0);
        self.offset.set(0);
        self.last.set(usize::MAX);
        self.held[0].set(0);
        self.note();
    }

    /// End the task: allocations go to the system again.
    pub fn end(&self) {
        self.start.set(std::ptr::null_mut());
    }
}

pub struct Pages;

unsafe impl GlobalAlloc for Pages {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        STATE.with(|state| {
            if state.start.get().is_null() {
                unsafe { System.alloc(layout) }
            } else {
                state.take(layout.size(), layout.align())
            }
        })
    }
    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        STATE.with(|state| {
            if state.ours(ptr) {
                state.give(ptr, layout.size());
            } else {
                unsafe { System.dealloc(ptr, layout) }
            }
        })
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        STATE.with(|state| {
            if !state.ours(ptr) {
                return unsafe { System.realloc(ptr, layout, size) };
            }
            // The last allocation cut grows where it is, inside its page.
            let at = ptr as usize - state.start.get() as usize;
            let page = state.current.get();
            if layout.size() <= PAGE
                && at == state.last.get()
                && at + size <= (page + 1) * PAGE
                && at / PAGE == page
            {
                state.offset.set(at + size - page * PAGE);
                return ptr;
            }
            let moved = state.take(size, layout.align());
            unsafe { std::ptr::copy_nonoverlapping(ptr, moved, layout.size().min(size)) };
            state.give(ptr, layout.size());
            moved
        })
    }
}
