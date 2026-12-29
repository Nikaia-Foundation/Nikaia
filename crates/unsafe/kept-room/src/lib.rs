//! The memory of an emptied `Vec`, kept without its item type, and one place
//! per thread to hold it between two calls. See `README.md`.

use std::alloc::{Layout, dealloc};
use std::cell::Cell;
use std::mem::{ManuallyDrop, replace, swap};
use std::ptr::NonNull;

/// **The room of a list that was emptied**, without the type of its items:
/// where it is, how many items it has room for, and an item's size and
/// alignment. A capacity of 0 is no room.
#[derive(Debug)]
pub struct Room {
    ptr: NonNull<u8>,
    capacity: usize,
    size: usize,
    align: usize,
}

// SAFETY: a `Room` owns memory of the global allocator that holds no value;
// any thread may use or free it.
unsafe impl Send for Room {}
// SAFETY: `&Room` reads three numbers and never the memory.
unsafe impl Sync for Room {}

impl Room {
    /// No room.
    #[inline]
    pub const fn new() -> Room {
        Room {
            ptr: NonNull::dangling(),
            capacity: 0,
            size: 0,
            align: 1,
        }
    }

    /// How many bytes the room is large.
    #[inline]
    pub fn bytes(&self) -> usize {
        self.capacity * self.size
    }

    /// An empty list with this room, where a `T` has the size and the
    /// alignment of the items it was made for; a new list otherwise, and the
    /// room stays.
    #[inline]
    pub fn take<T>(&mut self) -> Vec<T> {
        if self.capacity == 0 || self.size != size_of::<T>() || self.align != align_of::<T>() {
            return Vec::new();
        }
        let capacity = replace(&mut self.capacity, 0);
        // SAFETY: `ptr` came out of a `Vec` in `put`, whose items had this
        // size and alignment, so it was allocated with `T`'s layout for
        // `capacity` items; no item is claimed. The capacity is 0 from here
        // on, so the memory has one owner.
        unsafe { Vec::from_raw_parts(self.ptr.as_ptr().cast::<T>(), 0, capacity) }
    }

    /// Empties `list` and keeps its room, freeing the one held before. A list
    /// without memory leaves that one in place.
    #[inline]
    pub fn put<T>(&mut self, mut list: Vec<T>) {
        list.clear();
        if list.capacity() == 0 || size_of::<T>() == 0 {
            return;
        }
        self.free();
        let mut list = ManuallyDrop::new(list);
        // SAFETY: a `Vec`'s pointer is never null.
        self.ptr = unsafe { NonNull::new_unchecked(list.as_mut_ptr().cast::<u8>()) };
        self.capacity = list.capacity();
        self.size = size_of::<T>();
        self.align = align_of::<T>();
    }

    /// Exchanges this room with the one the calling thread holds, which is
    /// none at first. Nothing happens on a thread that is ending and has freed
    /// its room.
    #[inline]
    pub fn swap_with_thread(&mut self) {
        let _ = HELD.try_with(|held| {
            let mut room = held.take();
            swap(&mut room, self);
            held.set(room);
        });
    }

    #[inline]
    fn free(&mut self) {
        let capacity = replace(&mut self.capacity, 0);
        if capacity == 0 {
            return;
        }
        // SAFETY: the memory of a `Vec` whose items had `size` and `align`
        // and which had room for `capacity` of them: that is the layout it was
        // allocated with, checked against `isize::MAX` then. The capacity is
        // 0 from here on, so nothing frees it again.
        unsafe {
            let layout = Layout::from_size_align_unchecked(self.size * capacity, self.align);
            dealloc(self.ptr.as_ptr(), layout);
        }
    }
}

impl Default for Room {
    #[inline]
    fn default() -> Room {
        Room::new()
    }
}

impl Drop for Room {
    #[inline]
    fn drop(&mut self) {
        self.free();
    }
}

thread_local! {
    /// The room the thread holds. Its first use registers a destructor.
    static HELD: Cell<Room> = const { Cell::new(Room::new()) };
    /// Whether the thread is marked. A flag of its own, since reading it
    /// registers no destructor.
    static MARKED: Cell<bool> = const { Cell::new(false) };
}

/// Whether [`mark_thread`] ran on the calling thread.
#[inline]
pub fn thread_is_marked() -> bool {
    MARKED.get()
}

/// Marks the calling thread until it ends.
#[inline]
pub fn mark_thread() {
    MARKED.set(true);
}
