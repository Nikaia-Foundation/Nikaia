//! **The program's small blocks** (#3298): blocks of up to 1 KiB come from
//! size classes of our own, in place of the system's `malloc`; larger ones,
//! and every alignment past 64 bytes, from [`System`] as before.
//!
//! * **Classes** of 8 to 64 bytes in steps of 8, then four a doubling (80,
//!   96, 112, 128, 160, ...), so a block wastes at most a quarter.
//! * **Pages** of 64 KiB, aligned to their size, hold blocks of one class
//!   behind a header of 64 bytes: a block finds its page by its address. A
//!   page belongs to one thread's heap and keeps its own free list, so the
//!   hot path is the current page's list of the class: a pop to allocate, a
//!   push to free, and a count of the blocks out.
//! * **A free from another thread** is pushed onto the page's atomic list
//!   and counted on the heap; the owner takes the list back when its own runs
//!   out.
//! * **An emptied page** goes back to a pool any thread takes from for any
//!   class; pages come from the system 4 MiB at a time (one platform call,
//!   ADR-platform-layer-v1) and are kept for the program. A task's block
//!   takes its segments from the same pool and gives them back to it
//!   ([`segment_taken`], [`segment_given`], ADR-327 D20).
//! * **A thread's heap outlives it**: at the thread's end it is left for the
//!   next new thread, so a block freed later still finds its owner. What a
//!   thread allocates after its heap was left (a destructor at its end) comes
//!   from one heap shared under a lock.
//!
//! Every `unsafe`, and why it holds, is listed in `README.md` (ADR-218).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, UnsafeCell};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};

/// A page's bytes, and its alignment.
const PAGE: usize = 64 << 10;
/// The page's header before its first block.
const HEADER: usize = 64;
/// The largest block a class holds.
const LARGEST: usize = 1024;
/// Pages taken from the system at once.
const CHUNK: usize = 64;
/// How many bytes of a fresh page are carved into blocks at once: the
/// system's page, so the memory is touched as it is used.
const CARVE: usize = 4096;
/// The first carve of a heap's first page of a class: a class a program
/// takes a few blocks of carves a few, not a system page of them (#3197:
/// 19,000 of a small file's instructions went to carving 4 KiB a class).
/// The page's next carve goes on to the `CARVE` boundary, and every later
/// page of the class carves `CARVE` at once.
const FIRST_CARVE: usize = 256;
/// The number of classes.
const CLASSES: usize = 24;

/// Each class's block size.
const SIZES: [u32; CLASSES] = [
    8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 448, 512, 640,
    768, 896, 1024,
];

/// The class of a size, by `(size + 7) / 8`.
static CLASS_OF: [u8; LARGEST / 8 + 1] = class_table();

const fn class_table() -> [u8; LARGEST / 8 + 1] {
    let mut table = [0u8; LARGEST / 8 + 1];
    let mut eighths = 0;
    let mut class = 0;
    while eighths <= LARGEST / 8 {
        while (SIZES[class] as usize) < eighths * 8 {
            class += 1;
        }
        table[eighths] = class as u8;
        eighths += 1;
    }
    table
}

const _: () = assert!(size_of::<Page>() <= HEADER && align_of::<Page>() <= HEADER);

/// The class `layout` is served from, `None` for the system's.
#[inline(always)]
fn class(layout: Layout) -> Option<usize> {
    let size = layout.size();
    if size > LARGEST {
        return None;
    }
    let class = CLASS_OF[(size + 7) >> 3] as usize;
    if layout.align() <= 8 {
        Some(class)
    } else {
        aligned(class, layout.align())
    }
}

/// The first class from `class` on whose blocks are aligned to `align`: a
/// block lies at `HEADER` plus a multiple of its size from an aligned page.
#[cold]
fn aligned(class: usize, align: usize) -> Option<usize> {
    if align > HEADER {
        return None;
    }
    (class..CLASSES).find(|&class| (SIZES[class] as usize).is_multiple_of(align))
}

/// A free block: the next one of its list.
struct Free {
    next: *mut Free,
}

