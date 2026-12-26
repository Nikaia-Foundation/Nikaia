//! **Option F: a bump region per loop turn over pages** (ADR-327 D5/D10,
//! #1457): inside a turn an allocation moves a pointer through the turn's
//! region and nothing is given back one by one; the region is emptied whole
//! when the turn ends. An allocation the workload marks as outliving the turn
//! (`keep_begin`), and every allocation outside a turn, goes to the task's
//! pages (`src/pages.rs`). A full region does not end the task: it takes a
//! chunk of at least 16 pages from the pages and bumps on there (the spill),
//! and gives its chunks back when the turn ends.
//!
//! Where a compiler would know statically which path an allocation takes,
//! this allocator finds out from the bump space (none while keeping); and
//! where it would emit no free for a region value, Rust's drop still calls
//! `dealloc`, which here only checks the address. A tree dropped inside a
//! region is not walked (`whole`), as the compiler would not walk it.

#[path = "../pages.rs"]
mod pages;
#[path = "../peak.rs"]
mod peak;
#[path = "../workload.rs"]
mod workload;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// The region's own bump space, before it spills.
const FIRST: usize = 16 * 1024;

/// The least a spill takes from the pages, in pages.
const CHUNK: usize = 16;

/// Chunks a turn may take.
const CHUNKS: usize = 64;

/// Words of the bits of pages a chunk holds.
const WORDS: usize = pages::BLOCK / pages::PAGE / 64;

thread_local! {
    /// The bump pointer and the end of the space it moves through; both 0
    /// where allocations do not bump (outside a turn, or keeping), so the
    /// one comparison of the fast path sends them to the slow one.
    static AT: Cell<usize> = const { Cell::new(0) };
    static END: Cell<usize> = const { Cell::new(0) };
    /// Where the last allocation starts, which may grow where it is.
    static LAST: Cell<usize> = const { Cell::new(usize::MAX) };
    /// Where the region's own space starts.
    static FIRST_AT: Cell<usize> = const { Cell::new(0) };
    /// Whether the turn holds chunks.
    static SPILLED: Cell<bool> = const { Cell::new(false) };
}

/// What only the slow paths read.
struct Region {
    /// The bump space set aside while keeping.
    saved: Cell<(usize, usize)>,
    /// The chunks taken this turn: where each starts and its pages.
    chunks: [Cell<(usize, usize)>; CHUNKS],
    count: Cell<usize>,
    /// One bit per page a chunk holds.
    owned: [Cell<u64>; WORDS],
}

thread_local! {
    static REGION: Region = const {
        Region {
            saved: Cell::new((0, 0)),
            chunks: [const { Cell::new((0, 0)) }; CHUNKS],
            count: Cell::new(0),
            owned: [const { Cell::new(0) }; WORDS],
        }
    };
}

/// Bump `size` bytes aligned to `align`, or null where they do not fit.
#[inline(always)]
fn bump(size: usize, align: usize) -> *mut u8 {
    let at = AT.with(Cell::get).next_multiple_of(align);
    if at + size <= END.with(Cell::get) {
        AT.with(|a| a.set(at + size));
        LAST.with(|l| l.set(at));
        return at as *mut u8;
    }
    std::ptr::null_mut()
}

/// Not bumped: the pages where allocations do not bump, else a chunk.
#[cold]
#[inline(never)]
fn slow(layout: Layout) -> *mut u8 {
    if END.with(Cell::get) == 0 {
        return unsafe { pages::Pages.alloc(layout) };
    }
    REGION.with(|region| region.spill(layout.size(), layout.align()))
}

impl Region {
    /// The region is full: a chunk from the pages.
    fn spill(&self, size: usize, align: usize) -> *mut u8 {
        let count = self.count.get();
        assert!(count < CHUNKS, "the turn's region took too many chunks");
        let pages = CHUNK.max((size + align).div_ceil(pages::PAGE));
        let start = pages::STATE.with(|state| {
            let start = state.run(pages);
            let first = state.page(start);
            for page in first..first + pages {
                let word = &self.owned[page / 64];
                word.set(word.get() | (1 << (page % 64)));
            }
            start
        }) as usize;
        self.chunks[count].set((start, pages));
        self.count.set(count + 1);
        SPILLED.with(|s| s.set(true));
        AT.with(|a| a.set(start));
        END.with(|e| e.set(start + pages * pages::PAGE));
        bump(size, align)
    }
}

