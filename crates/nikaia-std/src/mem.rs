//! `std::mem` - the calling thread's memory, counted (ADR-400).
//!
//! Both functions read a per-thread counter of the program's allocator,
//! `task-block`'s `Counting` (ADR-327 D9, D10), which counts every request
//! and free of the thread that makes it. Neither hands out an address (D3).
//! They stay Rust: the counters live inside the allocator, which is
//! `task-block`'s (ADR-218), and these two lines only read them.
//!
//! [`Room`] and the thread's mark are primitives of `std`'s own Nikaia
//! (ADR-platform-layer-v1 D2, #6263), the parser runtime's `Spare` and
//! `KeptSpare`; no program names them.

use crate::block::names::Vec as List;

/// **How many times the calling thread has requested memory** since it
/// started (ADR-400 D1). Equal before and after an operation means the
/// operation requested nothing.
#[inline]
pub fn allocations() -> i64 {
    task_block::allocations()
}

/// **The calling thread's bytes in use** (ADR-400 D2): what it allocated
/// less what it freed. A free counts on the freeing thread, so it may be
/// negative.
#[inline]
pub fn usage() -> i64 {
    task_block::usage()
}

/// **The room of an emptied list, without the type of its items**: `kept-room`
/// for `std`'s lists.
///
/// Only a list outside every block has a room to keep: the memory of one in a
/// task's block or a loop's turn ends with that block. Such a list becomes a
/// `Vec` with no memory here, since it is emptied first.
#[derive(Debug, Default)]
pub struct Room(kept_room::Room);

impl Room {
    /// No room.
    #[inline]
    pub fn new() -> Room {
        Room(kept_room::Room::new())
    }

    /// How many bytes it is large.
    #[inline]
    pub fn bytes(&self) -> i64 {
        self.0.bytes() as i64
    }

    /// An empty list with this room where a `T` has the size and alignment of
    /// the items it was made for, a new list otherwise.
    #[inline]
    pub fn take<T>(&mut self) -> List<T> {
        List::from(self.0.take::<T>())
    }

    /// Empties `list` and keeps its room, freeing the one held before.
    #[inline]
    pub fn put<T>(&mut self, mut list: List<T>) {
        list.clear();
        self.0.put(Vec::from(list));
    }

    /// Exchanges this room with the one the calling thread holds.
    #[inline]
    pub fn swap_with_thread(&mut self) {
        self.0.swap_with_thread();
    }
}

/// Whether [`mark_thread`] ran on the calling thread.
#[inline]
pub fn thread_is_marked() -> bool {
    kept_room::thread_is_marked()
}

/// Marks the calling thread until it ends.
#[inline]
pub fn mark_thread() {
    kept_room::mark_thread()
}