/// **A page's header**, at its start. Its owner reads and writes the `Cell`s;
/// another thread reads `heap` and pushes onto `remote`.
#[repr(C)]
struct Page {
    /// The owner's free blocks.
    free: Cell<*mut Free>,
    /// The blocks handed out and not given back to `free`.
    used: Cell<u32>,
    /// Its class.
    class: Cell<u32>,
    /// The offset of the first byte not yet carved into blocks.
    carved: Cell<u32>,
    /// Whether it is on its class's list of full pages.
    full: Cell<bool>,
    /// The heap that owns it.
    heap: AtomicPtr<Heap>,
    /// Its neighbours on its heap's list, or the next of the pool.
    next: Cell<*mut Page>,
    prev: Cell<*mut Page>,
    /// The blocks other threads freed.
    remote: AtomicPtr<Free>,
}

/// **A thread's heap**: per class, the pages with room (the first is the
/// one allocated from) and the full ones.
struct Heap {
    pages: [Cell<*mut Page>; CLASSES],
    full: [Cell<*mut Page>; CLASSES],
    /// Frees by other threads since the owner last looked at its full pages.
    pending: AtomicUsize,
    /// The next heap of the pool of heaps left by ended threads.
    next: Cell<*mut Heap>,
}

/// What every thread shares: the empty pages and the left heaps.
struct Shared {
    pages: *mut Page,
    heaps: *mut Heap,
    /// The heap of threads whose own heap was left at their end.
    late: *mut Heap,
}

/// A value behind a spin lock: the allocator may call nothing that
/// allocates, and the lock is held only to pop or push a page or a heap.
struct Locked<T> {
    busy: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: the value is reached only through `with`, by one thread at a time.
unsafe impl<T> Sync for Locked<T> {}

impl<T> Locked<T> {
    fn with<R>(&self, run: impl FnOnce(&mut T) -> R) -> R {
        while self
            .busy
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::thread::yield_now();
        }
        // SAFETY: `busy` admits one thread at a time, until it is released.
        let answer = run(unsafe { &mut *self.value.get() });
        self.busy.store(false, Ordering::Release);
        answer
    }
}

static SHARED: Locked<Shared> = Locked {
    busy: AtomicBool::new(false),
    value: UnsafeCell::new(Shared {
        pages: ptr::null_mut(),
        heaps: ptr::null_mut(),
        late: ptr::null_mut(),
    }),
};

/// The lock around the late heap, held while it allocates.
static LATE: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// This thread's heap: null before its first allocation, [`left`] after
    /// its end left it. Constant and without a destructor, so the allocator
    /// may read it at any time.
    static HEAP: Cell<*mut Heap> = const { Cell::new(ptr::null_mut()) };
    /// Leaves the thread's heap at its end.
    static OWNER: Owner = const { Owner };
}

/// The mark of a thread whose heap was left: no heap's address.
fn left() -> *mut Heap {
    ptr::dangling_mut()
}

/// This thread's heap as a thread starts, none yet ([`crate::kani_thread_start`]).
#[cfg(kani)]
pub(crate) fn thread_start() {
    HEAP.with(|cell| cell.set(ptr::null_mut()));
}

struct Owner;

/// Under `cfg(kani)` the owner has no destructor (ADR-proof-kani-v1 D4):
/// Kani cannot compile a `thread_local!` destructor's registration, and a
/// harness never ends its thread, so the heap is never left there.
#[cfg(not(kani))]
impl Drop for Owner {
    fn drop(&mut self) {
        let heap = HEAP.with(|cell| cell.replace(left()));
        if !heap.is_null() && heap != left() {
            SHARED.with(|shared| {
                // SAFETY: a heap is never freed, and this one is no thread's
                // now.
                unsafe { (*heap).next.set(shared.heaps) };
                shared.heaps = heap;
            });
        }
    }
}

/// **The size-class allocator** (#3298): blocks of up to 1 KiB from pages
/// of their class, the rest from [`System`].
pub struct Classes;