/// Whether `ptr` is region memory: its own space or a chunk's.
#[inline(always)]
fn holds(ptr: *mut u8, state: &pages::State) -> bool {
    let p = ptr as usize;
    if p.wrapping_sub(FIRST_AT.with(Cell::get)) < FIRST {
        return true;
    }
    if !SPILLED.with(Cell::get) || !state.ours(ptr) {
        return false;
    }
    let page = state.page(ptr);
    REGION.with(|region| region.owned[page / 64].get() & (1 << (page % 64)) != 0)
}

struct Regions;

unsafe impl GlobalAlloc for Regions {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = bump(layout.size(), layout.align());
        if !ptr.is_null() {
            return ptr;
        }
        slow(layout)
    }
    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        pages::STATE.with(|state| {
            if holds(ptr, state) {
                // Emptied whole when the turn ends.
            } else if state.ours(ptr) {
                state.give(ptr, layout.size());
            } else {
                unsafe { System.dealloc(ptr, layout) }
            }
        })
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if !pages::STATE.with(|state| holds(ptr, state)) {
            return unsafe { pages::Pages.realloc(ptr, layout, size) };
        }
        // The last allocation grows where it is.
        let at = ptr as usize;
        if at == LAST.with(Cell::get) && at + size <= END.with(Cell::get) {
            AT.with(|a| a.set(at + size));
            return ptr;
        }
        let new = unsafe { Layout::from_size_align_unchecked(size, layout.align()) };
        let moved = unsafe { self.alloc(new) };
        unsafe { std::ptr::copy_nonoverlapping(ptr, moved, layout.size().min(size)) };
        moved
    }
}

#[global_allocator]
static HEAP: Regions = Regions;

/// The pages block, reused by every task.
struct PerTurn {
    block: *mut u8,
}

impl workload::Tasks for PerTurn {
    fn begin(&self) {
        pages::STATE.with(|state| state.begin(self.block));
    }
    fn end(&self) {
        pages::STATE.with(|state| state.end());
    }
    fn turn_begin(&self) {
        let first = FIRST_AT.with(Cell::get);
        AT.with(|a| a.set(first));
        END.with(|e| e.set(first + FIRST));
        LAST.with(|l| l.set(usize::MAX));
    }
    fn turn_end(&self) {
        REGION.with(|region| {
            pages::STATE.with(|state| {
                #[cfg(feature = "peak")]
                {
                    let used = if region.count.get() == 0 {
                        AT.with(Cell::get) - FIRST_AT.with(Cell::get)
                    } else {
                        FIRST
                    };
                    // The pages part is noted by the pages themselves; here
                    // the region's own space is added to what they hold.
                    peak::note(used + state.held_bytes());
                }
                for chunk in &region.chunks[..region.count.get()] {
                    let (start, pages) = chunk.get();
                    let first = state.page(start as *mut u8);
                    for page in first..first + pages {
                        let word = &region.owned[page / 64];
                        word.set(word.get() & !(1 << (page % 64)));
                    }
                    state.give(start as *mut u8, pages * pages::PAGE);
                }
            });
            region.count.set(0);
        });
        SPILLED.with(|s| s.set(false));
        AT.with(|a| a.set(0));
        END.with(|e| e.set(0));
    }
    fn keep_begin(&self) {
        REGION.with(|region| region.saved.set((AT.with(Cell::get), END.with(Cell::get))));
        AT.with(|a| a.set(0));
        END.with(|e| e.set(0));
    }
    fn keep_end(&self) {
        let (at, end) = REGION.with(|region| region.saved.get());
        AT.with(|a| a.set(at));
        END.with(|e| e.set(end));
    }
    fn whole(&self) -> bool {
        END.with(Cell::get) != 0
    }
}

fn main() {
    let layout = Layout::from_size_align(pages::BLOCK, 16).expect("a block's layout");
    let block = unsafe { System.alloc(layout) };
    let space = Layout::from_size_align(FIRST, 16).expect("a region's layout");
    let first = unsafe { System.alloc(space) };
    assert!(!block.is_null() && !first.is_null());
    FIRST_AT.with(|f| f.set(first as usize));
    workload::run(workload::tasks(), &PerTurn { block });
    unsafe { System.dealloc(first, space) };
    unsafe { System.dealloc(block, layout) };
    peak::report();
}
