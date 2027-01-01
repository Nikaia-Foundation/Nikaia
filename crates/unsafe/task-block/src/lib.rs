//! **A task's memory block** ([ADR-327](../../../docs/specification/adr/adr-327.md)
//! D4, D5, D10, D12; #490 step 3), and the lists and text that may be refused
//! by it. Every `unsafe`, and the argument for it, is listed in `README.md`
//! (ADR-218); the caller is `nikaia-std` (`src/block.rs`, `src/task.rs`).
//!
//! A task allocates from a block of its own, and the block is its budget. The
//! block is 16 pages of 4 KiB, each counting what it holds (D12): an
//! allocation moves a pointer through the current page and adds one to the
//! page's count, a free takes one off, and a page whose count drops to nothing
//! starts over (the current one) or is free again (any other). More than a
//! page takes a run of free pages. So a task can allocate again what it freed
//! (D10), and its end hands the block back whole, whatever it still held.
//!
//! **Where a value lives is known while building** (D19): a [`Place`], the
//! task's block or outside it, where `std`'s global allocator answers (D8,
//! D9), handed to the operations that allocate, never kept in the value; where
//! the build cannot tell, the address answers ([`Where`]). Where a value
//! is *freed* is decided by its address: a pointer inside the running task's
//! block goes back to it, any other to the global allocator. So a list placed
//! in the block but built where no task runs (`main`, a thread of a Rust
//! library) lives outside, and is freed there.
//!
//! **A block value never leaves its task** (D9): the emitter places in the
//! block only what cannot outlive the task, and a value is freed while the
//! task that holds it is polled. Which allocation sites are in the block is
//! the emitter's decision (#490 step 5); until it decides, every site is
//! outside.
//!
//! **A full block refuses, it does not panic**: [`Where::allocate`] hands back
//! an `AllocError`, a collection's `try_reserve` hands it on, and the
//! collection's call ends the task in [`full`], outside the allocator (D6).
//! That is why every growth of [`List`] and [`Text`] goes through
//! `try_reserve`: a plain `push` would abort the process on a refusal.
//!
//! **A block is a chain of segments up to the task's budget** (D15): a full
//! segment is followed by the next while the segments held stay within the
//! budget the strategy gave the task when it started, a segment emptied whole
//! is given back, and more than a segment takes a run of whole segments,
//! counted as many. The hot path inside the current segment is the one of a
//! single block; the chain is reached only where it is full, and a free only
//! where its pointer is not in the current segment.
//!
//! The pages are the measured prototype's (`benches/taskblock/src/pages.rs`,
//! 0.0.1366: -38.5 % instructions against `malloc` on short tasks, -38.7 % on
//! one long task).

#![deny(unsafe_op_in_unsafe_fn)]

use allocator_api2::alloc::{Global, Layout};
use std::alloc::{GlobalAlloc, System};
use std::cell::{Cell, UnsafeCell};
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// A segment's size (D12, D15): a block is a chain of them up to the task's
/// budget.
pub const BLOCK: usize = 64 * 1024;

/// A page's size.
const PAGE: usize = 4 * 1024;
/// **What every turn cut ends on** (#3859): a cut aligned to it or less is
/// bumped with no rounding.
const GRAIN: usize = 8;

/// Pages in a block.
const PAGES: usize = BLOCK / PAGE;

/// Every page free.
const ALL: u32 = if PAGES == 32 {
    u32::MAX
} else {
    (1 << PAGES) - 1
};

/// The pages a run of `pages` takes, as bits from the first.
#[inline]
fn run_bits(pages: usize) -> u32 {
    if pages >= 32 {
        u32::MAX
    } else {
        (1u32 << pages) - 1
    }
}

/// **A task's block**: its memory, taken when it first allocates in it, and
/// what each page holds. A task owns one and puts it in place while it is
/// polled ([`Entered`]).
pub struct Block {
    /// Where the block's memory starts, null until the task first allocates
    /// in it.
    start: Cell<*mut u8>,
    /// One bit per page that is free.
    free: Cell<u32>,
    /// The page allocations are cut from.
    current: Cell<usize>,
    /// How far into it they have come.
    offset: Cell<usize>,
    /// Where in the block the last cut starts, which may grow where it is.
    last: Cell<usize>,
    /// What each page holds: allocations started in it; a run's pages beyond
    /// its first are counted in its first.
    held: [Cell<u32>; PAGES],
    /// The segments beyond the current one, and the budget (D15). Touched only
    /// where the current segment is full, or a free is not in it.
    chain: UnsafeCell<Chain>,
    /// **What the task holds outside its block** (ADR-327 D9, D10), in bytes:
    /// what [`Counting`] counted while the block was in place, less what was
    /// handed over. A free counts against whoever runs, so it may go below
    /// zero where a task frees what another built.
    outside: Cell<isize>,
    /// **The turn region** (ADR-327 D18): the space a [`place::Turn`] cut
    /// is bumped from, null where no turn of the task is open (its cuts then
    /// go to the pages).
    turn_base: Cell<*mut u8>,
    /// How far into `turn_base` the turn's cuts have come.
    turn_at: Cell<usize>,
    /// Where `turn_base`'s space ends, 0 where no turn is open.
    turn_end: Cell<usize>,
    /// Where in `turn_base` the cuts that may grow in place start: the last
    /// cut, the one that ends at `turn_at`, grows where it is if it starts
    /// here or later (#3859: set by a mark, not by every cut).
    turn_floor: Cell<usize>,
    /// The bytes cut from the region since the block began, for the
    /// thread's tally (ADR-testing-v1 D12): a reset gives back what its turn cut.
    turn_bytes: Cell<usize>,
    /// The region's cuts and growths since the block began, the requests
    /// of ADR-testing-v1 D11 it met (#3859): counted here, not in the thread's
    /// [`TALLY`], so a cut touches no thread-local.
    turn_cuts: Cell<usize>,
    /// What of `turn_cuts` and `turn_bytes` the thread's tally holds
    /// already: the rest is added where the block leaves its thread or the
    /// tally is read ([`Block::settle_tally`]), never at a turn's end
    /// (#4060); the differences wrap, so a turn's end that takes
    /// `turn_bytes` below them is settled right.
    tallied_cuts: Cell<usize>,
    tallied_bytes: Cell<usize>,
    /// The region's own 16 KiB, taken from the system at the task's first
    /// turn and held with the block, counted as its bytes against the budget
    /// (not as a segment, which it would keep from being given back); null
    /// until then.
    turn_space: Cell<*mut u8>,
    /// How many chunks the open turns hold in the region cuts go to (the
    /// spill): 0 on the hot path.
    turn_chunks: Cell<usize>,
    /// How many chunks they hold in every region (D21).
    turn_held: Cell<usize>,
    /// The chunks themselves, where each starts and how many segments it
    /// is; reached only where a region is full or a chunk is asked for.
    chunks: UnsafeCell<Vec<(*mut u8, usize)>>,
    /// The numbers of the chunks that are one segment, aligned to it: a
    /// free looks its address up in one step, however many chunks a turn
    /// took (a tree of many chunks freed node by node).
    turn_numbered: UnsafeCell<HashSet<usize, BuildHasherDefault<Numbers>>>,
    /// How many chunks are runs of more than one segment, for a value over
    /// a segment, which only a walk of the chunks finds.
    turn_runs: Cell<usize>,
    /// **The turn's other regions** (ADR-327 D21), null until one is taken:
    /// most blocks never do. The `turn_*` fields and `chunks` are always the
    /// region cuts go to, so a cut reads nothing here.
    regions: Cell<*mut Regions>,
    /// **Which segment numbers may be the block's** (#3596): a bit per hash
    /// of each number its memory covers - the current segment, the parked
    /// ones, the runs, the turn's space and its chunks - built again on
    /// every cold path that changes them. A free or a growth asks the
    /// address of every value it is not told the place of (D19), most of
    /// them outside the block; a clear bit answers "outside" in a few
    /// instructions, before any of the block's own checks.
    held_filter: Cell<u64>,
}

/// **The region's own space** (ADR-327 D18): four D12 pages.
pub const TURN: usize = 4 * PAGE;

const TURN_LAYOUT: std::alloc::Layout = match std::alloc::Layout::from_size_align(TURN, PAGE) {
    Ok(layout) => layout,
    Err(_) => panic!("the turn space's layout"),
};

/// **How many regions a turn may have** (ADR-327 D21): its own, 0, and three
/// for values whose lives cross.
pub const REGIONS: usize = 4;

const REGIONS_LAYOUT: std::alloc::Layout = std::alloc::Layout::new::<Regions>();

/// **The regions cuts do not go to now** (ADR-327 D21).
#[derive(Default)]
struct Regions {
    /// The region cuts go to, whose fields are the block's.
    now: usize,
    /// One bit per region that is taken and not emptied since.
    taken: u8,
    /// Of those, the ones an outer [`Lives`] took: an inner one neither
    /// cuts into them nor empties them.
    outer: u8,
    /// Each region's fields while it is not `now`; `now`'s entry is empty.
    parked: [Region; REGIONS],
}

/// A region's fields while cuts go to another ([`Block::region_to`]).
#[derive(Default)]
struct Region {
    base: Cell<*mut u8>,
    at: Cell<usize>,
    end: Cell<usize>,
    floor: Cell<usize>,
    /// Its bytes, which the thread's tally holds already.
    bytes: Cell<usize>,
    count: Cell<usize>,
    chunks: Vec<(*mut u8, usize)>,
}

/// **A block's other segments** (D15): reached only on the cold paths.
struct Chain {
    /// How many segments the block may hold, the current one included.
    budget: usize,
    /// **The decision of the budget, where it is not taken yet** (ADR-327
    /// D15 as amended, supervisor, 2026-12-06): `main`'s block decides when
    /// it first needs more than its first segment, not before `main` runs.
    undecided: Option<fn() -> usize>,
    /// Segments held beyond the current one: the parked ones and the runs.
    extra: usize,
    /// Segments that were current once and hold something still.
    parked: Vec<Parked>,
    /// **Where each parked segment is in `parked`**, by its number (its
    /// start over [`BLOCK`], segments being aligned to their size): a free
    /// beyond the current segment finds its own in one look-up, not a walk
    /// over every parked one, which a task holding a large tree pays per
    /// node (#1879).
    numbered: HashMap<usize, usize, BuildHasherDefault<Numbers>>,
    /// **Where in `parked` the last free beyond the current segment found
    /// its own** (#3859): a tree is freed in about the order it was built,
    /// so the next free is mostly in the same segment, and one comparison
    /// spares the look-up. Only a hint: checked against the segment there.
    hint: usize,
    /// Runs of whole segments, one allocation each: where it starts and how
    /// many segments it is.
    runs: Vec<(*mut u8, usize)>,
}

/// **The bit of `number` in [`Block::held_filter`]**: its low six bits, so
/// 64 neighbouring segments have 64 bits, and a free's test is a shift and
/// a bit test (#4060: the hash's multiplication cost two instructions a
/// free, and spread neighbours no better).
#[inline(always)]
fn filter_bit(number: usize) -> u64 {
    1 << (number % 64)
}

/// **A hash of a segment's number**: one multiplication, whose high bits the
/// table reads; the numbers are addresses over [`BLOCK`], so neighbours.
#[derive(Default)]
struct Numbers(u64);

impl Hasher for Numbers {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0.rotate_left(8) ^ u64::from(byte)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
    }

    fn write_usize(&mut self, number: usize) {
        self.0 = (number as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }
}

/// The number of the segment `ptr` is in, segments being aligned to
/// [`BLOCK`].
#[inline(always)]
fn number(ptr: *mut u8) -> usize {
    ptr.addr() / BLOCK
}

/// **A segment that is not the current one**: the fields of [`Block`]'s
/// current segment, kept while another is cut from.
struct Parked {
    start: *mut u8,
    free: u32,
    current: usize,
    offset: usize,
    last: usize,
    held: [u32; PAGES],
}

impl Parked {
    /// Whether `ptr` is in this segment.
    fn ours(&self, ptr: *mut u8) -> bool {
        ptr >= self.start && ptr.addr() < self.start.addr() + BLOCK
    }

    /// Room for `pages`: a free run, the current page counted where it
    /// holds nothing.
    fn has_room(&self, pages: usize) -> bool {
        let idle = if self.held[self.current] == 0 {
            1 << self.current
        } else {
            0
        };
        fit(self.free | idle, pages).is_some()
    }

    /// Give back an allocation of `size` bytes at `ptr`, as [`Block::give`]
    /// does in the current segment. Whether the segment holds nothing now.
    fn give(&mut self, ptr: *mut u8, size: usize) -> bool {
        let page = (ptr.addr() - self.start.addr()) / PAGE;
        self.held[page] -= 1;
        if self.held[page] == 0 {
            if size > PAGE {
                self.free |= run_bits(size.div_ceil(PAGE)) << page;
            } else if page == self.current {
                self.offset = 0;
                self.last = usize::MAX;
            } else {
                self.free |= 1 << page;
            }
        }
        self.free | (1 << self.current) == ALL && self.held[self.current] == 0
    }
}

/// Where a run of `pages` free pages starts in `free`.
fn fit(free: u32, pages: usize) -> Option<usize> {
    if pages > PAGES {
        return None;
    }
    let want = run_bits(pages);
    (0..=PAGES - pages).find(|&p| (free >> p) & want == want)
}

/// **Segments taken from the system and not given back**, by every block and
/// every thread's spares: what the tasks hold, for `task::Load` (D15). Counted
/// only where a segment comes from the pool or goes back to it, so a task
/// served from a spare does not touch it. What lies in the pool is held by no
/// task.
static SEGMENTS: AtomicUsize = AtomicUsize::new(0);

/// **The bytes the tasks' blocks hold** (D15), spares included.
pub fn held() -> usize {
    SEGMENTS.load(Ordering::Relaxed) * BLOCK
}

/// A segment from the thread's spares or the program's pool of pages
/// (ADR-327 D20); null where the system refuses.
fn segment() -> *mut u8 {
    let spare = SPARE.try_with(|spare| {
        let mut all = spare.0.get();
        let found = all
            .iter_mut()
            .find(|p| !p.is_null())
            .map(|p| std::mem::replace(p, std::ptr::null_mut()));
        spare.0.set(all);
        found
    });
    match spare.ok().flatten() {
        Some(memory) => memory,
        None => {
            let memory = classes::segment_taken();
            if !memory.is_null() {
                SEGMENTS.fetch_add(1, Ordering::Relaxed);
            }
            memory
        }
    }
}

/// Hand a segment back, to the thread's spares or the program's pool.
fn hand_back(memory: *mut u8) {
    let kept = SPARE.try_with(|spare| {
        let mut all = spare.0.get();
        let slot = all.iter_mut().find(|p| p.is_null());
        let kept = slot.map(|p| *p = memory).is_some();
        spare.0.set(all);
        kept
    });
    if kept != Ok(true) {
        // SAFETY: `memory` is a segment, and nothing points into it.
        unsafe { classes::segment_given(memory) };
        SEGMENTS.fetch_sub(1, Ordering::Relaxed);
    }
}

/// The layout of a run of `segments` whole segments.
fn run_layout(segments: usize) -> std::alloc::Layout {
    match std::alloc::Layout::from_size_align(segments * BLOCK, PAGE) {
        Ok(layout) => layout,
        Err(_) => MEMORY,
    }
}