// SAFETY: a block of a class is a cut of a page no other live block shares,
// handed out once until it is freed; `dealloc` and `realloc` find the same
// class from the same layout, so a block goes back where it came from.
unsafe impl GlobalAlloc for Classes {
    #[inline(always)]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match class(layout) {
            // SAFETY: the caller keeps `alloc`'s contract.
            None => unsafe { System.alloc(layout) },
            Some(class) => unsafe { take(class) },
        }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        match class(layout) {
            // SAFETY: the caller keeps `alloc_zeroed`'s contract.
            None => unsafe { System.alloc_zeroed(layout) },
            Some(class) => {
                // SAFETY: a block of the class holds `layout.size()` bytes.
                let block = unsafe { take(class) };
                if !block.is_null() {
                    unsafe { block.write_bytes(0, layout.size()) };
                }
                block
            }
        }
    }

    #[inline(always)]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        match class(layout) {
            // SAFETY: a layout of no class came from `System`.
            None => unsafe { System.dealloc(ptr, layout) },
            // SAFETY: a layout of a class came from a page.
            Some(_) => unsafe { give(ptr, layout.size()) },
        }
    }

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: the caller keeps `realloc`'s contract: `size`, rounded to
        // the alignment, fits `isize`.
        let new = unsafe { Layout::from_size_align_unchecked(size, layout.align()) };
        match (class(layout), class(new)) {
            // SAFETY: both of the system's.
            (None, None) => unsafe { System.realloc(ptr, layout, size) },
            (Some(old), Some(class)) if old == class => ptr,
            _ => {
                // SAFETY: a new block, the old one's bytes it can hold, and
                // the old one freed with its layout.
                let moved = unsafe { self.alloc(new) };
                if !moved.is_null() {
                    unsafe {
                        ptr::copy_nonoverlapping(ptr, moved, layout.size().min(size));
                        self.dealloc(ptr, layout);
                    }
                }
                moved
            }
        }
    }
}

/// A block of `class` from this thread's heap.
#[inline(always)]
unsafe fn take(class: usize) -> *mut u8 {
    let heap = HEAP.with(Cell::get);
    if heap.is_null() || heap == left() {
        return unsafe { take_without_heap(heap, class) };
    }
    // SAFETY: this thread owns `heap` and its pages.
    unsafe {
        let page = (*heap).pages[class].get();
        if !page.is_null() {
            let block = (*page).free.get();
            if !block.is_null() {
                (*page).free.set((*block).next);
                (*page).used.set((*page).used.get() + 1);
                return block.cast();
            }
        }
        refill(heap, class)
    }
}

/// A block of `class` on a thread without a heap: its first allocation, or
/// one after its heap was left.
#[cold]
#[inline(never)]
unsafe fn take_without_heap(heap: *mut Heap, class: usize) -> *mut u8 {
    if heap.is_null() {
        let heap = adopt();
        if heap.is_null() {
            return ptr::null_mut();
        }
        HEAP.with(|cell| cell.set(heap));
        // The heap is in place before the destructor is registered, which
        // may allocate.
        if OWNER.try_with(|_| ()).is_ok() {
            // SAFETY: this thread owns `heap` now.
            return unsafe { take(class) };
        }
        // The thread is ending: its heap goes back at once.
        drop(Owner);
    }
    while LATE
        .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        std::thread::yield_now();
    }
    let late = SHARED.with(|shared| {
        if shared.late.is_null() {
            shared.late = new_heap();
        }
        shared.late
    });
    // SAFETY: `LATE` admits one thread at a time to the late heap.
    let block = if late.is_null() {
        ptr::null_mut()
    } else {
        unsafe { refill(late, class) }
    };
    LATE.store(false, Ordering::Release);
    block
}

/// A left heap, or a new one.
fn adopt() -> *mut Heap {
    let heap = SHARED.with(|shared| {
        let heap = shared.heaps;
        if !heap.is_null() {
            // SAFETY: a heap is never freed.
            shared.heaps = unsafe { (*heap).next.get() };
        }
        heap
    });
    if heap.is_null() { new_heap() } else { heap }
}

/// A new heap, from the system, never freed.
fn new_heap() -> *mut Heap {
    let layout = Layout::new::<Heap>();
    // SAFETY: a heap has a size.
    let heap = unsafe { System.alloc(layout) }.cast::<Heap>();
    if !heap.is_null() {
        // SAFETY: fresh memory with a heap's layout.
        unsafe {
            heap.write(Heap {
                pages: [const { Cell::new(ptr::null_mut()) }; CLASSES],
                full: [const { Cell::new(ptr::null_mut()) }; CLASSES],
                pending: AtomicUsize::new(0),
                next: Cell::new(ptr::null_mut()),
            })
        };
    }
    heap
}

