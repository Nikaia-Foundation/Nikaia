//! `std::mem` - the calling thread's memory, counted (ADR-testing-v1).
//!
//! Both functions read a per-thread counter of the program's allocator,
//! `task-block`'s `Counting` (ADR-327 D9, D10), which counts every request
//! and free of the thread that makes it. Neither hands out an address (D3).
//! They stay Rust: the counters live inside the allocator, which is
//! `task-block`'s (ADR-218), and these two lines only read them.
//!
//! [`Room`] and the thread's mark are primitives of `std`'s own Nikaia
//! (ADR-platform-layer-v1 D2, #6263), the parser runtime's `Spare` and
//! `KeptSpare`; so are [`Texts`], under its `Texts` (ADR-tether-v1), and
//! [`Checked`], under its stream's buffer. No program names them.

use crate::block::names::{String as Text, Vec as List};

/// **How many times the calling thread has requested memory** since it
/// started (ADR-testing-v1 D11). Equal before and after an operation means the
/// operation requested nothing.
#[inline]
pub fn allocations() -> i64 {
    task_block::allocations()
}

/// **The calling thread's bytes in use** (ADR-testing-v1 D12): what it allocated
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

/// **Texts that stay where they were put while more are**: `tether`'s keep for
/// `std`'s texts (ADR-platform-layer-v1, ADR-tether-v1), the primitive under the
/// parser runtime's `Texts`.
#[derive(Default)]
pub struct Texts(::tether::Keep);

impl Texts {
    /// An empty one.
    #[inline]
    pub fn new() -> Texts {
        Texts(::tether::Keep::new())
    }

    /// Puts `text` in, and hands out a view of it for as long as the store is
    /// lent.
    #[inline]
    pub fn put(&self, text: Text) -> &str {
        self.0.put_viewed(text)
    }

    /// How many are held.
    #[inline]
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> i64 {
        self.0.len() as i64
    }

    /// Lets them all go.
    #[inline]
    pub fn clear(&mut self) {
        self.0 = ::tether::Keep::new();
    }
}

impl std::fmt::Debug for Texts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Texts").field("len", &self.len()).finish()
    }
}

/// **Bytes of which one stretch is known to be UTF-8**: `checked-text`'s run
/// over `std`'s list (ADR-platform-layer-v1), the primitive under the buffer of
/// the parser runtime's stream. A position that is not one of the bytes' has
/// nothing checked and no text.
pub struct Checked(checked_text::CheckedRun<List<u8>>);

impl Checked {
    /// `bytes`, with nothing of them checked yet.
    #[inline]
    pub fn new(bytes: List<u8>) -> Checked {
        Checked(checked_text::CheckedRun::new(bytes))
    }

    /// The bytes, as they are.
    #[inline]
    pub fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }

    /// Checks `start..<end`, and says where the text that begins at `start`
    /// ends.
    #[inline]
    pub fn check(&mut self, start: i64, end: i64) -> i64 {
        self.0.check(start as usize..end as usize) as i64
    }

    /// The text at `start..<end`, where it was checked and is whole characters.
    #[inline]
    pub fn text(&self, start: i64, end: i64) -> Option<&str> {
        self.0.text(start as usize..end as usize)
    }

    /// Hands out the bytes, to change, and holds none: what was checked is
    /// forgotten.
    #[inline]
    pub fn take_bytes(&mut self) -> List<u8> {
        std::mem::take(self.0.get_mut())
    }
}

impl std::fmt::Debug for Checked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checked")
            .field("len", &self.bytes().len())
            .finish()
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