// SAFETY: the block's memory is the task's alone, and the task, which may move
// between threads between polls, is the only one that reaches it: through
// `CURRENT`, only while it is polled.
unsafe impl Send for Block {}

impl Default for Block {
    /// A block of one segment: a shared value's, or a task's without a
    /// strategy's budget.
    fn default() -> Block {
        Block::with_budget(BLOCK)
    }
}

impl Block {
    /// **A block that may hold `bytes`** (D15): as many whole segments, one at
    /// least.
    pub fn with_budget(bytes: usize) -> Block {
        Block {
            start: Cell::new(std::ptr::null_mut()),
            free: Cell::new(0),
            current: Cell::new(0),
            offset: Cell::new(0),
            last: Cell::new(usize::MAX),
            held: [const { Cell::new(0) }; PAGES],
            chain: UnsafeCell::new(Chain {
                budget: (bytes / BLOCK).max(1),
                undecided: None,
                extra: 0,
                parked: Vec::new(),
                numbered: HashMap::default(),
                hint: 0,
                runs: Vec::new(),
            }),
            outside: Cell::new(0),
            turn_base: Cell::new(std::ptr::null_mut()),
            turn_at: Cell::new(0),
            turn_end: Cell::new(0),
            turn_floor: Cell::new(0),
            turn_bytes: Cell::new(0),
            turn_cuts: Cell::new(0),
            tallied_cuts: Cell::new(0),
            tallied_bytes: Cell::new(0),
            turn_space: Cell::new(std::ptr::null_mut()),
            turn_chunks: Cell::new(0),
            turn_held: Cell::new(0),
            chunks: UnsafeCell::new(Vec::new()),
            turn_numbered: UnsafeCell::new(HashSet::default()),
            turn_runs: Cell::new(0),
            regions: Cell::new(std::ptr::null_mut()),
            held_filter: Cell::new(0),
        }
    }

    /// **A block whose budget `decide` gives, asked the first time the
    /// budget matters** (ADR-327 D15 as amended, supervisor, 2026-12-06):
    /// where it needs a second segment, a run, a value taken over or its
    /// budget is asked. One segment until then, which needs no budget.
    pub fn deciding(decide: fn() -> usize) -> Block {
        let block = Block::with_budget(BLOCK);
        // SAFETY: the block was made here and nothing else reaches it yet.
        unsafe { (*block.chain.get()).undecided = Some(decide) };
        block
    }

    /// Take the decision [`Block::deciding`] left, if it is still open.
    #[inline]
    fn settle(&self) {
        // SAFETY: as in `next`; the borrow ends on this line.
        if unsafe { (*self.chain.get()).undecided.is_some() } {
            self.decide();
        }
    }

    #[cold]
    #[inline(never)]
    fn decide(&self) {
        // SAFETY: as in `next`; the borrow ends on this line, before `decide`
        // runs, which may allocate and so reach this block again.
        let Some(decide) = (unsafe { (*self.chain.get()).undecided.take() }) else {
            return;
        };
        // What the decision reads and builds is the runtime's own (D9).
        let bytes = {
            let _outside = outside();
            decide()
        };
        // SAFETY: as above.
        unsafe { (*self.chain.get()).budget = (bytes / BLOCK).max(1) };
    }
}

thread_local! {
    /// The block of the task this thread is polling, null where none is.
    static CURRENT: Cell<*const Block> = const { Cell::new(std::ptr::null()) };
    /// **Blocks of tasks that ended**, kept for the next task on this thread:
    /// a short task then costs no call to the system for its memory.
    static SPARE: Spares = const { Spares(Cell::new([std::ptr::null_mut(); SPARES])) };
    /// **What this thread asked of the allocator** (ADR-testing-v1 D11, D12): how
    /// many times it requested memory, and the bytes it holds now. Constant
    /// and without a destructor, so the allocator may read it at any time,
    /// a thread's last frees included.
    static TALLY: Tally = const {
        Tally {
            allocations: Cell::new(0),
            usage: Cell::new(0),
            counted: Cell::new(0),
            mark: Cell::new(0),
        }
    };
    /// **What a free asks first** (#4060): the block in place's turn space
    /// and filter, copied beside [`CURRENT`] so a free reads them without
    /// reaching the block ([`quick_of`]).
    static QUICK: Quick = const {
        Quick {
            turn_from: Cell::new(NO_SPACE),
            filter: Cell::new(0),
        }
    };
}

/// [`QUICK`]'s two words.
struct Quick {
    /// The address the block in place's turn space starts at, [`NO_SPACE`]
    /// where it has none or no block is in place.
    turn_from: Cell<usize>,
    /// The block in place's [`Block::held_filter`], 0 where none is.
    filter: Cell<u64>,
}

/// **No turn space**: an address `TURN` below the top of the address space,
/// so no pointer is within `TURN` past it.
const NO_SPACE: usize = TURN.wrapping_neg();

/// Copy `block`'s turn space and filter into [`QUICK`], or none where null:
/// on every change of the block in place, and of the block's space or filter
/// while it is in place.
#[inline]
fn quick_of(block: *const Block) {
    // SAFETY: a block in place lives while its `Entered` does, and this is
    // called where it is in place or just leaves it.
    let (from, filter) = match unsafe { block.as_ref() } {
        Some(block) => {
            let space = block.turn_space.get();
            let from = if space.is_null() {
                NO_SPACE
            } else {
                space.addr()
            };
            (from, block.held_filter.get())
        }
        None => (NO_SPACE, 0),
    };
    QUICK.with(|quick| {
        quick.turn_from.set(from);
        quick.filter.set(filter);
    });
}

/// [`QUICK`]'s turn space start and filter.
#[inline(always)]
fn quick() -> (usize, u64) {
    QUICK.with(|quick| (quick.turn_from.get(), quick.filter.get()))
}

/// **A thread's start, set under `cfg(kani)`** (ADR-proof-kani-v1 D4
/// amendment 2, ADR-platform-layer-v1): Kani's contract mode starts every
/// static at an arbitrary value, these thread-locals included, and a free
/// then reads a block in place that no thread has. Each contract harness
/// the emitter writes calls this first: it puts the runtime's thread-locals
/// back to the values a thread starts with (no block in place, no turn
/// space, no spares, nothing tallied, no heap). An assignment, not an
/// assumption.
#[cfg(kani)]
pub fn kani_thread_start() {
    CURRENT.with(|current| current.set(std::ptr::null()));
    quick_of(std::ptr::null());
    SPARE.with(|spare| spare.0.set([std::ptr::null_mut(); SPARES]));
    TALLY.with(|tally| {
        tally.allocations.set(0);
        tally.usage.set(0);
        tally.counted.set(0);
        tally.mark.set(0);
    });
    classes::thread_start();
}

/// A thread's two counts of [`TALLY`], and what of them [`Counting`] met.
struct Tally {
    allocations: Cell<i64>,
    usage: Cell<i64>,
    /// **The bytes [`Counting`] counted on this thread** (ADR-327 D9,
    /// #2379): the global allocator's, not the blocks' own.
    counted: Cell<i64>,
    /// **`counted` when the block in place last took its share**: what was
    /// counted since is that block's `outside` too, taken into it where it
    /// leaves the thread ([`swap_current`]) or its count is read
    /// ([`Block::outside_now`]). So an allocation updates this one
    /// thread-local, not the block as well.
    mark: Cell<i64>,
}

/// One request of `bytes` and a change of `bytes` in use on this thread
/// (ADR-testing-v1): `requested` says whether it was a request for memory.
#[inline(always)]
fn tally(requested: bool, bytes: isize) {
    TALLY.with(|tally| {
        if requested {
            tally
                .allocations
                .set(tally.allocations.get().wrapping_add(1));
        }
        tally
            .usage
            .set(tally.usage.get().wrapping_add(bytes as i64));
    });
}

/// [`tally`] of what [`Counting`] met: the global allocator's, so held
/// outside the block in place too, which takes its share of [`Tally::counted`]
/// (ADR-327 D9, #2379). One thread-local, three of its cells.
#[inline(always)]
fn tally_counted(requested: bool, bytes: isize) {
    TALLY.with(|tally| {
        if requested {
            tally
                .allocations
                .set(tally.allocations.get().wrapping_add(1));
        }
        tally
            .usage
            .set(tally.usage.get().wrapping_add(bytes as i64));
        tally
            .counted
            .set(tally.counted.get().wrapping_add(bytes as i64));
    });
}

/// **How many times the calling thread has requested memory** since it
/// started (ADR-testing-v1 D11): `std::mem::allocations()`.
#[inline]
pub fn allocations() -> i64 {
    if let Some(block) = current() {
        block.settle_tally();
    }
    TALLY.with(|tally| tally.allocations.get())
}

/// **The calling thread's bytes in use** (ADR-testing-v1 D12): what it allocated
/// less what it freed, negative where it freed more; `std::mem::usage()`.
#[inline]
pub fn usage() -> i64 {
    if let Some(block) = current() {
        block.settle_tally();
    }
    TALLY.with(|tally| tally.usage.get())
}

/// [`Block::settle_tally`] of the block behind `block`, where there is one.
#[inline]
fn settle_tally_of(block: *const Block) {
    // SAFETY: a block in place lives while its `Entered` does, and this is
    // called where it is in place or just leaves it.
    if let Some(block) = unsafe { block.as_ref() } {
        block.settle_tally();
    }
}

/// How many ended tasks' blocks a thread keeps.
const SPARES: usize = 4;

/// A thread's spare blocks, handed back to the system with the thread.
struct Spares(Cell<[*mut u8; SPARES]>);

/// Under `cfg(kani)` a thread's spares have no destructor (ADR-proof-kani-v1
/// D4): Kani cannot compile a `thread_local!` destructor's registration, and
/// a harness never ends its thread, so the spare cache itself stays checked.
#[cfg(not(kani))]
impl Drop for Spares {
    fn drop(&mut self) {
        for memory in self.0.get() {
            if !memory.is_null() {
                // SAFETY: a spare is a segment, and nothing holds it.
                unsafe { classes::segment_given(memory) };
                SEGMENTS.fetch_sub(1, Ordering::Relaxed);
            }
        }
    }
}

/// The layout of a block's memory, aligned to its size, so the segment an
/// address is in is the address over [`BLOCK`] ([`number`]).
const MEMORY: std::alloc::Layout = match std::alloc::Layout::from_size_align(BLOCK, BLOCK) {
    Ok(layout) => layout,
    Err(_) => panic!("a block's layout"),
};

/// **A full block ends the task** (D6), here and not in the allocator, which
/// only refuses. Cold: a task that fits its block never comes here. It unwinds
/// as a panic does, so the cleanups run, but past the panic hook: the task did
/// not crash, it ran out of its budget, and whoever waits for it is told so
/// with `task::OverBudget` (ADR-327 D13, ADR-async-v7 D19).
#[cold]
#[inline(never)]
pub fn full() -> ! {
    std::panic::resume_unwind(Box::new(OverBudget))
}

/// **What a full block unwinds with** (ADR-327 D13): the task's edge tells it
/// from a panic by this payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverBudget;

impl std::fmt::Display for OverBudget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the task is over its memory budget")
    }
}

impl Block {
    /// `size` bytes aligned to `align` from the current page, a fresh one
    /// where it is too short, or a run of pages for more than a page; `None`
    /// where the block has no room.
    #[inline(always)]
    fn take(&self, size: usize, align: usize) -> Option<*mut u8> {
        if let Some(cut) = self.take_quick(size, align) {
            return Some(cut);
        }
        if self.start.get().is_null() {
            return self.first(size, align);
        }
        self.take_slow(size, align)
    }

    /// **The cut from the current page, where it has room** (#3560): no call,
    /// so a caller that falls back to [`Block::take`] keeps its fast path
    /// without a frame. `None` where the block has no memory yet or the page
    /// is too short. The block's start is aligned to a segment, so to every
    /// `align` up to a page: the cut is aligned by its offset alone.
    #[inline(always)]
    fn take_quick(&self, size: usize, align: usize) -> Option<*mut u8> {
        debug_assert!(align <= PAGE);
        let start = self.start.get();
        if start.is_null() {
            return None;
        }
        // The current page is one of the block's: the mask drops the index
        // check, whose panic would make every inlined cut keep the value on
        // the stack for its unwinding (#3859).
        debug_assert!(self.current.get() < PAGES);
        let page = self.current.get() % PAGES;
        let base = page * PAGE;
        let at = (base + self.offset.get()).next_multiple_of(align);
        if at + size <= base + PAGE {
            self.offset.set(at + size - base);
            self.last.set(at);
            self.held[page].set(self.held[page].get() + 1);
            // SAFETY: `at + size` is inside the block.
            return Some(unsafe { start.add(at) });
        }
        None
    }

    /// The task's first allocation in its block: the memory is taken now,
    /// from a spare block or the system.
    #[cold]
    fn first(&self, size: usize, align: usize) -> Option<*mut u8> {
        let memory = segment();
        if memory.is_null() {
            return None;
        }
        self.start.set(memory);
        self.refilter();
        self.free.set(ALL & !1);
        self.current.set(0);
        self.offset.set(0);
        self.last.set(usize::MAX);
        for page in &self.held {
            page.set(0);
        }
        self.take(size, align)
    }

    #[cold]
    fn take_slow(&self, size: usize, align: usize) -> Option<*mut u8> {
        let start = self.start.get();
        if size > PAGE {
            return self.run(size.div_ceil(PAGE));
        }
        // The current page is too full. Where it holds nothing (an alignment
        // did not fit), it is free again; else its count frees it later.
        let old = self.current.get();
        if self.held[old].get() == 0 {
            self.free.set(self.free.get() | (1 << old));
        }
        let free = self.free.get();
        if free == 0 {
            // Nothing to cut from: the old page, which holds something, stays
            // current, so its last free starts it over; the next segment
            // serves, where the budget has room.
            return self.next(1, size, align);
        }
        let page = free.trailing_zeros() as usize;
        self.free.set(free & !(1 << page));
        self.current.set(page);
        let base = page * PAGE;
        // A page's start is aligned to every `align` up to a page.
        let at = base;
        self.offset.set(at + size - base);
        self.last.set(at);
        self.held[page].set(1);
        // SAFETY: `align <= PAGE`, so the cut is inside the page.
        Some(unsafe { start.add(at) })
    }

    /// A run of `pages` free pages, held as one allocation of its first.
    #[cold]
    fn run(&self, pages: usize) -> Option<*mut u8> {
        if pages > PAGES {
            return self.whole(pages.div_ceil(PAGES));
        }
        // The current page counts where it holds nothing, or a run of every
        // page would never fit a fresh segment, whose first page is current.
        let current = self.current.get();
        let idle = self.held[current].get() == 0;
        let mut free = self.free.get();
        if idle {
            free |= 1 << current;
        }
        let Some(first) = fit(free, pages) else {
            return self.next(pages, pages * PAGE, PAGE);
        };
        let taken = run_bits(pages) << first;
        let mut left = free & !taken;
        if idle && taken & (1 << current) != 0 {
            // The run took the current page: its first page is current now,
            // full, so the next cut takes a free page.
            self.current.set(first);
            self.offset.set(PAGE);
            self.last.set(usize::MAX);
        } else if idle {
            left &= !(1 << current);
        }
        self.free.set(left);
        self.held[first].set(1);
        // SAFETY: the run is inside the block.
        Some(unsafe { self.start.get().add(first * PAGE) })
    }