/// **A block of `class` where the first page's list is empty**: from the
/// first page's frees by others or its fresh bytes, else from the next page
/// with room, else from a full one others freed into, else from a new page.
#[cold]
#[inline(never)]
unsafe fn refill(heap: *mut Heap, class: usize) -> *mut u8 {
    // SAFETY: the caller owns `heap` and its pages.
    unsafe {
        let heap = &*heap;
        loop {
            let page = heap.pages[class].get();
            if !page.is_null() {
                let block = from_page(page, class);
                if !block.is_null() {
                    return block;
                }
                unlink(&heap.pages[class], page);
                (*page).full.set(true);
                push(&heap.full[class], page);
                continue;
            }
            if heap.pending.swap(0, Ordering::Acquire) != 0 && reopen(heap) {
                continue;
            }
            let page = empty_page();
            if page.is_null() {
                return ptr::null_mut();
            }
            let page_ref = &*page;
            page_ref.free.set(ptr::null_mut());
            page_ref.used.set(0);
            page_ref.class.set(class as u32);
            page_ref.carved.set(HEADER as u32);
            page_ref.full.set(false);
            page_ref
                .heap
                .store(ptr::from_ref(heap).cast_mut(), Ordering::Relaxed);
            push(&heap.pages[class], page);
            // No page of the class with room and none full: the heap's
            // first page of it, since its first page, once taken, stays on
            // one of the two lists (`given_back` keeps it). Known without a
            // mark in the heap, whose size moves the system allocator's later
            // blocks (#3197: a 24-byte mark cost load large 24,000
            // instructions of `memcpy` on the blocks it moved).
            if heap.full[class].get().is_null() {
                return carve_first(page, class);
            }
        }
    }
}

/// The first block of the heap's first page of a class: the page carves
/// `FIRST_CARVE` bytes, and its next carve goes on to the `CARVE` boundary
/// as any carve does. Kept out of `from_page` and the page-full path, so a
/// carve and a filled page pay nothing for it (#3197: a test of the class on
/// every carve cost load large 509,000 instructions, a mark on every filled
/// page 27,000).
#[cold]
#[inline(never)]
unsafe fn carve_first(page: *mut Page, class: usize) -> *mut u8 {
    // SAFETY: the caller owns the fresh page; its header is written, and
    // `count` blocks of the class after it lie inside it, as one block of
    // every class does.
    unsafe {
        let page_ref = &*page;
        let size = SIZES[class] as usize;
        let count = (FIRST_CARVE / size).max(1);
        let start = page.cast::<u8>().add(HEADER);
        for i in 1..count {
            let next = if i + 1 < count {
                start.add((i + 1) * size).cast::<Free>()
            } else {
                ptr::null_mut()
            };
            start.add(i * size).cast::<Free>().write(Free { next });
        }
        page_ref.carved.set((HEADER + count * size) as u32);
        page_ref.free.set(if count > 1 {
            start.add(size).cast()
        } else {
            ptr::null_mut()
        });
        page_ref.used.set(1);
        start
    }
}

/// A block of the page's own list, its frees by others or its fresh bytes;
/// null where it has none.
unsafe fn from_page(page: *mut Page, class: usize) -> *mut u8 {
    // SAFETY: the caller owns the page; its blocks lie inside it.
    unsafe {
        let page_ref = &*page;
        let mut block = page_ref.free.get();
        if block.is_null() {
            block = page_ref.remote.swap(ptr::null_mut(), Ordering::Acquire);
            if !block.is_null() {
                let mut back = 0;
                let mut at = block;
                while !at.is_null() {
                    back += 1;
                    at = (*at).next;
                }
                page_ref.used.set(page_ref.used.get() - back);
            }
        }
        if block.is_null() {
            let size = SIZES[class] as usize;
            let carved = page_ref.carved.get() as usize;
            if carved + size > PAGE {
                return ptr::null_mut();
            }
            let end = ((carved / CARVE + 1) * CARVE).max(carved + size).min(PAGE);
            let count = (end - carved) / size;
            let start = page.cast::<u8>().add(carved);
            for i in 1..count {
                let next = if i + 1 < count {
                    start.add((i + 1) * size).cast::<Free>()
                } else {
                    ptr::null_mut()
                };
                start.add(i * size).cast::<Free>().write(Free { next });
            }
            page_ref.carved.set((carved + count * size) as u32);
            page_ref.free.set(if count > 1 {
                start.add(size).cast()
            } else {
                ptr::null_mut()
            });
            page_ref.used.set(page_ref.used.get() + 1);
            return start;
        }
        page_ref.free.set((*block).next);
        page_ref.used.set(page_ref.used.get() + 1);
        block.cast()
    }
}