    /// **The next segment** (D15), for a cut of `size` bytes that needs
    /// `pages` pages and the current segment has no room for: a parked one
    /// with room, else a new one where the budget allows it; it becomes the
    /// current one and the current one is parked.
    #[cold]
    #[inline(never)]
    fn next(&self, pages: usize, size: usize, align: usize) -> Option<*mut u8> {
        self.settle();
        {
            // SAFETY: the chain is reached only through its block, by the one
            // thread that polls the task, and no other borrow of it lives.
            let chain = unsafe { &mut *self.chain.get() };
            let index = match chain.parked.iter().position(|p| p.has_room(pages)) {
                Some(index) => index,
                None => {
                    if (2 + chain.extra) * BLOCK + self.held_outside() > chain.budget * BLOCK {
                        return None;
                    }
                    let memory = segment();
                    if memory.is_null() {
                        return None;
                    }
                    chain.extra += 1;
                    chain.numbered.insert(number(memory), chain.parked.len());
                    chain.parked.push(Parked {
                        start: memory,
                        free: ALL & !1,
                        current: 0,
                        offset: 0,
                        last: usize::MAX,
                        held: [0; PAGES],
                    });
                    chain.parked.len() - 1
                }
            };
            // The parked one becomes current, the current one takes its
            // place in `parked`.
            chain.numbered.remove(&number(chain.parked[index].start));
            self.swap(&mut chain.parked[index]);
            chain
                .numbered
                .insert(number(chain.parked[index].start), index);
        }
        self.refilter();
        self.take(size, align)
    }

    /// What the task holds outside the block, none where it freed more than
    /// it built.
    #[inline]
    fn held_outside(&self) -> usize {
        let space = if self.turn_space.get().is_null() {
            0
        } else {
            TURN
        };
        usize::try_from(self.outside_now()).unwrap_or(0) + space
    }

    /// **Whether the block holds what it holds within its budget** (D9): its
    /// segments and what it holds outside.
    fn within(&self) -> bool {
        self.settle();
        // SAFETY: as in `next`; only read.
        let chain = unsafe { &*self.chain.get() };
        let segments = if self.start.get().is_null() {
            0
        } else {
            1 + chain.extra
        };
        segments * BLOCK + self.held_outside() <= chain.budget * BLOCK
    }

    /// Exchange the current segment with a parked one.
    fn swap(&self, parked: &mut Parked) {
        parked.start = self.start.replace(parked.start);
        parked.free = self.free.replace(parked.free);
        parked.current = self.current.replace(parked.current);
        parked.offset = self.offset.replace(parked.offset);
        parked.last = self.last.replace(parked.last);
        for (mine, theirs) in self.held.iter().zip(parked.held.iter_mut()) {
            *theirs = mine.replace(*theirs);
        }
    }

    /// **A run of `segments` whole segments** (D15), for more than a segment:
    /// one allocation, counted as that many against the budget.
    #[cold]
    #[inline(never)]
    fn whole(&self, segments: usize) -> Option<*mut u8> {
        self.settle();
        // SAFETY: as in `next`.
        let chain = unsafe { &mut *self.chain.get() };
        if (1 + chain.extra + segments) * BLOCK + self.held_outside() > chain.budget * BLOCK {
            return None;
        }
        // SAFETY: the layout has a size.
        let memory = unsafe { System.alloc(run_layout(segments)) };
        if memory.is_null() {
            return None;
        }
        SEGMENTS.fetch_add(segments, Ordering::Relaxed);
        chain.extra += segments;
        chain.runs.push((memory, segments));
        self.refilter();
        Some(memory)
    }

    /// **Whether `ptr` may be the block's** (#3596): false only where it is
    /// in none of its segments, its turn's space or its chunks.
    #[inline(always)]
    fn may_hold(&self, ptr: *mut u8) -> bool {
        self.held_filter.get() & filter_bit(number(ptr)) != 0
    }

    /// Build [`Block::held_filter`] again from what the block holds now:
    /// every cold path that takes or gives back a segment, a chunk or the
    /// turn's space ends here.
    #[cold]
    #[inline(never)]
    fn refilter(&self) {
        fn admit(filter: &mut u64, start: *mut u8, bytes: usize) {
            if start.is_null() {
                return;
            }
            let first = number(start);
            let last = start.addr().saturating_add(bytes.max(1) - 1) / BLOCK;
            if last - first >= 64 {
                *filter = u64::MAX;
                return;
            }
            // `filter_bit(n)` for each `n` of `first..=last`: the run of
            // `last - first + 1` bits from bit `first % 64`, wrapping. One
            // rotate, not a loop whose turns hang on an address, which Kani
            // cannot bound (#2732).
            let run = u64::MAX >> (63 - (last - first));
            *filter |= run.rotate_left(filter_bit(first).trailing_zeros());
        }
        let mut filter = 0;
        admit(&mut filter, self.start.get(), BLOCK);
        admit(&mut filter, self.turn_space.get(), TURN);
        // SAFETY: as in `next`; only read, and no other borrow lives.
        let chain = unsafe { &*self.chain.get() };
        for parked in &chain.parked {
            admit(&mut filter, parked.start, BLOCK);
        }
        for &(start, segments) in &chain.runs {
            admit(&mut filter, start, segments * BLOCK);
        }
        // SAFETY: as in `chunk`; only read.
        for &(start, segments) in unsafe { &*self.chunks.get() } {
            admit(&mut filter, start, segments * BLOCK);
        }
        for &(start, segments) in self.parked_chunks() {
            admit(&mut filter, start, segments * BLOCK);
        }
        self.held_filter.set(filter);
        if std::ptr::eq(CURRENT.with(Cell::get), self) {
            quick_of(self);
        }
    }

    /// Whether `ptr` is in a segment of the chain beyond the current one.
    #[inline(always)]
    fn chained(&self, ptr: *mut u8) -> bool {
        // SAFETY: as in `next`; only read.
        self.may_hold(ptr) && self.in_chain(ptr)
    }

    #[cold]
    #[inline(never)]
    fn in_chain(&self, ptr: *mut u8) -> bool {
        // SAFETY: as in `next`; only read.
        let chain = unsafe { &*self.chain.get() };
        chain.numbered.contains_key(&number(ptr))
            || chain
                .runs
                .iter()
                .any(|&(start, n)| ptr >= start && ptr.addr() < start.addr() + n * BLOCK)
    }

    /// Give back an allocation in a segment beyond the current one: a run
    /// goes back to the system, a parked segment emptied whole to the spares.
    /// Whether `ptr` was the chain's: one look-up both finds and frees, where
    /// [`Block::chained`] and then this would look twice.
    #[inline]
    fn give_if_chained(&self, ptr: *mut u8, size: usize) -> bool {
        // SAFETY: as in `next`; only read.
        self.may_hold(ptr) && self.give_chained(ptr, size)
    }

    /// [`Block::give_if_chained`] where the chain holds more than the current
    /// segment.
    #[cold]
    #[inline(never)]
    fn give_chained(&self, ptr: *mut u8, size: usize) -> bool {
        // SAFETY: as in `next`.
        let chain = unsafe { &mut *self.chain.get() };
        let at = match chain.parked.get(chain.hint) {
            // A parked segment's pointer is no run's start.
            Some(parked) if number(parked.start) == number(ptr) => chain.hint,
            _ => {
                if self.give_run(chain, ptr) {
                    // After the run is gone: `refilter` reads the chain, which
                    // `give_run`'s argument may not see borrowed meanwhile.
                    self.refilter();
                    return true;
                }
                let Some(&at) = chain.numbered.get(&number(ptr)) else {
                    return false;
                };
                chain.hint = at;
                at
            }
        };
        debug_assert!(chain.parked[at].ours(ptr));
        if chain.parked[at].give(ptr, size) {
            let emptied = chain.parked.swap_remove(at);
            chain.numbered.remove(&number(emptied.start));
            if let Some(moved) = chain.parked.get(at) {
                chain.numbered.insert(number(moved.start), at);
            }
            chain.extra -= 1;
            hand_back(emptied.start);
            self.refilter();
        }
        true
    }

    /// Give back the run that starts at `ptr`, where one does: whether it
    /// did. The caller refilters once `chain` is no longer borrowed.
    #[inline(always)]
    fn give_run(&self, chain: &mut Chain, ptr: *mut u8) -> bool {
        if let Some(at) = chain.runs.iter().position(|&(start, _)| start == ptr) {
            let (start, segments) = chain.runs.swap_remove(at);
            // SAFETY: the run was allocated with this layout.
            unsafe { System.dealloc(start, run_layout(segments)) };
            SEGMENTS.fetch_sub(segments, Ordering::Relaxed);
            chain.extra -= segments;
            return true;
        }
        false
    }

    /// Give back an allocation of `size` bytes at `ptr`, wherever in the
    /// chain it is.
    #[inline(always)]
    fn give_any(&self, ptr: *mut u8, size: usize) {
        if self.ours(ptr) {
            self.give(ptr, size);
        } else {
            self.give_chained(ptr, size);
        }
    }

    /// Give back an allocation of `size` bytes at `ptr`, in the current
    /// segment.
    #[inline(always)]
    fn give(&self, ptr: *mut u8, size: usize) {
        let at = ptr.addr() - self.start.get().addr();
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
            let want = run_bits(size.div_ceil(PAGE));
            self.free.set(self.free.get() | (want << page));
        } else if page == self.current.get() {
            self.offset.set(0);
            self.last.set(usize::MAX);
        } else {
            self.free.set(self.free.get() | (1 << page));
        }
    }

    /// [`Block::give`] where `ptr` is in the current segment, and whether it
    /// was: one subtraction both tests and finds the page (#4060).
    #[inline(always)]
    fn give_if_ours(&self, ptr: *mut u8, size: usize) -> bool {
        let start = self.start.get();
        let at = ptr.addr().wrapping_sub(start.addr());
        if start.is_null() || at >= BLOCK {
            return false;
        }
        let page = at / PAGE;
        let now = self.held[page].get() - 1;
        self.held[page].set(now);
        if now == 0 {
            self.emptied(page, size);
        }
        true
    }

    /// Whether `ptr` is in the current segment.
    #[inline(always)]
    fn ours(&self, ptr: *mut u8) -> bool {
        let start = self.start.get();
        !start.is_null() && ptr >= start && ptr.addr() < start.addr() + BLOCK
    }

    /// Grow the allocation at `ptr` from `old` to `new` bytes: in place where
    /// it is the last cut and its page has room, else moved, with one copy.
    #[inline]
    fn grow(&self, ptr: *mut u8, old: usize, new: usize, align: usize) -> Option<*mut u8> {
        let at = ptr.addr().wrapping_sub(self.start.get().addr());
        let page = self.current.get();
        if self.ours(ptr)
            && old <= PAGE
            && at == self.last.get()
            && at / PAGE == page
            && at + new <= (page + 1) * PAGE
        {
            self.offset.set(at + new - page * PAGE);
            return Some(ptr);
        }
        let moved = self.take(new, align)?;
        // SAFETY: both are live allocations of at least `old` bytes, and two
        // live allocations do not overlap.
        unsafe { std::ptr::copy_nonoverlapping(ptr, moved, old) };
        // The cut may have made another segment current.
        self.give_any(ptr, old);
        Some(moved)
    }
}

/// **Give a chunk of the turn region back** (ADR-327 D18): a segment to the
/// spares, a run of them to the system.
fn give_chunk(start: *mut u8, segments: usize) {
    if segments == 1 {
        hand_back(start);
    } else {
        // SAFETY: a chunk of more than a segment was allocated with this
        // layout, and is given back once: by the reset past it, or with the
        // block.
        unsafe { System.dealloc(start, run_layout(segments)) };
        SEGMENTS.fetch_sub(segments, Ordering::Relaxed);
    }
}

/// **Where the turn region stood when a turn began** (ADR-327 D18): the turn
/// goes back to it at its end, on every way out. Numbers only, so it may be
/// held across an `await`: the space bumped from is the newest of the
/// `chunks` the mark saw, else the region's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TurnMark {
    at: usize,
    end: usize,
    bytes: usize,
    chunks: usize,
}

impl Block {
    /// `size` bytes aligned to `align` from the turn region, the pages where
    /// no turn is open; `None` where the block has no room.
    #[inline(always)]
    fn bump(&self, size: usize, align: usize) -> Option<*mut u8> {
        if let Some(cut) = self.bump_quick(size, align) {
            return Some(cut);
        }
        self.bump_slow(size, align)
    }

    /// **The cut from the open turn's space, where it has room** (#3560): no
    /// call; `None` where no turn is open (its end is 0) or the space is too
    /// short. The space is aligned to a page at least (the region's own, a
    /// chunk of segments), so to every `align` a block takes: the cut is
    /// aligned by its offset alone. Every cut ends on a [`GRAIN`], so one
    /// aligned to a grain or less needs no rounding (#3859). The cut is
    /// counted in the block (`turn_cuts`, `turn_bytes`), which the thread's
    /// tally takes in later ([`Block::settle_tally`]).
    #[inline(always)]
    fn bump_quick(&self, size: usize, align: usize) -> Option<*mut u8> {
        debug_assert!(align <= PAGE);
        debug_assert!(self.turn_at.get().is_multiple_of(GRAIN));
        let at = if align <= GRAIN {
            self.turn_at.get()
        } else {
            self.turn_at.get().next_multiple_of(align)
        };
        let end = at + size.next_multiple_of(GRAIN);
        if end <= self.turn_end.get() {
            self.turn_at.set(end);
            self.turn_bytes
                .set(self.turn_bytes.get().wrapping_add(size));
            self.turn_cuts.set(self.turn_cuts.get().wrapping_add(1));
            // SAFETY: `at + size` is inside the region's space, which is
            // live while its turn is open.
            return Some(unsafe { self.turn_base.get().add(at) });
        }
        None
    }

    /// The region is full, or no turn is open.
    #[cold]
    #[inline(never)]
    fn bump_slow(&self, size: usize, align: usize) -> Option<*mut u8> {
        if self.turn_end.get() == 0 {
            let taken = self.take(size, align);
            if taken.is_some() {
                // A page's cut, which the turn counts do not hold.
                tally(true, size.cast_signed());
            }
            return taken;
        }
        let segments = (size + align).div_ceil(BLOCK);
        let chunk = self.chunk(segments)?;
        self.turn_base.set(chunk);
        self.turn_at.set(0);
        self.turn_end.set(segments * BLOCK);
        self.turn_floor.set(0);
        self.bump(size, align)
    }

    /// **A chunk of `segments` whole segments for the region** (ADR-327
    /// D18), within the budget as the chain's segments are (D15).
    #[cold]
    #[inline(never)]
    fn chunk(&self, segments: usize) -> Option<*mut u8> {
        self.settle();
        {
            // SAFETY: as in `next`; the borrow ends in this block.
            let chain = unsafe { &mut *self.chain.get() };
            let held = usize::from(!self.start.get().is_null()) + chain.extra;
            if (held + segments) * BLOCK + self.held_outside() > chain.budget * BLOCK {
                return None;
            }
        }
        let memory = if segments == 1 {
            segment()
        } else {
            // SAFETY: the layout has a size.
            let memory = unsafe { System.alloc(run_layout(segments)) };
            if !memory.is_null() {
                SEGMENTS.fetch_add(segments, Ordering::Relaxed);
            }
            memory
        };
        if memory.is_null() {
            return None;
        }
        // SAFETY: as in `next`; the chunks are reached only through their
        // block, by the thread that polls its task, one borrow at a time.
        unsafe {
            (*self.chain.get()).extra += segments;
            (*self.chunks.get()).push((memory, segments));
            if segments == 1 {
                (*self.turn_numbered.get()).insert(number(memory));
            } else {
                self.turn_runs.set(self.turn_runs.get() + 1);
            }
        }
        self.turn_chunks.set(self.turn_chunks.get() + 1);
        self.turn_held.set(self.turn_held.get() + 1);
        self.refilter();
        Some(memory)
    }

    /// **Whether `ptr` is a cut of a turn region**: the first one's own
    /// space or a chunk of an open turn, in whichever region (D21).
    #[inline(always)]
    fn in_turn(&self, ptr: *mut u8) -> bool {
        let space = self.turn_space.get();
        (!space.is_null() && ptr.addr().wrapping_sub(space.addr()) < TURN)
            || (self.turn_held.get() != 0 && self.in_chunk(ptr))
    }

    #[cold]
    #[inline(never)]
    fn in_chunk(&self, ptr: *mut u8) -> bool {
        // SAFETY: as in `chunk`; only read.
        if unsafe { (*self.turn_numbered.get()).contains(&number(ptr)) } {
            return true;
        }
        // SAFETY: as in `chunk`; only read.
        let chunks = unsafe { &*self.chunks.get() };
        self.turn_runs.get() != 0
            && chunks
                .iter()
                .chain(self.parked_chunks())
                .any(|&(start, n)| n > 1 && ptr >= start && ptr.addr() < start.addr() + n * BLOCK)
    }

    /// **The region's counts into the thread's tally** (ADR-testing-v1 D11, D12;
    /// #3859): the cuts and bytes counted in the block since it last
    /// settled, where there are any.
    #[inline]
    fn settle_tally(&self) {
        let cuts = self.turn_cuts.get().wrapping_sub(self.tallied_cuts.get());
        let bytes = self.turn_bytes.get().wrapping_sub(self.tallied_bytes.get());
        if cuts == 0 && bytes == 0 {
            return;
        }
        self.tallied_cuts.set(self.turn_cuts.get());
        self.tallied_bytes.set(self.turn_bytes.get());
        TALLY.with(|tally| {
            tally
                .allocations
                .set(tally.allocations.get().wrapping_add(cuts as i64));
            tally
                .usage
                .set(tally.usage.get().wrapping_add(bytes as i64));
        });
    }

    /// **What the task holds outside its block now** (D9, D10): `outside`,
    /// and where the block is in place, what [`Counting`] counted on this
    /// thread since the block last took its share ([`Tally::mark`]).
    #[inline]
    fn outside_now(&self) -> isize {
        let mut outside = self.outside.get();
        if std::ptr::eq(CURRENT.with(Cell::get), self) {
            TALLY.with(|tally| {
                let since = tally.counted.get().wrapping_sub(tally.mark.get());
                outside = outside.wrapping_add(since as isize);
            });
        }
        outside
    }

    /// **A turn begins** (ADR-327 D18): where the region stands now; the
    /// first turn of no open one starts the region over, taking its space
    /// first where the block has none yet.
    #[inline]
    fn turn_mark(&self) -> TurnMark {
        let mark = TurnMark {
            at: self.turn_at.get(),
            end: self.turn_end.get(),
            bytes: self.turn_bytes.get(),
            chunks: self.turn_chunks.get(),
        };
        if mark.end == 0 {
            self.open_region();
        }
        // A cut from before the mark never grows in place: the turn's reset
        // would take its growth back.
        self.turn_floor.set(self.turn_at.get());
        mark
    }

    /// The first turn of no open one: the region from its start. Where the
    /// block has no room for its space, the turn's cuts go to the pages.
    #[inline]
    fn open_region(&self) {
        if self.turn_space.get().is_null() {
            self.take_space();
        }
        let space = self.turn_space.get();
        if !space.is_null() {
            self.turn_base.set(space);
            self.turn_at.set(0);
            self.turn_end.set(TURN);
            self.turn_floor.set(0);
        }
    }

    /// The region's space, taken once and held with the block: from the
    /// system, so it holds no segment of the chain, and only where its bytes
    /// fit the budget.
    #[cold]
    #[inline(never)]
    fn take_space(&self) {
        // Under `cfg(kani)` no region space (ADR-proof-kani-v1 D4 amendment
        // 3): a turn's cuts are objects of their own, as every allocation.
        if cfg!(kani) {
            return;
        }
        self.settle();
        // SAFETY: as in `next`; only read.
        let chain = unsafe { &*self.chain.get() };
        let segments = if self.start.get().is_null() {
            0
        } else {
            1 + chain.extra
        };
        if segments * BLOCK + self.held_outside() + TURN > chain.budget * BLOCK {
            return;
        }
        // SAFETY: the layout has a size.
        let space = unsafe { System.alloc(TURN_LAYOUT) };
        if !space.is_null() {
            self.turn_space.set(space);
            self.refilter();
        }
    }

    /// **A turn ends** (ADR-327 D18): the region back where `mark` found it,
    /// the chunks taken since given back, and the bytes cut since taken off
    /// the thread's tally.
    #[inline]
    fn turn_reset(&self, mark: TurnMark) {
        if self.turn_chunks.get() > mark.chunks {
            self.give_chunks(mark.chunks);
        }
        // The turn's bytes are given back: what is in use is what the mark
        // found (#3859). Its cuts stay counted as requests in the block, and
        // both reach the thread's tally when it is read or the block leaves
        // its thread ([`Block::settle_tally`]), not at every turn (#4060).
        self.turn_bytes.set(mark.bytes);
        self.turn_end.set(mark.end);
        if mark.end == 0 {
            // No turn is open any more (#4060): an end of 0 is all a cut
            // (`bump_quick`) and a growth (`turn_grow`) read before the next
            // turn's `open_region` sets the region's other fields again.
            return;
        }
        let base = if mark.chunks == 0 {
            self.turn_space.get()
        } else {
            // SAFETY: as in `chunk`; only read.
            unsafe { (&*self.chunks.get())[mark.chunks - 1].0 }
        };
        self.turn_base.set(base);
        self.turn_at.set(mark.at);
        // The outer turn's cuts before the mark do not grow in place.
        self.turn_floor.set(mark.at);
    }

    /// Give back the chunks past the first `keep`.
    #[cold]
    #[inline(never)]
    fn give_chunks(&self, keep: usize) {
        // SAFETY: as in `chunk`; the borrows end in this function, and
        // `give_chunk` does not reach the block.
        let chunks = unsafe { &mut *self.chunks.get() };
        let chain = unsafe { &mut *self.chain.get() };
        // SAFETY: as above.
        let numbered = unsafe { &mut *self.turn_numbered.get() };
        for (start, segments) in chunks.drain(keep..) {
            chain.extra -= segments;
            if segments == 1 {
                numbered.remove(&number(start));
            } else {
                self.turn_runs.set(self.turn_runs.get() - 1);
            }
            give_chunk(start, segments);
        }
        self.turn_held
            .set(self.turn_held.get() - (self.turn_chunks.get() - keep));
        self.turn_chunks.set(keep);
        self.refilter();
    }

    /// The chunks of the regions cuts do not go to now (D21).
    fn parked_chunks(&self) -> impl Iterator<Item = &(*mut u8, usize)> {
        // SAFETY: null, or the block's own `Regions`, written once when it
        // was allocated; only read, and no `&mut` to it lives here.
        let regions = unsafe { self.regions.get().as_ref() };
        regions
            .into_iter()
            .flat_map(|regions| &regions.parked)
            .flat_map(|region| &region.chunks)
    }

    /// The block's [`Regions`], made at the first use; null where the system
    /// has no memory. From the system, as the chunks are, so what the
    /// program is told it holds does not count them.
    fn regions_made(&self) -> *mut Regions {
        if self.regions.get().is_null() {
            // SAFETY: the layout has a size.
            let memory = unsafe { System.alloc(REGIONS_LAYOUT) }.cast::<Regions>();
            if !memory.is_null() {
                // SAFETY: fresh memory of the layout, written before it is
                // read.
                unsafe { memory.write(Regions::default()) };
                self.regions.set(memory);
            }
        }
        self.regions.get()
    }

    /// **Cuts go to region `k` from here** (ADR-327 D21): the fields of the
    /// region they went to are parked, `k`'s put in the block. The cuts so
    /// far go to the thread's tally first, so `turn_bytes` is a region's own.
    fn region_to(&self, regions: *mut Regions, k: usize) {
        self.settle_tally();
        // SAFETY: the block's own, not null, reached only by the thread that
        // polls the task; the borrow ends in this function, which calls
        // nothing that reaches the block again.
        let regions = unsafe { &mut *regions };
        for at in [regions.now, k] {
            let parked = &mut regions.parked[at];
            self.turn_base.swap(&parked.base);
            self.turn_at.swap(&parked.at);
            self.turn_end.swap(&parked.end);
            self.turn_floor.swap(&parked.floor);
            self.turn_bytes.swap(&parked.bytes);
            self.turn_chunks.swap(&parked.count);
            // SAFETY: as in `chunk`; the borrow ends on this line.
            std::mem::swap(unsafe { &mut *self.chunks.get() }, &mut parked.chunks);
        }
        regions.now = k;
        self.tallied_bytes.set(self.turn_bytes.get());
    }

    /// **Cuts go to region `k`** (ADR-327 D21), and which they went to
    /// before; `None` where they stay: no turn is open, an outer [`Lives`]
    /// holds `k`, or `k` is empty and the budget has no room for its first
    /// chunk. The turn's end then gives them back, as it does without `k`.
    fn region(&self, k: usize) -> Option<usize> {
        if k == 0 || k >= REGIONS || self.turn_end.get() == 0 {
            return None;
        }
        let regions = self.regions_made();
        if regions.is_null() {
            return None;
        }
        // SAFETY: as in `region_to`; each borrow ends on its line.
        let (now, taken, outer) = unsafe { ((*regions).now, (*regions).taken, (*regions).outer) };
        let bit = 1 << k;
        if now == k || outer & bit != 0 {
            return None;
        }
        self.region_to(regions, k);
        if taken & bit == 0 {
            let Some(chunk) = self.chunk(1) else {
                self.region_to(regions, now);
                return None;
            };
            self.turn_base.set(chunk);
            self.turn_at.set(0);
            self.turn_end.set(BLOCK);
            self.turn_floor.set(0);
            // SAFETY: as above.
            unsafe { (*regions).taken |= bit };
        }
        Some(now)
    }

    /// **Empty the regions of `mask`** that are taken, by no outer
    /// [`Lives`], and that cuts do not go to: their chunks are given back
    /// and their bytes taken off the tally.
    fn regions_reset(&self, mask: u8) {
        let regions = self.regions.get();
        if regions.is_null() {
            return;
        }
        // SAFETY: as in `region`.
        let (now, taken, outer) = unsafe { ((*regions).now, (*regions).taken, (*regions).outer) };
        let empty = mask & taken & !outer & !(1 << now);
        if empty == 0 {
            return;
        }
        for k in 1..REGIONS {
            if empty & (1 << k) != 0 {
                self.region_to(regions, k);
                self.give_chunks(0);
                self.turn_bytes.set(0);
            }
        }
        // Settles the last one's bytes, as each switch did the one before.
        self.region_to(regions, now);
        // SAFETY: as in `region`.
        unsafe { (*regions).taken &= !empty };
    }

    /// Grow the region cut at `ptr` from `old` to `new` bytes: in place where
    /// it is the last cut and the space has room, else bumped anew, with one
    /// copy; the old cut goes with its turn.
    #[inline]
    fn turn_grow(&self, ptr: *mut u8, old: usize, new: usize) -> bool {
        let base = self.turn_base.get();
        let at = ptr.addr().wrapping_sub(base.addr());
        // The last cut is the one that ends where the next starts; `at`
        // below `turn_at` keeps a pointer of another space out.
        let last = at >= self.turn_floor.get()
            && at < self.turn_at.get()
            && at + old.next_multiple_of(GRAIN) == self.turn_at.get();
        let end = at.wrapping_add(new.next_multiple_of(GRAIN));
        if last && end <= self.turn_end.get() {
            self.turn_at.set(end);
            self.turn_bytes
                .set(self.turn_bytes.get().wrapping_add(new).wrapping_sub(old));
            if new > old {
                // A growth asks for memory (ADR-testing-v1 D11).
                self.turn_cuts.set(self.turn_cuts.get().wrapping_add(1));
            }
            return true;
        }
        false
    }
}

/// **A turn begins** (ADR-327 D18): the mark its end goes back to. Outside
/// every task a mark of nothing.
#[inline]
pub fn turn_mark() -> TurnMark {
    current().map_or(TurnMark::default(), Block::turn_mark)
}

/// **A turn ends** (ADR-327 D18), on every way out: the region back to
/// `mark`, everything cut from it since given back whole.
#[inline]
pub fn turn_reset(mark: TurnMark) {
    if let Some(block) = current() {
        block.turn_reset(mark);
    }
}

/// **A loop turn's region** (ADR-327 D18): a mark taken where the guard is
/// made, gone back to where it is dropped, so every way out of the turn
/// (`continue`, `break`, `return`, a throw, an unwind) resets it. Declared
/// first in the turn, it is dropped after every value the turn built.
pub struct Turn(TurnMark);

impl Turn {
    /// A turn begins.
    #[inline]
    #[must_use]
    pub fn start() -> Turn {
        Turn(turn_mark())
    }
}

impl Drop for Turn {
    #[inline]
    fn drop(&mut self) {
        turn_reset(self.0);
    }
}

/// **Cuts go to region `k` of the turn until the guard is dropped**
/// (ADR-327 D21), on every way out, an unwind too; then to the one they went
/// to before. Where `k` cannot be had they stay where they go
/// ([`Block::region`]).
#[inline]
#[must_use]
pub fn region(k: usize) -> InRegion {
    InRegion(current().and_then(|block| block.region(k)))
}

/// **Region `k` is emptied** (ADR-327 D21): the value cut into it is dead.
/// Nothing where [`region`] did not cut into it.
#[inline]
pub fn region_reset(k: usize) {
    if let Some(block) = current()
        && k < REGIONS
    {
        block.regions_reset(1 << k);
    }
}

/// What [`region`] goes back to when it is dropped. Only around a call that
/// does not wait: the block is the same at its drop.
pub struct InRegion(Option<usize>);

impl Drop for InRegion {
    #[inline]
    fn drop(&mut self) {
        if let Some(former) = self.0
            && let Some(block) = current()
        {
            block.region_to(block.regions.get(), former);
        }
    }
}

/// **A part of a turn that cuts into regions of its own** (ADR-327 D21):
/// where it ends, on every way out, the regions taken since it began are
/// emptied, and those taken before are out of its reach. Declared before
/// every value it cuts, as [`Turn`] is; a turn without one pays nothing. A
/// number only, so it may be held across an `await`.
pub struct Lives(u8);

impl Lives {
    /// The part begins.
    #[inline]
    #[must_use]
    pub fn start() -> Lives {
        // SAFETY: null, or the block's own; the borrow ends in this call.
        let regions = current().and_then(|block| unsafe { block.regions.get().as_mut() });
        Lives(regions.map_or(0, |regions| {
            std::mem::replace(&mut regions.outer, regions.taken)
        }))
    }
}