/// Moves each full page others freed into back to its class's pages with
/// room; whether there was one.
unsafe fn reopen(heap: &Heap) -> bool {
    let mut any = false;
    for class in 0..CLASSES {
        let mut page = heap.full[class].get();
        while !page.is_null() {
            // SAFETY: the heap's owner walks its own list.
            unsafe {
                let next = (*page).next.get();
                if !(*page).remote.load(Ordering::Relaxed).is_null() {
                    unlink(&heap.full[class], page);
                    (*page).full.set(false);
                    second(&heap.pages[class], page);
                    any = true;
                }
                page = next;
            }
        }
    }
    any
}

/// Writes a fresh header at `page` and puts it first in the pool.
///
/// # Safety
/// `page` is `PAGE` bytes aligned to their size that nothing else reaches.
unsafe fn pooled(shared: &mut Shared, page: *mut Page) {
    // SAFETY: the caller's.
    unsafe {
        page.write(Page {
            free: Cell::new(ptr::null_mut()),
            used: Cell::new(0),
            class: Cell::new(0),
            carved: Cell::new(HEADER as u32),
            full: Cell::new(false),
            heap: AtomicPtr::new(ptr::null_mut()),
            next: Cell::new(shared.pages),
            prev: Cell::new(ptr::null_mut()),
            remote: AtomicPtr::new(ptr::null_mut()),
        });
    }
    shared.pages = page;
}

// A page of the pool is a segment of a task's block.
const _: () = assert!(PAGE == crate::BLOCK);

/// **A segment for a task's block** (ADR-327 D20): a page of the pool, null
/// where the system refuses.
#[cfg(not(kani))]
pub(crate) fn segment_taken() -> *mut u8 {
    empty_page().cast()
}

/// **A segment a task's block no longer holds**, back in the pool for any
/// thread's next segment or page.
///
/// # Safety
/// `memory` came from [`segment_taken`], and nothing points into it.
#[cfg(not(kani))]
pub(crate) unsafe fn segment_given(memory: *mut u8) {
    // SAFETY: a page of the pool, the caller's alone until it is pushed.
    SHARED.with(|shared| unsafe { pooled(shared, memory.cast()) });
}

/// Under `cfg(kani)` a segment is an allocation of its own: Kani knows no
/// `mmap` (ADR-proof-kani-v1 D4).
#[cfg(kani)]
pub(crate) fn segment_taken() -> *mut u8 {
    // SAFETY: the layout has a size.
    unsafe { System.alloc(crate::MEMORY) }
}

/// # Safety
/// `memory` came from [`segment_taken`], and nothing points into it.
#[cfg(kani)]
pub(crate) unsafe fn segment_given(memory: *mut u8) {
    // SAFETY: allocated with this layout.
    unsafe { System.dealloc(memory, crate::MEMORY) };
}

/// A page from the pool, or from a new chunk of the system's.
fn empty_page() -> *mut Page {
    SHARED.with(|shared| {
        if shared.pages.is_null() {
            let chunk = platform::map(CHUNK * PAGE);
            if chunk.is_null() {
                return ptr::null_mut();
            }
            // **A page's header is reached from any of its blocks** (`give`):
            // a block handed out carries the provenance of its own bytes only
            // once a `Box` or a `Vec` holds it, so the chunk's is exposed
            // here, once, and `give` takes it back by the header's address.
            // Under Miri a header read through the block's own tag is
            // Undefined Behaviour in both aliasing models (ADR-pointers-v1
            // D11 found it); in the machine code nothing changes.
            chunk.expose_provenance();
            for i in (0..CHUNK).rev() {
                // SAFETY: the chunk holds `CHUNK` pages, zeroed or written
                // here before they are read.
                unsafe { pooled(shared, chunk.add(i * PAGE).cast()) };
            }
        }
        let page = shared.pages;
        // SAFETY: a page of the pool is no heap's.
        shared.pages = unsafe { (*page).next.get() };
        page
    })
}