impl Drop for Lives {
    #[inline]
    fn drop(&mut self) {
        if let Some(block) = current() {
            block.regions_reset(u8::MAX);
            // SAFETY: as in `start`.
            if let Some(regions) = unsafe { block.regions.get().as_mut() } {
                regions.outer = self.0;
            }
        }
    }
}

/// **A task's block hands its memory back whole** when the task is over, to
/// the thread's spares or the system, every segment of the chain.
impl Drop for Block {
    fn drop(&mut self) {
        let space = self.turn_space.get();
        if !space.is_null() {
            // SAFETY: the space was allocated with this layout.
            unsafe { System.dealloc(space, TURN_LAYOUT) };
        }
        for (start, segments) in self.chunks.get_mut().drain(..) {
            give_chunk(start, segments);
        }
        let regions = self.regions.get();
        if !regions.is_null() {
            for &(start, segments) in self.parked_chunks() {
                give_chunk(start, segments);
            }
            // SAFETY: `regions_made` allocated it with this layout and wrote
            // it; it is dropped once, with the block, and nothing reads it
            // after.
            unsafe {
                regions.drop_in_place();
                System.dealloc(regions.cast(), REGIONS_LAYOUT);
            }
        }
        let memory = self.start.get();
        if memory.is_null() {
            return;
        }
        hand_back(memory);
        let chain = self.chain.get_mut();
        if chain.extra != 0 {
            chain.numbered.clear();
            for parked in chain.parked.drain(..) {
                hand_back(parked.start);
            }
            for (start, segments) in chain.runs.drain(..) {
                // SAFETY: the run was allocated with this layout.
                unsafe { System.dealloc(start, run_layout(segments)) };
                SEGMENTS.fetch_sub(segments, Ordering::Relaxed);
            }
        }
    }
}

/// **A task's block in place** while the task is polled, or its body
/// dropped: what was in place before comes back when this is dropped, so a
/// task polled inside another's poll leaves the other's block as it was.
pub struct Entered {
    previous: *const Block,
}

/// Put `block` in place for this thread until the guard is dropped.
#[inline]
pub fn enter(block: &Block) -> Entered {
    let previous = swap_current(block);
    quick_of(block);
    Entered { previous }
}

/// **Put `block` in place and hand back what was** (D9, #2379): the block
/// leaving takes what [`Counting`] counted while it was in place into its
/// `outside`, and its region's counts into the thread's tally (#3859); the
/// one coming starts counting from here.
#[inline]
fn swap_current(block: *const Block) -> *const Block {
    let previous = CURRENT.with(|current| current.replace(block));
    TALLY.with(|tally| {
        // SAFETY: a block in place lives while its `Entered` does, and it
        // just left its place.
        if let Some(previous) = unsafe { previous.as_ref() } {
            let since = tally.counted.get().wrapping_sub(tally.mark.get());
            previous
                .outside
                .set(previous.outside.get().wrapping_add(since as isize));
        }
    });
    settle_tally_of(previous);
    TALLY.with(|tally| tally.mark.set(tally.counted.get()));
    previous
}

/// **No block in place until the guard is dropped** (D9): what the runtime
/// builds and frees for its own bookkeeping - a task's slot, its body's box,
/// its place in a queue - counts against no task.
#[inline]
pub fn outside() -> Entered {
    let previous = swap_current(std::ptr::null());
    quick_of(std::ptr::null());
    Entered { previous }
}

impl Drop for Entered {
    #[inline]
    fn drop(&mut self) {
        // The block leaving its thread takes its counts to the thread's
        // tally first (#3859): it may next run on another.
        quick_of(self.previous);
        swap_current(self.previous);
    }
}

/// **The running task's block takes a budget of `bytes`** (D15), before its
/// body runs: a detached task's strategy decides once its task is in place.
pub fn budget_running(bytes: usize) {
    if let Some(block) = current() {
        // SAFETY: the chain is reached only through its block, by the thread
        // that polls the task, and no other borrow of it lives here.
        unsafe {
            let chain = &mut *block.chain.get();
            chain.undecided = None;
            chain.budget = (bytes / BLOCK).max(1);
        }
    }
}

/// **The running task's budget in bytes** (D15), where a block is in place:
/// what a part of the task run on another thread is given there, in a block
/// of its own (ADR-async-v7 D20).
pub fn budget_of_running() -> Option<usize> {
    current().map(|block| {
        block.settle();
        // SAFETY: as in `budget_running`; only read.
        unsafe { (*block.chain.get()).budget * BLOCK }
    })
}

/// **Count `bytes` held outside against the running block** (D9, D10),
/// beside what [`Counting`] counts; nothing where no block is in place.
#[inline(always)]
pub fn count(bytes: isize) {
    if let Some(block) = current() {
        block.outside.set(block.outside.get().wrapping_add(bytes));
    }
}

/// **Whether what a task holds outside its block is counted** (ADR-327 D9
/// as amended, #4244, #4245): on until the program's entry says its
/// allocator counts nothing ([`count_nothing_outside`]), which a program
/// that can start no child task and reads no count does. Off, the hand-over,
/// take-over and leftover below change nothing, so `outside` stays 0: with
/// frees no longer counted, a take-over would only ever add.
static OUTSIDE_COUNTED: AtomicBool = AtomicBool::new(true);

/// **The program's allocator counts nothing** (ADR-327 D9 as amended,
/// #4245): called once by the entry of a program built with plain
/// [`Classes`], before `main`'s block is in place.
pub fn count_nothing_outside() {
    OUTSIDE_COUNTED.store(false, Ordering::Relaxed);
}

/// Whether [`count_nothing_outside`] has not been called.
#[inline(always)]
fn outside_counted() -> bool {
    OUTSIDE_COUNTED.load(Ordering::Relaxed)
}

/// **A value of `size` bytes leaves the running task** (D9): sent, set
/// into a shared value, or handed to a Rust owner.
#[inline]
pub fn hand_over(size: usize) {
    // A value of no size changes no count, and needs no block looked up.
    if size != 0 && outside_counted() {
        count(-isize::try_from(size).unwrap_or(isize::MAX));
    }
}

/// **A value of `size` bytes reaches the running task or shared value**
/// (D9): counted, and whether its block still holds what it holds within its
/// budget. Where it does not, the caller panics (D6): the value is the
/// receiver's now, and its free counts there. The block is looked up once,
/// and a value of no size changes no count.
#[inline]
pub fn take_over(size: usize) -> bool {
    if !outside_counted() {
        return true;
    }
    let Some(block) = current() else {
        return true;
    };
    if size != 0 {
        let size = isize::try_from(size).unwrap_or(isize::MAX);
        block.outside.set(block.outside.get().wrapping_add(size));
    }
    block.within()
}

/// **What the running task still holds outside** (D9) as it ends, taken
/// off its block: its value's deep size, for whoever joins it.
pub fn leftover() -> usize {
    if !outside_counted() {
        return 0;
    }
    match current() {
        Some(block) => {
            let held = block.outside_now();
            block.outside.set(0);
            TALLY.with(|tally| tally.mark.set(tally.counted.get()));
            usize::try_from(held).unwrap_or(0)
        }
        None => 0,
    }
}

/// **The counting allocator** (ADR-327 D9, D10): [`Classes`] (#3298), and
/// every allocation and free counted in the thread's tally (ADR-testing-v1), which
/// the block in place takes its share of ([`Tally::mark`]), so a budget
/// counts what a task holds outside its block too. A free counts against
/// whoever runs (D9: frees go to the running account). One thread-local
/// per call, and a free counted before it, so it ends in `Classes`' own
/// (#2379). A program that can start no child task and reads no count
/// declares plain `Classes` instead (D9 as amended).
pub struct Counting;

// SAFETY: every call is `Classes`' with the caller's arguments;
// the counts touch only the thread's tally, never memory.
unsafe impl GlobalAlloc for Counting {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller keeps `alloc`'s contract.
        let ptr = unsafe { Classes.alloc(layout) };
        if !ptr.is_null() {
            tally_counted(true, layout.size().cast_signed());
        }
        ptr
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as in `alloc`.
        let ptr = unsafe { Classes.alloc_zeroed(layout) };
        if !ptr.is_null() {
            tally_counted(true, layout.size().cast_signed());
        }
        ptr
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // Counted first, so the free is the call's last step: a free
        // cannot fail.
        tally_counted(false, -layout.size().cast_signed());
        // SAFETY: the caller keeps `dealloc`'s contract.
        unsafe { Classes.dealloc(ptr, layout) }
    }

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: the caller keeps `realloc`'s contract.
        let moved = unsafe { Classes.realloc(ptr, layout, size) };
        if !moved.is_null() {
            let change = size.cast_signed().wrapping_sub(layout.size().cast_signed());
            // A request for memory (ADR-testing-v1 D11) where it asked for more, or
            // where the system handed back another place: either way memory
            // was requested. Only a shrink kept in place is none. Comparing
            // the two addresses reads neither.
            tally_counted(size > layout.size() || !std::ptr::eq(moved, ptr), change);
        }
        moved
    }
}

/// The running task's block, if a task is polled on this thread.
#[inline(always)]
fn current<'a>() -> Option<&'a Block> {
    // SAFETY: a block is in place only while its `Entered` lives, which the
    // task that owns the block holds.
    CURRENT.with(|current| unsafe { current.get().as_ref() })
}

/// **The running task's block, read once and handed on** (ADR-327 D9,
/// #3865): `f` is given the block in place, so code that cuts many boxes
/// reads [`CURRENT`] once and tests it once, not per cut. Where no task
/// runs, `f` is given an idle block, never entered, with no memory and no
/// turn open: a cut in it misses both quick paths and takes the slow one,
/// which asks [`CURRENT`] and builds outside, as a cut with no block at
/// hand does. The block stays in place while `f` runs: whatever puts
/// another in place (a task polled inside, [`outside`]) puts this one back
/// before it returns. So `f` hands it only to code that runs before it
/// returns, never to code kept for later (a closure, a task).
#[inline(always)]
pub fn here<R>(f: impl FnOnce(&Block) -> R) -> R {
    match current() {
        Some(block) => f(block),
        None => idle(f),
    }
}

/// [`here`] where no task runs, out of line.
#[cold]
#[inline(never)]
fn idle<R>(f: impl FnOnce(&Block) -> R) -> R {
    f(&Block::with_budget(BLOCK))
}

/// **Where a value lives, known while building** (D8, D9, D19): a type of
/// no size per place, handed to the operations that allocate, never kept
/// beside a collection. Each implements [`Allocator`] without a branch on
/// the place, so an operation is one copy per place.
pub mod place {
    /// Outside every block, with `std`'s global allocator: what can outlive
    /// the task, and whatever the compiler cannot place (D9).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Outside;

    /// The running task's block; outside where no task runs.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Block;

    /// **The open loop turn's region of the running task's block** (ADR-327
    /// D18): bumped, and given back whole when the turn ends, never one by
    /// one; the block's pages where no turn is open, outside where no task
    /// runs.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Turn;
}

/// **A place handed to an operation that allocates** (D19): one of
/// [`place`]'s types, known while building, or [`Where`], the address's
/// answer where the build cannot tell.
pub trait Place: Allocator + Copy {
    /// Its name at run time.
    fn at(self) -> Where;
}

impl Place for place::Outside {
    #[inline(always)]
    fn at(self) -> Where {
        Where::Outside
    }
}

impl Place for place::Block {
    #[inline(always)]
    fn at(self) -> Where {
        Where::Block
    }
}

impl Place for place::Turn {
    #[inline(always)]
    fn at(self) -> Where {
        Where::Turn
    }
}

impl Place for Where {
    #[inline(always)]
    fn at(self) -> Where {
        self
    }
}

/// **Where a value is, as its address answers** (D19): the fallback for an
/// operation the build cannot tell the place of, never kept in a value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Where {
    /// Outside every block.
    #[default]
    Outside,
    /// The running task's block; outside where no task runs.
    Block,
    /// The open loop turn's region (D18).
    Turn,
}

/// **The address an empty collection of a place points at** (D19): an
/// empty collection has no memory whose address could answer, so one
/// placed in the block or the turn points, with no room, at its place's
/// mark. Nothing is allocated there and nothing is freed; its first growth
/// reads the mark. Aligned to a page, so it serves every element type a
/// block takes.
#[repr(C, align(4096))]
struct Mark(u8);

const _: () = assert!(align_of::<Mark>() == PAGE);

static BLOCK_MARK: Mark = Mark(0);
static TURN_MARK: Mark = Mark(0);

/// **A free the filter could not decide** (#4060), out of line so the
/// decided ones keep no frame: a chunk of the turn region goes with its
/// turn, the block's own and its chain's memory back to it, the rest (a
/// pointer the filter let through) to the global allocator.
///
/// # Safety
///
/// As `Allocator::deallocate`.
/// The block's current segment, the most freed of these, is given back
/// here with no call; the rest goes on to [`give_back_elsewhere`]. The turn's
/// own space the caller ruled out already.
#[inline(never)]
unsafe fn give_back(ptr: NonNull<u8>, layout: Layout) {
    if let Some(block) = current()
        && block.give_if_ours(ptr.as_ptr(), layout.size())
    {
        tally(false, -layout.size().cast_signed());
        return;
    }
    // SAFETY: the caller's.
    unsafe { give_back_elsewhere(ptr, layout) }
}

/// [`give_back`] of what is not the current segment's: a chunk of the turn
/// region, the chain's memory, or the global allocator's.
///
/// # Safety
///
/// As `Allocator::deallocate`.
#[inline(never)]
unsafe fn give_back_elsewhere(ptr: NonNull<u8>, layout: Layout) {
    let at = ptr.as_ptr();
    match current() {
        Some(block) if block.in_turn(at) => {}
        Some(block) if block.give_if_chained(at, layout.size()) => {
            tally(false, -layout.size().cast_signed());
        }
        // SAFETY: not a block's, so the global allocator's.
        _ => unsafe { Global.deallocate(ptr, layout) },
    }
}

/// A block's answer as an allocator's.
#[inline(always)]
fn answered(ptr: Option<*mut u8>, size: usize) -> Result<NonNull<[u8]>, AllocError> {
    match ptr {
        Some(ptr) => Ok(NonNull::slice_from_raw_parts(
            // SAFETY: a block's cut is never null.
            unsafe { NonNull::new_unchecked(ptr) },
            size,
        )),
        None => Err(AllocError),
    }
}

impl Where {
    /// The running task's block where this place is there and one runs.
    #[inline(always)]
    fn block<'a>(self) -> Option<&'a Block> {
        match self {
            Where::Block | Where::Turn => current(),
            Where::Outside => None,
        }
    }

    /// **A cut of `layout` without a call** (#3560): the running block's
    /// current page, or the open turn's space, where it has room; `None`
    /// outside, where no task runs, or where only a slow path serves, which
    /// the caller then takes through [`Allocator::allocate`]. A caller whose
    /// fast path makes no call keeps no frame: a box built in a turn is a
    /// bump and a store, as an arena's.
    #[inline(always)]
    pub fn quick(self, layout: Layout) -> Option<NonNull<u8>> {
        if layout.size() == 0 || layout.align() > PAGE {
            return None;
        }
        let block = self.block()?;
        self.quick_in(block, layout)
    }

    /// **[`Where::quick`] in a block already at hand** (#3865): `block` is
    /// the running task's, as [`here`] hands it, or its idle stand-in,
    /// which has no room; `None` outside, as there.
    #[inline(always)]
    pub fn quick_in(self, block: &Block, layout: Layout) -> Option<NonNull<u8>> {
        if self == Where::Outside || layout.size() == 0 || layout.align() > PAGE {
            return None;
        }
        let (size, align) = (layout.size(), layout.align());
        if self == Where::Turn {
            // The region's cut is counted in the block (#3859).
            if let Some(taken) = block.bump_quick(size, align) {
                // SAFETY: a block's cut is never null.
                return Some(unsafe { NonNull::new_unchecked(taken) });
            }
            // Where no turn is open, a turn cut is the pages' (`bump_slow`).
            if block.turn_end.get() != 0 {
                return None;
            }
        }
        let taken = block.take_quick(size, align)?;
        // A request for memory, met by the block (ADR-testing-v1 D11).
        tally(true, size.cast_signed());
        // SAFETY: a block's cut is never null.
        Some(unsafe { NonNull::new_unchecked(taken) })
    }

    /// Whether `ptr` is in the running task's block, where this place is.
    #[inline(always)]
    pub fn holds(self, ptr: *mut u8) -> bool {
        self.block().is_some_and(|block| {
            block.may_hold(ptr)
                && ((self == Where::Turn && block.in_turn(ptr))
                    || block.ours(ptr)
                    || block.chained(ptr))
        })
    }

    /// **Where `ptr` is**: the open turn's region, the running task's block,
    /// or outside.
    #[inline]
    pub fn of_address(ptr: *const u8) -> Where {
        let at = ptr.cast_mut();
        match current() {
            Some(block) if !block.may_hold(at) => Where::Outside,
            Some(block) if block.in_turn(at) => Where::Turn,
            Some(block) if block.ours(at) || block.chained(at) => Where::Block,
            _ => Where::Outside,
        }
    }

    /// **The place an empty collection's pointer marks**, if it is a mark.
    #[inline(always)]
    pub fn marked<T>(ptr: *const T) -> Option<Where> {
        if std::ptr::addr_eq(ptr, &raw const BLOCK_MARK) {
            Some(Where::Block)
        } else if std::ptr::addr_eq(ptr, &raw const TURN_MARK) {
            Some(Where::Turn)
        } else {
            None
        }
    }

    /// **Where a collection's memory is** (D19): its mark where it has no
    /// room, else its address.
    #[inline]
    pub fn of<T>(ptr: *const T, capacity: usize) -> Where {
        if capacity == 0 || size_of::<T>() == 0 {
            Where::marked(ptr).unwrap_or(Where::Outside)
        } else {
            Where::of_address(ptr.cast())
        }
    }

    /// **The pointer of an empty collection of `T` placed here**: the
    /// place's mark, or a dangling one outside (and for an element of no
    /// size, or aligned past a page, which a block does not take).
    #[inline(always)]
    pub fn mark<T>(self) -> NonNull<T> {
        let mark = match self {
            _ if size_of::<T>() == 0 || align_of::<T>() > PAGE => None,
            Where::Outside => None,
            Where::Block => Some(&raw const BLOCK_MARK),
            Where::Turn => Some(&raw const TURN_MARK),
        };
        match mark {
            // SAFETY: a static's address is never null.
            Some(mark) => unsafe { NonNull::new_unchecked(mark.cast_mut().cast::<T>()) },
            None => NonNull::dangling(),
        }
    }
}

/// **Where a value is in the operations the build does not tell** (D19):
/// what a collection holds instead of a place, and of no size. A free and a
/// growth ask the address, as [`Where::Turn`]'s do, which serve every place;
/// a new allocation, from a collection with no memory whose mark it cannot
/// see, is outside (D9). A collection's own growth reads its mark first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Address;

// SAFETY: a block allocation stays valid until it is given back or its task
// ends, and no block allocation outlives its task (D9, the module's
// invariant); everything else is the global allocator's.
unsafe impl Allocator for Where {
    #[inline]
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        // **Under `cfg(kani)`, one object per allocation** (ADR-proof-kani-v1
        // D4 amendment 3, ADR-platform-layer-v1): the platform allocator's,
        // with the exact layout, which Kani models as an object of its own,
        // so CBMC tracks its bytes and sees an access past its end. The
        // block takes no segment, so its filter stays empty and every free
        // and growth goes to the platform allocator on the path it has.
        #[cfg(kani)]
        return Global.allocate(layout);
        #[cfg(not(kani))]
        match self.block() {
            Some(block) if layout.size() != 0 && layout.align() <= PAGE => {
                let taken = if *self == Where::Turn {
                    // Counted by the bump: in the block where it is the
                    // region's (#3859), in the tally where a page's.
                    block.bump(layout.size(), layout.align())
                } else {
                    let taken = block.take(layout.size(), layout.align());
                    if taken.is_some() {
                        // A request for memory, met by the block (ADR-testing-v1
                        // D11); the global allocator's are counted by
                        // `Counting`.
                        tally(true, layout.size().cast_signed());
                    }
                    taken
                };
                answered(taken, layout.size())
            }
            _ => Global.allocate(layout),
        }
    }

    /// **Outside, the global allocator's zeroed path** (#3317): `Counting`'s
    /// `alloc_zeroed`, where a large block comes from the system already
    /// zero and nothing is written. A block cut may be reused memory, so it
    /// is zeroed here.
    #[inline]
    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        match self.block() {
            Some(_) if layout.size() != 0 && layout.align() <= PAGE => {
                let taken = self.allocate(layout)?;
                // SAFETY: a live cut of `layout.size()` bytes, just taken.
                unsafe { taken.cast::<u8>().as_ptr().write_bytes(0, layout.size()) };
                Ok(taken)
            }
            _ => Global.allocate_zeroed(layout),
        }
    }

    /// **Decided early** (#4060): from [`QUICK`], without the block, a cut
    /// of the turn's space returns at once and a pointer the filter rules out
    /// goes straight to the global allocator; only the rest asks the block,
    /// out of line ([`give_back`]).
    #[inline]
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        if *self == Where::Outside {
            // SAFETY: nothing outside is a block's (D9).
            return unsafe { Global.deallocate(ptr, layout) };
        }
        let at = ptr.as_ptr();
        let (from, filter) = quick();
        // A cut of the turn region goes with its turn (D18), whichever
        // place frees it: never the global allocator's (#3859).
        if at.addr().wrapping_sub(from) < TURN {
            return;
        }
        if filter & filter_bit(number(at)) == 0 {
            // Not the block's: the global allocator's (#3596).
            // SAFETY: not a block's, so the global allocator's.
            return unsafe { Global.deallocate(ptr, layout) };
        }
        // SAFETY: the caller's.
        unsafe { give_back(ptr, layout) }
    }

    #[inline]
    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        let at = ptr.as_ptr();
        // Not the block's: the global allocator's (#3596), before any of the
        // block's own checks.
        if *self == Where::Outside || quick().1 & filter_bit(number(at)) == 0 {
            // SAFETY: the caller keeps `grow`'s contract, and the memory is
            // not a block's.
            return unsafe { Global.grow(ptr, old, new) };
        }
        if let Some(block) = self.block().filter(|block| block.in_turn(at)) {
            // What the region holds more is counted in the block, which
            // its reset takes off the tally again.
            if *self == Where::Turn
                && new.align() <= PAGE
                && block.turn_grow(at, old.size(), new.size())
            {
                return answered(Some(at), new.size());
            }
            // Not the last cut of the open turn, or a growth the build put
            // in the block (#3859: a list of an outer turn first grown in
            // an inner loop): it may be a cut of an outer turn, which an
            // inner turn's reset must not take back, so the grown value
            // moves to the pages and is freed there; the region is never the
            // global allocator's. The old cut goes with its turn.
            let moved = Where::Block.allocate(new)?;
            // SAFETY: two live allocations of at least `old` bytes.
            unsafe { std::ptr::copy_nonoverlapping(at, moved.as_ptr().cast::<u8>(), old.size()) };
            return Ok(moved);
        }
        let Some(block) = self
            .block()
            .filter(|block| block.ours(at) || block.chained(at))
        else {
            // SAFETY: not a block's, so the global allocator's, and the
            // caller keeps `grow`'s contract.
            return unsafe { Global.grow(ptr, old, new) };
        };
        if new.align() <= PAGE {
            let grown = block.grow(ptr.as_ptr(), old.size(), new.size(), new.align());
            if grown.is_some() {
                // A growth asks for memory (ADR-testing-v1 D11), as `Counting`'s
                // `realloc` counts it.
                tally(
                    new.size() > old.size(),
                    new.size()
                        .cast_signed()
                        .wrapping_sub(old.size().cast_signed()),
                );
            }
            return answered(grown, new.size());
        }
        // An alignment past a page lives outside, as it does when allocated.
        let moved = Global.allocate(new)?;
        // SAFETY: two live allocations of at least `old` bytes.
        unsafe {
            std::ptr::copy_nonoverlapping(ptr.as_ptr(), moved.as_ptr().cast::<u8>(), old.size())
        };
        block.give_any(ptr.as_ptr(), old.size());
        tally(false, -old.size().cast_signed());
        Ok(moved)
    }
}

/// One place's allocator, delegating to [`Where`]'s with the place a
/// constant, so the branches on it fold away.
macro_rules! placed_allocator {
    ($ty:ty, $at:expr) => {
        // SAFETY: as `Where`'s.
        unsafe impl Allocator for $ty {
            #[inline(always)]
            fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                $at.allocate(layout)
            }

            #[inline(always)]
            fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                $at.allocate_zeroed(layout)
            }

            #[inline(always)]
            unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
                // SAFETY: the caller's.
                unsafe { Address.deallocate(ptr, layout) }
            }

            #[inline(always)]
            unsafe fn grow(
                &self,
                ptr: NonNull<u8>,
                old: Layout,
                new: Layout,
            ) -> Result<NonNull<[u8]>, AllocError> {
                // SAFETY: the caller's.
                unsafe { $at.grow(ptr, old, new) }
            }
        }
    };
}

placed_allocator!(place::Block, Where::Block);
placed_allocator!(place::Turn, Where::Turn);

// SAFETY: the global allocator's: nothing outside is a block's (D9).
unsafe impl Allocator for place::Outside {
    #[inline(always)]
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Global.allocate(layout)
    }

    #[inline(always)]
    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Global.allocate_zeroed(layout)
    }

    #[inline(always)]
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // SAFETY: the caller's.
        unsafe { Global.deallocate(ptr, layout) }
    }

    #[inline(always)]
    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: the caller's.
        unsafe { Global.grow(ptr, old, new) }
    }
}

// SAFETY: as `Where`'s; a free and a growth by the address, a new
// allocation outside (D9).
unsafe impl Allocator for Address {
    #[inline(always)]
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Global.allocate(layout)
    }

    #[inline(always)]
    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Global.allocate_zeroed(layout)
    }

    /// **By the address** (D16, D19): [`Where::Turn`]'s free asks the turn's
    /// region, the block and its chain, and else the global allocator.
    #[inline]
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // SAFETY: the caller's.
        unsafe { Where::Turn.deallocate(ptr, layout) }
    }

    /// **By the address** (D19): [`Where::Turn`]'s growth grows a cut of
    /// the turn's region there, one of the block in the block, and any other
    /// with the global allocator.
    #[inline]
    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: the caller's.
        unsafe { Where::Turn.grow(ptr, old, new) }
    }

    /// **By the address**: smaller where it is, a cut of a block in the
    /// block, as a growth moves it.
    #[inline]
    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        match Where::of_address(ptr.as_ptr()) {
            // SAFETY: not a block's, so the global allocator's.
            Where::Outside => unsafe { Global.shrink(ptr, old, new) },
            at => {
                let moved = at.allocate(new)?;
                // SAFETY: two live allocations of at least `new` bytes.
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        ptr.as_ptr(),
                        moved.as_ptr().cast::<u8>(),
                        new.size(),
                    );
                    self.deallocate(ptr, old);
                }
                Ok(moved)
            }
        }
    }
}