/// **Frees a block of a class**: onto its page's list where this thread owns
/// the page, else onto the page's list of frees by others. `size` is the
/// size the block was asked for.
#[inline(always)]
unsafe fn give(block: *mut u8, size: usize) {
    // The page's header by the chunk's provenance, exposed in `empty_page`:
    // the header lies outside the block, which `block`'s own provenance
    // covers alone (ADR-pointers-v1 D11: Miri refuses the read through it).
    let page = ptr::with_exposed_provenance_mut::<Page>(block.addr() & !(PAGE - 1));
    let heap = HEAP.with(Cell::get);
    // SAFETY: a block of a class lies in a page, and the page's header is
    // written before its first block was handed out.
    unsafe {
        let owner = (*page).heap.load(Ordering::Relaxed);
        if owner != heap {
            return given_by_other(page, owner, block, size);
        }
        let link = linked(block, size, (*page).free.get());
        (*page).free.set(link);
        let used = (*page).used.get() - 1;
        (*page).used.set(used);
        if used == 0 || (*page).full.get() {
            given_back(heap, page);
        }
    }
}

/// **Writes the free list's link `next` into `block`** and answers the
/// block as the list holds it, by the chunk's provenance: what takes it
/// again reads and hands it out long after the caller's pointer ended.
///
/// The link is written through `block` itself, the caller's pointer: the
/// value freed may still be held by a function running (a `Box` handed in
/// and dropped there), and a write through another pointer would be a
/// foreign write to it, which Miri refuses in both aliasing models. A block
/// asked for with fewer bytes than the link takes (a one-byte `Box`) has
/// `block`'s provenance on those bytes only; under Miri the rest of the link
/// goes in by the chunk's. In the machine code both are the one store.
///
/// # Safety
///
/// `block` is a block of a class, of at least the link's size, that nothing
/// reads any more; `size` is what it was asked for.
#[inline(always)]
unsafe fn linked(block: *mut u8, size: usize, next: *mut Free) -> *mut Free {
    let link = ptr::with_exposed_provenance_mut::<Free>(block.addr());
    const WORD: usize = std::mem::size_of::<*mut Free>();
    // SAFETY: the block holds a whole link (the smallest class is a word),
    // and the first `own` bytes lie inside what `block` was handed out for.
    unsafe {
        if cfg!(miri) && size < WORD {
            let bytes = (&raw const next).cast::<u8>();
            ptr::copy_nonoverlapping(bytes, block, size);
            ptr::copy_nonoverlapping(bytes.add(size), link.cast::<u8>().add(size), WORD - size);
        } else {
            block.cast::<Free>().write(Free { next });
        }
    }
    link
}

/// A block freed by a thread that does not own its page.
#[cold]
#[inline(never)]
unsafe fn given_by_other(page: *mut Page, owner: *mut Heap, block: *mut u8, size: usize) {
    // SAFETY: the page and its owner heap are never freed; the remote list
    // and the count of frees are atomic, the rest of the page untouched.
    unsafe {
        let remote = &(*page).remote;
        let mut head = remote.load(Ordering::Relaxed);
        loop {
            let link = linked(block, size, head);
            match remote.compare_exchange_weak(head, link, Ordering::Release, Ordering::Relaxed) {
                Ok(_) => break,
                Err(now) => head = now,
            }
        }
        (*owner).pending.fetch_add(1, Ordering::Release);
    }
}

/// A local free that left the page empty or reopened a full one.
#[cold]
#[inline(never)]
unsafe fn given_back(heap: *mut Heap, page: *mut Page) {
    // SAFETY: this thread owns the heap and the page.
    unsafe {
        let heap = &*heap;
        let class = (*page).class.get() as usize;
        if (*page).full.get() {
            unlink(&heap.full[class], page);
            (*page).full.set(false);
            second(&heap.pages[class], page);
        }
        // The first page stays, so a class freeing and taking its last
        // block does not go to the pool each time.
        if (*page).used.get() == 0 && heap.pages[class].get() != page {
            unlink(&heap.pages[class], page);
            (*page).heap.store(ptr::null_mut(), Ordering::Relaxed);
            SHARED.with(|shared| {
                (*page).next.set(shared.pages);
                shared.pages = page;
            });
        }
    }
}

/// Puts `page` first on the list at `head`.
unsafe fn push(head: &Cell<*mut Page>, page: *mut Page) {
    // SAFETY: the caller owns the list and the page.
    unsafe {
        let first = head.get();
        (*page).prev.set(ptr::null_mut());
        (*page).next.set(first);
        if !first.is_null() {
            (*first).prev.set(page);
        }
    }
    head.set(page);
}