/// **Raw memory in a place** (ADR-pointers-v1 D18): `layout` from `place`'s
/// allocator, null where the global allocator has none. A block that
/// refuses ends the task with [`OverBudget`] in [`full`], as every growth in
/// it does (D6, ADR-327 D13); outside, or where no task runs, a block place
/// is the global allocator's.
#[inline(always)]
pub fn raw_alloc<P: Place>(place: P, layout: Layout) -> *mut u8 {
    match place.allocate(layout) {
        Ok(taken) => taken.cast::<u8>().as_ptr(),
        Err(_) if place.at() != Where::Outside && current().is_some() => full(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// **Raw memory given back by its address** (ADR-pointers-v1 D18): the open
/// turn's region keeps it until the turn ends, the block and its chain take
/// it back, and anything else is the global allocator's, as [`Address`]
/// frees.
///
/// # Safety
///
/// `ptr` and `layout` are what [`raw_alloc`] handed out and was asked for,
/// not given back before.
#[inline]
pub unsafe fn raw_free(ptr: *mut u8, layout: Layout) {
    // SAFETY: the caller's; `raw_alloc` never hands out null.
    unsafe { Address.deallocate(NonNull::new_unchecked(ptr), layout) }
}

/// **A value with a block of its own** (D5, D6; #1536): what a shared value
/// is below its lock. What is placed in the block while the value is
/// [`inside`](Housed::inside) - a door, its construction, its rebuild - is
/// the value's, not the task's that opened the door, and the value is
/// dropped with its block in place, so what it still holds there goes back
/// to the block before the block goes.
///
/// **A value that leaves the door is not in the block** (D9, supervisor
/// 2026-11-10 on #1536): `Clone` builds outside, and the compiler places in
/// the block only what the door keeps to itself, so nothing the door hands
/// out points into a block that is not in place where it is freed.
pub struct Housed<T> {
    /// The value; dropped by hand, inside its block.
    value: std::mem::ManuallyDrop<T>,
    /// Its block, taken when something is first placed in it.
    block: Block,
}

impl<T> Housed<T> {
    /// A value built already, outside the block.
    pub fn new(value: T) -> Housed<T> {
        Housed {
            value: std::mem::ManuallyDrop::new(value),
            block: Block::default(),
        }
    }

    /// **A value built already, outside, whose weight moves in with it** (D9,
    /// #1751): its `size` bytes on the heap leave the running task and count
    /// against the value's block from its creation, as a `set` moves them, so
    /// what the value frees inside its block was counted there. The block holds
    /// the value's segments and the one a shared value always had, so a value
    /// bigger than a segment fits, and a `set` that fitted a one-segment block
    /// still fits beside it.
    pub fn moved_in(value: T, size: usize) -> Housed<T> {
        let segments = size.div_ceil(BLOCK).saturating_add(1);
        let housed = Housed {
            value: std::mem::ManuallyDrop::new(value),
            block: Block::with_budget(segments.saturating_mul(BLOCK)),
        };
        hand_over(size);
        {
            let _in = enter(&housed.block);
            count(isize::try_from(size).unwrap_or(isize::MAX));
        }
        housed
    }

    /// A value built inside its own block (D5: the construction is the
    /// value's).
    #[track_caller]
    pub fn built(build: impl FnOnce() -> T) -> Housed<T> {
        let block = Block::default();
        let value = {
            let _in = enter(&block);
            build()
        };
        Housed {
            value: std::mem::ManuallyDrop::new(value),
            block,
        }
    }

    /// **The value with its block in place**, for a door: what `f` places
    /// in the block is the value's, and a full block ends `f` in [`full`],
    /// which its lock reads as a poison (D6).
    #[inline]
    #[track_caller]
    pub fn inside<R>(&mut self, f: impl FnOnce(&mut T) -> R) -> R {
        let _in = enter(&self.block);
        f(&mut self.value)
    }

    /// The value, read without its block in place: for a door that only
    /// reads and builds nothing.
    #[inline]
    pub fn get(&self) -> &T {
        &self.value
    }

    /// The value, without its block in place, for a door that leaves it
    /// whole or puts back a copy (`access`, `get`, `update` of a value that
    /// copies): what it builds leaves the door, so it is the task's that
    /// opened it and counts there (D9, #1554).
    #[inline]
    pub fn get_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

impl<T> Drop for Housed<T> {
    fn drop(&mut self) {
        let _in = enter(&self.block);
        // SAFETY: the value is dropped once, here, and never read again: the
        // `Housed` is being dropped.
        unsafe { std::mem::ManuallyDrop::drop(&mut self.value) };
    }
}

impl<T: Default> Default for Housed<T> {
    fn default() -> Housed<T> {
        Housed::new(T::default())
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for Housed<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.value.fmt(f)
    }
}

mod boxed;
mod classes;
mod list;
pub mod placed;
pub mod text;

/// **What a place of C's memory implements** (ADR-c-boundary-v2 D16, D18):
/// the emitter writes one per `extern` declaration whose `Vec[T]` result says
/// `released by`.
pub use allocator_api2::alloc::{AllocError, Allocator};
pub use boxed::{Boxed, Constants};
pub use classes::Classes;
pub use list::{List, Zeroed, zeroed_field};
pub use text::Text;

/// A new, empty list placed at `place`.
#[inline]
pub fn list<T, P: Place>(place: P) -> List<T> {
    List::new_in(place)
}

/// Room for `more` elements, or the task ends (D6).
#[inline]
#[track_caller]
pub fn reserve<T>(list: &mut List<T>, more: usize) {
    list.reserve(more);
}

/// Push `item`, ending the task where the block refuses (D6).
#[inline]
#[track_caller]
pub fn push<T>(list: &mut List<T>, item: T) {
    list.push(item);
}

/// **Append a run of elements with one copy** ([`List::extend_copied`]).
#[inline]
#[track_caller]
pub fn extend<T: Copy>(list: &mut List<T>, run: &[T]) {
    list.extend_copied(run);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    /// Whether `ptr` is in the block in place.
    fn in_block<T>(ptr: *const T) -> bool {
        current().is_some_and(|block| block.ours(ptr.cast_mut().cast()))
    }

    #[test]
    fn without_a_task_a_block_list_lives_outside() {
        let mut xs: List<i64> = list(place::Block);
        for i in 0..100 {
            push(&mut xs, i);
        }
        assert_eq!(xs.iter().sum::<i64>(), 4950);
    }

    #[test]
    fn a_task_allocates_in_its_block_and_outside_where_told() {
        let block = Block::default();
        let _in = enter(&block);
        let mut inside: List<u64> = list(place::Block);
        let mut outside: List<u64> = list(place::Outside);
        push(&mut inside, 1);
        push(&mut outside, 2);
        assert!(in_block(inside.as_ptr()));
        assert!(!in_block(outside.as_ptr()));
    }

    #[test]
    fn memory_freed_is_allocated_again() {
        // D10: a megabyte, a kilobyte at a time, under a 64 KiB block.
        let block = Block::default();
        let _in = enter(&block);
        let mut kept: List<List<u8>> = list(place::Block);
        for turn in 0..1000_usize {
            let mut chunk: List<u8> = list(place::Block);
            extend(&mut chunk, &[turn as u8; 1024]);
            assert!(in_block(chunk.as_ptr()));
            if turn % 100 == 0 {
                push(&mut kept, chunk);
            }
        }
        assert_eq!(kept.len(), 10);
        assert!(kept.iter().all(|chunk| chunk.len() == 1024));
    }

    #[test]
    fn a_run_of_pages_is_free_again_when_given_back() {
        let block = Block::default();
        let _in = enter(&block);
        for _ in 0..50 {
            let mut big: List<u8> = list(place::Block);
            reserve(&mut big, 20 * 1024);
            let mut other: List<u8> = list(place::Block);
            reserve(&mut other, 20 * 1024);
            assert!(in_block(big.as_ptr()) && in_block(other.as_ptr()));
        }
    }

    #[test]
    fn a_full_block_refuses_and_the_list_call_ends_the_task() {
        let block = Block::default();
        let _in = enter(&block);
        let mut held: List<List<u8>> = list(place::Block);
        reserve(&mut held, 64);
        let refused = (0..64).any(|_| {
            let mut chunk: List<u8> = list(place::Block);
            let refused = chunk.try_reserve(4000).is_err();
            held.push(chunk);
            refused
        });
        assert!(refused);
        let mut more: List<u8> = list(place::Block);
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            reserve(&mut more, 4000);
        }));
        let payload = ended.expect_err("a full block ends the task");
        assert_eq!(payload.downcast_ref::<OverBudget>(), Some(&OverBudget));
        // What it frees, it can allocate again.
        held.clear();
        reserve(&mut more, 4000);
        assert!(in_block(more.as_ptr()));
    }

    #[test]
    fn the_last_cut_grows_where_it_is() {
        let block = Block::default();
        let _in = enter(&block);
        let mut xs: List<u8> = list(place::Block);
        reserve(&mut xs, 16);
        let at = xs.as_ptr();
        extend(&mut xs, &[7; 16]);
        reserve(&mut xs, 100);
        assert_eq!(xs.as_ptr(), at);
        assert_eq!(&xs[..], &[7; 16]);
    }

    #[test]
    fn a_list_moves_with_its_elements_when_it_cannot_grow_in_place() {
        let block = Block::default();
        let _in = enter(&block);
        let mut xs: List<u32> = list(place::Block);
        let mut ys: List<u32> = list(place::Block);
        for i in 0..2000 {
            push(&mut xs, i);
            push(&mut ys, i * 2);
        }
        assert!(xs.iter().copied().eq(0..2000));
        assert!(ys.iter().copied().eq((0..2000).map(|i| i * 2)));
    }

    #[test]
    fn a_task_polled_inside_another_leaves_its_block_in_place() {
        let outer = Block::default();
        let _outer = enter(&outer);
        let mut a: List<u8> = list(place::Block);
        push(&mut a, 1);
        {
            let inner = Block::default();
            let _inner = enter(&inner);
            let mut b: List<u8> = list(place::Block);
            push(&mut b, 2);
            assert!(!outer.ours(b.as_mut_ptr()));
        }
        push(&mut a, 3);
        assert!(outer.ours(a.as_mut_ptr()));
    }

    #[test]
    fn an_ended_tasks_block_serves_the_next_task() {
        let first = {
            let block = Block::default();
            let _in = enter(&block);
            let mut xs: List<u8> = list(place::Block);
            push(&mut xs, 1);
            drop(xs);
            block.start.get()
        };
        let block = Block::default();
        let _in = enter(&block);
        let mut xs: List<u8> = list(place::Block);
        push(&mut xs, 1);
        assert_eq!(block.start.get(), first);
    }

    #[test]
    fn an_alignment_past_a_page_lives_outside() {
        #[repr(align(8192))]
        struct Wide(#[allow(dead_code)] u8);
        let block = Block::default();
        let _in = enter(&block);
        let mut xs: List<Wide> = list(place::Block);
        push(&mut xs, Wide(1));
        assert!(!in_block(xs.as_ptr()));
    }

    #[test]
    fn a_block_follows_a_full_segment_with_the_next_within_its_budget() {
        // D15: 30 chunks of 4000 bytes, two segments, under a budget
        // of four, and a run of two segments; then all of it given back.
        let block = Block::with_budget(4 * BLOCK);
        let _in = enter(&block);
        let mut held: List<List<u8>> = list(place::Outside);
        for turn in 0..30_u8 {
            let mut chunk: List<u8> = list(place::Block);
            extend(&mut chunk, &[turn; 4000]);
            assert!(Where::Block.holds(chunk.as_mut_ptr()));
            push(&mut held, chunk);
        }
        assert!(
            held.iter()
                .enumerate()
                .all(|(i, c)| c[..] == [i as u8; 4000])
        );
        let mut large: List<u8> = list(place::Block);
        reserve(&mut large, 100 * 1024);
        assert!(Where::Block.holds(large.as_mut_ptr()));
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut more: List<u8> = list(place::Block);
            reserve(&mut more, 100 * 1024);
        }));
        assert!(ended.is_err(), "past the budget the task ends");
        drop(large);
        held.clear();
        // SAFETY: only read, nothing else borrows the chain.
        assert_eq!(unsafe { (*block.chain.get()).extra }, 0);
    }

    #[test]
    fn a_run_of_every_page_takes_a_whole_segment() {
        // D15: a list of exactly 64 KiB fits a segment whose current page
        // holds nothing, in the first segment and in a next one; a small cut
        // after it takes a page of its own, not one of the run's.
        let block = Block::with_budget(4 * BLOCK);
        let _in = enter(&block);
        let mut first: List<u8> = list(place::Block);
        reserve(&mut first, BLOCK);
        let mut small: List<u8> = list(place::Block);
        extend(&mut small, &[7; 100]);
        let mut second: List<u8> = list(place::Block);
        reserve(&mut second, BLOCK);
        extend(&mut first, &[1; BLOCK]);
        extend(&mut second, &[2; BLOCK]);
        assert!(Where::Block.holds(first.as_mut_ptr()) && Where::Block.holds(second.as_mut_ptr()));
        assert!(small[..] == [7; 100] && first.iter().all(|&b| b == 1));
        drop(first);
        drop(second);
        let mut again: List<u8> = list(place::Block);
        reserve(&mut again, BLOCK);
        extend(&mut again, &[3; BLOCK]);
        assert!(small[..] == [7; 100] && again.iter().all(|&b| b == 3));
    }

    #[test]
    fn text_grows_by_whole_strs_and_is_read_unchecked() {
        let block = Block::default();
        let _in = enter(&block);
        let mut text = Text::new_in(place::Block);
        text.push_str("Grüße, ");
        text.push('ü');
        write!(text, "{}", 42).unwrap();
        text.make_ascii_lowercase();
        assert_eq!(text.as_str(), "grüße, ü42");
        assert_eq!(text.len(), text.as_bytes().len());
        assert_eq!(format!("{text}|{text:?}"), "grüße, ü42|\"grüße, ü42\"");
    }

    /// `size` bytes of `fill`, cut at `place::Turn` for just that many.
    fn filled(size: usize, fill: u8) -> List<u8> {
        let mut cut = List::with_capacity_in(size, place::Turn);
        extend(&mut cut, &vec![fill; size]);
        cut
    }

    /// As [`filled`], cut into region `k` of the turn.
    fn filled_in(k: usize, size: usize, fill: u8) -> List<u8> {
        let _in = region(k);
        filled(size, fill)
    }

    /// Whether every byte of `cut` is still `fill`.
    fn is_all(cut: &[u8], fill: u8) -> bool {
        cut == &vec![fill; cut.len()][..]
    }

    /// Whether `cut` lies in the turn's own space, whole.
    fn in_space(block: &Block, cut: &[u8]) -> bool {
        let from = cut
            .as_ptr()
            .addr()
            .wrapping_sub(block.turn_space.get().addr());
        from < TURN && from + cut.len() <= TURN
    }

    /// The segments the block holds beyond its current one.
    fn extra(block: &Block) -> usize {
        // SAFETY: only read, nothing else borrows the chain.
        unsafe { (*block.chain.get()).extra }
    }

    /// The region cuts go to, and the bits of the ones taken.
    fn now_and_taken(block: &Block) -> (usize, u8) {
        // SAFETY: null, or the block's own; only read.
        unsafe { block.regions.get().as_ref() }.map_or((0, 0), |all| (all.now, all.taken))
    }

    /// The turn holds no chunk, in any region, and the chain counts none.
    fn holds_no_chunk(block: &Block) -> bool {
        // SAFETY: only read, nothing else borrows it.
        let numbered = unsafe { (*block.turn_numbered.get()).len() };
        let chunks = (block.turn_chunks.get(), block.turn_held.get());
        chunks == (0, 0) && (block.turn_runs.get(), numbered, extra(block)) == (0, 0, 0)
    }

    /// Run `f`, which leaves by an unwind.
    fn unwound(f: impl FnOnce()) {
        let left = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        assert!(left.is_err());
    }

    #[test]
    fn a_turns_cuts_lie_in_its_region_and_the_next_turn_cuts_there_again() {
        let block = Block::with_budget(4 * BLOCK);
        let _in = enter(&block);
        let before = usage();
        let places: Vec<usize> = (1..=3_u8)
            .map(|turn| {
                let _turn = Turn::start();
                let a = filled(100, turn);
                let b = filled(200, turn + 10);
                assert!(in_space(&block, &a) && in_space(&block, &b));
                assert_eq!((a.place(), b.place()), (Where::Turn, Where::Turn));
                assert!(is_all(&a, turn) && is_all(&b, turn + 10));
                assert_eq!(usage(), before + 300);
                a.as_ptr().addr()
            })
            .collect();
        assert!(places.iter().all(|&at| at == places[0]));
        assert_eq!((block.turn_end.get(), usage()), (0, before));
    }

    #[test]
    fn an_inner_turns_reset_leaves_the_outer_turns_values() {
        let block = Block::with_budget(4 * BLOCK);
        let _in = enter(&block);
        let _outer = Turn::start();
        let a = filled(100, 1);
        let mut places = Vec::new();
        for turn in 10..13 {
            let _inner = Turn::start();
            let cut = filled(500, turn);
            places.push(cut.as_ptr().addr());
            assert!(is_all(&cut, turn) && is_all(&a, 1));
        }
        let b = filled(500, 2);
        places.push(b.as_ptr().addr());
        assert!(places.iter().all(|&at| at == places[0]));
        assert!(is_all(&a, 1) && is_all(&b, 2));
    }

    #[test]
    fn a_turn_left_by_a_panic_gives_its_cuts_back() {
        let block = Block::with_budget(8 * BLOCK);
        let _in = enter(&block);
        let _outer = Turn::start();
        let a = filled(100, 1);
        let mut place = 0;
        unwound(|| {
            let _inner = Turn::start();
            let small = filled(100, 2);
            place = small.as_ptr().addr();
            let _past_the_space = filled(TURN, 3);
            assert_eq!(extra(&block), 1);
            std::panic::resume_unwind(Box::new(()));
        });
        assert!(holds_no_chunk(&block));
        let b = filled(100, 4);
        assert_eq!(b.as_ptr().addr(), place);
        assert!(is_all(&a, 1) && is_all(&b, 4));
    }

    #[test]
    fn a_turn_past_its_space_takes_chunks_and_gives_them_back() {
        let block = Block::with_budget(8 * BLOCK);
        let _in = enter(&block);
        let mut chunks = [0; 2];
        for _ in 0..2 {
            let _outer = Turn::start();
            // One in the space, the others past it: six fill a chunk.
            let held: Vec<List<u8>> = (1..=8).map(|i| filled(10_000, i)).collect();
            assert!(in_space(&block, &held[0]) && !in_space(&block, &held[1]));
            assert_eq!((block.turn_chunks.get(), extra(&block)), (2, 2));
            {
                // Longer than a segment, and a small one behind it, in the
                // run's second segment.
                let _inner = Turn::start();
                let long = filled(BLOCK + 1000, 20);
                let behind = filled(100, 21);
                assert_eq!((block.turn_runs.get(), extra(&block)), (1, 4));
                assert_eq!((long.place(), behind.place()), (Where::Turn, Where::Turn));
                assert_eq!(behind.as_ptr().addr(), long.as_ptr().addr() + BLOCK + 1000);
                assert!(is_all(&long, 20) && is_all(&behind, 21));
            }
            // The outer turn's chunks stay, and its next cut follows its last.
            assert_eq!((block.turn_runs.get(), extra(&block)), (0, 2));
            let next = filled(1000, 30);
            assert_eq!(next.as_ptr().addr(), held[7].as_ptr().addr() + 10_000);
            assert!(is_all(&next, 30));
            assert!((1..=8).zip(&held).all(|(i, cut)| is_all(cut, i)));
            chunks = [1, 7].map(|i| held[i].as_ptr().addr() / BLOCK);
        }
        assert!(holds_no_chunk(&block));
        // And their memory is the thread's again.
        let spares = SPARE.with(|spare| spare.0.get()).map(number);
        assert!(chunks.iter().all(|chunk| spares.contains(chunk)));
    }

    #[test]
    fn the_last_cut_of_a_turn_grows_where_it_is() {
        let block = Block::with_budget(16 * BLOCK);
        let _in = enter(&block);
        let _turn = Turn::start();
        // In the space, then in a chunk.
        for size in [100, TURN] {
            let mut first = filled(size, 1);
            let at = first.as_ptr();
            first.reserve_in(size + 1, place::Turn);
            assert_eq!(first.as_ptr(), at);
            extend(&mut first, &vec![1; size + 1]);
            let second = filled(50, 2);
            assert!(is_all(&first, 1) && is_all(&second, 2));
            // No longer the last: it moves, to the pages.
            first.reserve_in(2 * size, place::Turn);
            assert_eq!((first.len(), first.place()), (2 * size + 1, Where::Block));
            extend(&mut first, &[1; 50]);
            assert!(is_all(&first, 1) && is_all(&second, 2));
        }
    }

    #[test]
    fn an_outer_list_grown_in_an_inner_turn_keeps_its_elements() {
        let block = Block::with_budget(4 * BLOCK);
        let _in = enter(&block);
        let _outer = Turn::start();
        // The last cut before the inner turn, with room behind it that the
        // inner turn's reset gives back.
        let mut grown = filled(100, 1);
        {
            let _inner = Turn::start();
            grown.reserve_in(100, place::Turn);
            extend(&mut grown, &[1; 100]);
            assert!(is_all(&filled(100, 2), 2));
        }
        let after = filled(400, 3);
        assert_eq!(grown.len(), 200);
        assert!(is_all(&grown, 1) && is_all(&after, 3));
        // After the reset a cut from before the mark does not grow in place
        // either.
        let mut last = filled(100, 4);
        drop(Turn::start());
        last.reserve_in(100, place::Turn);
        assert_eq!(last.place(), Where::Block);
        assert!(is_all(&last, 4));
    }

    #[test]
    fn a_mark_around_one_value_gives_its_place_to_the_next() {
        let block = Block::with_budget(8 * BLOCK);
        let _in = enter(&block);
        let _turn = Turn::start();
        let before = filled(1000, 1);
        // The second value needs a chunk of its own.
        let places = [100, BLOCK, 100, 100].map(|size| {
            let mark = turn_mark();
            let value = filled(size, 2);
            let place = value.as_ptr().addr();
            assert!(is_all(&value, 2));
            drop(value);
            turn_reset(mark);
            assert!(is_all(&before, 1) && holds_no_chunk(&block));
            place
        });
        assert_eq!((places[0], places[0]), (places[2], places[3]));
        let after = filled(1000, 3);
        assert_eq!(after.as_ptr().addr(), places[0]);
        assert!(is_all(&before, 1) && is_all(&after, 3));
    }

    #[test]
    fn a_region_is_emptied_and_used_again_while_anothers_values_are_read() {
        // One chunk a region, two, and a run for a cut longer than a segment.
        for (sizes, chunks) in [
            (&[100, 3000][..], 1),
            (&[30_000, 30_000, 30_000], 2),
            (&[100, BLOCK + 1000, 100], 3),
        ] {
            let block = Block::with_budget(16 * BLOCK);
            let _in = enter(&block);
            let before = usage();
            let cut = |k, fill| -> Vec<List<u8>> {
                sizes.iter().map(|&n| filled_in(k, n, fill)).collect()
            };
            let good = |cuts: &[List<u8>], fill| cuts.iter().all(|cut| is_all(cut, fill));
            {
                let _turn = Turn::start();
                let _lives = Lives::start();
                let own = filled(100, 1);
                let mut a = cut(1, 10);
                let mut b = cut(2, 20);
                assert_eq!(extra(&block), 2 * chunks);
                for round in 1..4 {
                    // `a` is replaced while `b` lives on, then `b` while the
                    // new `a` does.
                    drop(a);
                    region_reset(1);
                    assert_eq!(extra(&block), chunks);
                    a = cut(1, 10 + round);
                    assert!(good(&a, 10 + round) && good(&b, 20 + round - 1));
                    drop(b);
                    region_reset(2);
                    b = cut(2, 20 + round);
                    assert!(good(&a, 10 + round) && good(&b, 20 + round));
                    assert_eq!(extra(&block), 2 * chunks);
                }
                assert!(in_space(&block, &own) && is_all(&own, 1));
                let bytes: usize = sizes.iter().sum();
                assert_eq!(usage(), before + 100 + 2 * bytes as i64);
            }
            assert!(holds_no_chunk(&block));
            assert_eq!((now_and_taken(&block), usage()), ((0, 0), before));
        }
    }

    #[test]
    fn a_region_that_cuts_go_to_is_not_emptied() {
        let block = Block::with_budget(8 * BLOCK);
        let _in = enter(&block);
        let _turn = Turn::start();
        let _lives = Lives::start();
        let a = filled_in(1, 100, 1);
        {
            let _in = region(1);
            region_reset(1);
            let b = filled(100, 2);
            assert_eq!(b.as_ptr().addr(), a.as_ptr().addr() + 104);
            assert!(is_all(&a, 1) && is_all(&b, 2));
        }
        assert_eq!(now_and_taken(&block), (0, 0b10));
    }

    #[test]
    fn a_turn_inside_a_region_goes_back_to_where_the_region_stood() {
        let block = Block::with_budget(8 * BLOCK);
        let _in = enter(&block);
        let _turn = Turn::start();
        let _lives = Lives::start();
        let own = filled(100, 1);
        let _to = region(1);
        let a = filled(100, 2);
        let mut places = Vec::new();
        for turn in 10..12 {
            let _inner = Turn::start();
            let small = filled(200, turn);
            let further = filled(BLOCK - 100, turn);
            assert_eq!(extra(&block), 2);
            assert!(is_all(&small, turn) && is_all(&further, turn));
            places.push(small.as_ptr().addr());
        }
        assert_eq!(extra(&block), 1);
        let b = filled(200, 3);
        places.push(b.as_ptr().addr());
        assert!(places.iter().all(|&at| at == places[0]));
        assert!(is_all(&own, 1) && is_all(&a, 2) && is_all(&b, 3));
    }

    #[test]
    fn a_value_is_freed_by_its_address_whichever_region_cuts_go_to() {
        let block = Block::with_budget(16 * BLOCK);
        let _in = enter(&block);
        let _turn = Turn::start();
        let _lives = Lives::start();
        for (now, size) in [(0, 100), (2, 100), (0, BLOCK + 1000), (2, BLOCK + 1000)] {
            let first = filled_in(1, size, 1);
            // Of a long first cut, this one lies in the run's second segment.
            let second = filled_in(1, 100, 2);
            let _to = region(now);
            let mut outside: List<u8> = list(place::Outside);
            extend(&mut outside, &[3; 100]);
            assert_eq!((first.place(), second.place()), (Where::Turn, Where::Turn));
            assert_eq!(outside.place(), Where::Outside);
            // A filter that rules nothing out, as where the outside value's
            // number falls on a bit of the block's: its address must answer.
            block.held_filter.set(u64::MAX);
            quick_of(&block);
            let held = extra(&block);
            drop(first);
            drop(outside);
            assert_eq!(extra(&block), held);
            assert!(is_all(&second, 2));
            drop(second);
            region_reset(1);
            assert!(extra(&block) < held);
        }
    }

    #[test]
    fn a_number_that_is_no_region_leaves_cuts_where_they_go() {
        let block = Block::with_budget(8 * BLOCK);
        let _in = enter(&block);
        let _turn = Turn::start();
        let mut last = filled(80, 1);
        for k in [0, REGIONS, REGIONS + 1, usize::MAX] {
            let to = region(k);
            assert!(to.0.is_none());
            let next = filled(80, 2);
            assert_eq!(next.as_ptr().addr(), last.as_ptr().addr() + 80);
            drop(to);
            region_reset(k);
            assert!(is_all(&last, last[0]) && is_all(&next, 2));
            last = next;
        }
        assert!(holds_no_chunk(&block));
    }

    #[test]
    fn without_a_turn_or_a_task_there_is_no_region() {
        // Without a task: outside.
        {
            let _lives = Lives::start();
            let value = filled_in(1, 100, 1);
            region_reset(1);
            assert_eq!(value.place(), Where::Outside);
            assert!(is_all(&value, 1));
        }
        // Without an open turn: the block's pages, before its first turn
        // and after one.
        let block = Block::with_budget(8 * BLOCK);
        let _in = enter(&block);
        for _ in 0..2 {
            let _lives = Lives::start();
            let to = region(1);
            assert!(to.0.is_none());
            let value = filled(100, 2);
            region_reset(1);
            assert_eq!(value.place(), Where::Block);
            assert!(is_all(&value, 2) && holds_no_chunk(&block));
            drop(Turn::start());
        }
    }

    #[test]
    fn a_region_the_budget_has_no_room_for_leaves_cuts_where_they_go() {
        // The space and one chunk fit, no second chunk.
        let block = Block::with_budget(2 * BLOCK);
        let _in = enter(&block);
        let _turn = Turn::start();
        let _lives = Lives::start();
        let own = filled(80, 1);
        let a = filled_in(1, 80, 2);
        {
            let to = region(2);
            assert!(to.0.is_none());
            let b = filled(80, 3);
            assert_eq!(b.as_ptr().addr(), own.as_ptr().addr() + 80);
            // From region 1 as well: cuts stay in it.
            let _one = region(1);
            let two = region(2);
            assert!(two.0.is_none());
            let c = filled(80, 4);
            assert_eq!(c.as_ptr().addr(), a.as_ptr().addr() + 80);
            assert!(is_all(&own, 1) && is_all(&a, 2) && is_all(&b, 3) && is_all(&c, 4));
        }
        assert_eq!(now_and_taken(&block), (0, 0b10));
        // Region 1 emptied, its room serves region 2.
        drop(a);
        region_reset(1);
        let d = filled_in(2, 80, 5);
        assert_eq!((now_and_taken(&block), extra(&block)), ((0, 0b100), 1));
        assert!(is_all(&own, 1) && is_all(&d, 5));
    }

    #[test]
    fn an_inner_lives_leaves_a_region_an_outer_one_holds() {
        let block = Block::with_budget(8 * BLOCK);
        let _in = enter(&block);
        let _turn = Turn::start();
        let own = filled(80, 1);
        let _outer = Lives::start();
        let a = filled_in(1, 80, 2);
        {
            let _inner = Lives::start();
            let to = region(1);
            assert!(to.0.is_none());
            let stays = filled(80, 3);
            assert_eq!(stays.as_ptr().addr(), own.as_ptr().addr() + 80);
            drop(to);
            region_reset(1);
            let b = filled_in(2, 80, 4);
            {
                let _innermost = Lives::start();
                region_reset(2);
                let c = filled_in(3, 80, 5);
                assert_eq!(now_and_taken(&block), (0, 0b1110));
                assert!(is_all(&a, 2) && is_all(&b, 4) && is_all(&c, 5));
            }
            assert_eq!(now_and_taken(&block), (0, 0b110));
            assert!(is_all(&a, 2) && is_all(&stays, 3) && is_all(&b, 4));
        }
        assert_eq!((now_and_taken(&block), extra(&block)), ((0, 0b10), 1));
        // The outer one cuts into its region again, and empties it.
        let next = filled_in(1, 80, 6);
        assert_eq!(next.as_ptr().addr(), a.as_ptr().addr() + 80);
        assert!(is_all(&own, 1) && is_all(&a, 2) && is_all(&next, 6));
        drop((a, next));
        region_reset(1);
        assert!(holds_no_chunk(&block));
    }

    #[test]
    fn regions_left_by_a_panic_go_back_to_the_one_before() {
        let block = Block::with_budget(8 * BLOCK);
        let _in = enter(&block);
        let _turn = Turn::start();
        let _outer = Lives::start();
        let _to = region(1);
        let a = filled(80, 1);
        unwound(|| {
            let _inner = Lives::start();
            let _two = region(2);
            let _b = filled(80, 2);
            let _three = region(3);
            let _c = filled(BLOCK + 1000, 3);
            assert_eq!((now_and_taken(&block), extra(&block)), ((3, 0b1110), 5));
            std::panic::resume_unwind(Box::new(()));
        });
        assert_eq!((now_and_taken(&block), extra(&block)), ((1, 0b10), 1));
        let next = filled(80, 4);
        assert_eq!(next.as_ptr().addr(), a.as_ptr().addr() + 80);
        assert!(is_all(&a, 1) && is_all(&next, 4));
        // The region the panic emptied is the outer one's to take now.
        let b = filled_in(2, 80, 5);
        assert!(is_all(&a, 1) && is_all(&next, 4) && is_all(&b, 5));
    }

    #[test]
    fn a_block_dropped_with_its_regions_gives_every_segment_back() {
        // With cuts going to the turn's own region and to another. A thread
        // of its own starts with no spares, so what the block gives back is
        // seen there, segment by segment: Miri does not report a lost one,
        // which lies in a chunk the pool still reaches. It does report a lost
        // run of segments, the turn's space and the regions' fields.
        for now in [0, 2] {
            let test = move || {
                let block = Block::with_budget(16 * BLOCK);
                let entered = enter(&block);
                // Kept past the drop of the block, as no guard would.
                std::mem::forget(Turn::start());
                let page =
                    std::mem::ManuallyDrop::new(List::<u8>::with_capacity_in(8, place::Block));
                let cuts = [(0, TURN + 1), (1, 100), (2, 100), (1, BLOCK + 1000)]
                    .map(|(k, size)| std::mem::ManuallyDrop::new(filled_in(k, size, 1)));
                std::mem::forget(region(now));
                assert_eq!((now_and_taken(&block), extra(&block)), ((now, 0b110), 5));
                let mut held =
                    [&page, &cuts[0], &cuts[1], &cuts[2]].map(|cut| cut.as_ptr().addr() / BLOCK);
                drop(entered);
                drop(block);
                let mut given = SPARE.with(|spare| spare.0.get()).map(number);
                held.sort_unstable();
                given.sort_unstable();
                assert_eq!(given, held);
            };
            std::thread::spawn(test).join().unwrap();
        }
    }
}