/// Puts `page` second on the list at `head`, so the first stays the one
/// allocated from.
unsafe fn second(head: &Cell<*mut Page>, page: *mut Page) {
    let first = head.get();
    if first.is_null() {
        return unsafe { push(head, page) };
    }
    // SAFETY: the caller owns the list and the page.
    unsafe {
        let next = (*first).next.get();
        (*page).prev.set(first);
        (*page).next.set(next);
        if !next.is_null() {
            (*next).prev.set(page);
        }
        (*first).next.set(page);
    }
}

/// Takes `page` off the list at `head`.
unsafe fn unlink(head: &Cell<*mut Page>, page: *mut Page) {
    // SAFETY: the caller owns the list, and `page` is on it.
    unsafe {
        let prev = (*page).prev.get();
        let next = (*page).next.get();
        if prev.is_null() {
            head.set(next);
        } else {
            (*prev).next.set(next);
        }
        if !next.is_null() {
            (*next).prev.set(prev);
        }
        (*page).prev.set(ptr::null_mut());
        (*page).next.set(ptr::null_mut());
    }
}

/// **Memory from the system** (ADR-platform-layer-v1): one call, aligned to
/// a page, null where the system refuses; never given back.
#[cfg(all(any(target_os = "linux", target_os = "android"), not(miri)))]
mod platform {
    use std::ffi::{c_int, c_long, c_void};

    unsafe extern "C" {
        // glibc's `mmap64` on a 64-bit target, the same function under the
        // name Rust's `std` already imports: one symbol fewer for the
        // dynamic loader to look up at every start, about 530 instructions
        // (#4515). On a 32-bit target its offset is wider than `c_long`.
        #[cfg_attr(
            all(target_env = "gnu", target_pointer_width = "64"),
            link_name = "mmap64"
        )]
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: c_int,
            flags: c_int,
            fd: c_int,
            offset: c_long,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> c_int;
    }

    const PROT_READ_WRITE: c_int = 3;
    #[cfg(not(any(target_arch = "mips", target_arch = "mips64")))]
    const MAP_PRIVATE_ANONYMOUS: c_int = 0x02 | 0x20;
    #[cfg(any(target_arch = "mips", target_arch = "mips64"))]
    const MAP_PRIVATE_ANONYMOUS: c_int = 0x02 | 0x800;

    /// `bytes` aligned to a page: a page more is mapped, and what lies
    /// before and after the aligned run is unmapped.
    pub(super) fn map(bytes: usize) -> *mut u8 {
        let whole = bytes + super::PAGE;
        // SAFETY: an anonymous private mapping touches no existing memory.
        let at = unsafe {
            mmap(
                std::ptr::null_mut(),
                whole,
                PROT_READ_WRITE,
                MAP_PRIVATE_ANONYMOUS,
                -1,
                0,
            )
        };
        if at as isize == -1 {
            return std::ptr::null_mut();
        }
        let at = at.cast::<u8>();
        let before = at.align_offset(super::PAGE);
        let after = whole - before - bytes;
        // SAFETY: both runs lie in the mapping just made, and nothing points
        // into them.
        unsafe {
            if before != 0 {
                munmap(at.cast(), before);
            }
            if after != 0 {
                munmap(at.add(before + bytes).cast(), after);
            }
            at.add(before)
        }
    }
}

/// **Memory from the system** (ADR-platform-layer-v1): one call, aligned to
/// the allocation granularity of 64 KiB, null where the system refuses.
#[cfg(all(windows, not(miri)))]
mod platform {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(addr: *mut c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
    }

    const MEM_COMMIT_RESERVE: u32 = 0x1000 | 0x2000;
    const PAGE_READWRITE: u32 = 0x04;

    pub(super) fn map(bytes: usize) -> *mut u8 {
        // SAFETY: a fresh reservation touches no existing memory.
        unsafe {
            VirtualAlloc(
                std::ptr::null_mut(),
                bytes,
                MEM_COMMIT_RESERVE,
                PAGE_READWRITE,
            )
        }
        .cast()
    }
}

/// **Memory from the system** where no platform call is written (and under
/// Miri): `System`, aligned to a page.
#[cfg(any(miri, not(any(target_os = "linux", target_os = "android", windows))))]
mod platform {
    use std::alloc::{GlobalAlloc, Layout, System};

    pub(super) fn map(bytes: usize) -> *mut u8 {
        match Layout::from_size_align(bytes, super::PAGE) {
            // SAFETY: a layout with a size.
            Ok(layout) => unsafe { System.alloc_zeroed(layout) },
            Err(_) => std::ptr::null_mut(),
        }
    }
}
