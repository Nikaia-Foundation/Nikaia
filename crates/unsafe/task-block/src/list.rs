//! **`List`'s ground** (ADR-327 D4, #490 step 1 of the switch): a list placed
//! by its handle, whose every growth goes through `try_reserve`, so a full
//! block ends the task in [`full`] instead of aborting the process.
//!
//! A newtype and not `allocator-api2`'s `Vec<T, A>` itself: Rust's orphan
//! rule lets neither this crate nor `nikaia-std` give that `Vec` a
//! `FromIterator` (what `.collect()` needs), and its own `push`, `insert` and
//! `extend` abort on a refusal. What only reads is the slice's ([`Deref`]).
//!
//! **Toward Rust it crosses as it is** where it lives outside the running
//! task's block (D8): [`From<List<T>>`](List#impl-From<List<T>>-for-Vec<T>)
//! for `Vec<T>` hands over the same memory, as `From<Vec<T>>` takes it; only a
//! list in the block is copied out, which D9 lets the emitter never ask for.

use crate::placed::PlacedVec;
use crate::{Address, Place, Where, full};
use allocator_api2::alloc::{Allocator, Layout};
use allocator_api2::vec::Vec as ApiVec;
use std::borrow::{Borrow, BorrowMut};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut, RangeBounds};

/// **A list whose growth may be refused** (D4), placed by its handle.
///
/// **It holds its buffer directly** (#490, supervisor 2026-11-09), so it is
/// as large as a `Vec`, 24 bytes: no place is kept beside it (ADR-327 D19): the nesting depth on the default stack.
/// The buffer is `placed::PlacedVec`, its length first (#3821).
/// It has no `#[may_dangle]` on stable Rust, so a list
/// of views keeps what it views borrowed until it is dropped; the emitter
/// drops such a list at its last use where what it views ends first
/// (`view_list_drops`).
pub struct List<T> {
    items: PlacedVec<T>,
}

const _: () = assert!(size_of::<List<u8>>() == size_of::<PlacedVec<u8>>());
// Three words of the target: 24 bytes on a 64-bit one, 12 on wasm32.
const _: () = assert!(size_of::<List<u8>>() == 3 * size_of::<usize>());

/// **What a list's growth does to its `Vec`**, whoever holds it: a [`List`] or a
/// [`Text`](crate::Text).
pub(crate) trait Grow<T> {
    /// Room for `more` elements, or the task ends (D6).
    fn grow(&mut self, more: usize);
    /// Room for exactly `more` elements, or the task ends (D6).
    fn grow_exact(&mut self, more: usize);
    /// Push `item`, ending the task where the block refuses (D6).
    fn push_or_end(&mut self, item: T);
    /// The elements from `at` on, as a new `Vec` in the same place.
    fn split_off_placed(&mut self, at: usize) -> PlacedVec<T>;
    /// Whether its memory is the global allocator's, or none at all.
    fn is_outside(&self) -> bool;
    /// Append a run of elements with one copy.
    fn extend_copied(&mut self, run: &[T])
    where
        T: Copy;
}

/// **Ends the process where it is dropped**: held across [`grown`]'s
/// `try_reserve`, while a second `Vec` stands for the parts its caller's
/// place still holds, so an unwind out of the allocator cannot leave that
/// place owning a buffer that moved (#3172).
struct AbortOnUnwind;

impl Drop for AbortOnUnwind {
    #[cold]
    fn drop(&mut self) {
        std::process::abort()
    }
}

/// **Room for `more`, out of line, the `Vec` handed over as its parts and
/// its new pointer and capacity handed back** (#3172), all in registers:
/// `push_or_end`'s growth and `Text::push`'s. Taking the `Vec` by `&mut`, the
/// call let the list's address escape, so LLVM kept its length and pointer in
/// memory for the whole function, and every append in it, the proved ones
/// too, loaded and stored the length (about 7.5 instructions a byte). Taking
/// and returning the whole `Vec` by value cost two 32-byte copies a growth,
/// 1 % on `check.gate`; the parts cost nothing over the `&mut`.
///
/// **[`Grow::grow`] keeps its `try_reserve` inline**: sending it here too
/// cost 3.9 % on `check.gate` (1,249.7 M Ir against 1,203.4 M, 2026-12-04),
/// where an inlined growth of an empty `Vec` allocates directly.
///
/// **Sound on every way out.** The `Vec` rebuilt from the parts is never
/// dropped here (`ManuallyDrop`): the caller's place still holds the same
/// parts, and stays their one owner until [`grow_in_place`] writes the grown
/// ones over them. A refusal leaves the `Vec` as it was (`try_reserve`'s
/// contract), so the unwind of [`full`] drops the caller's place once, as it
/// was. A panic out of `try_reserve` itself (the allocator's) may come after
/// the buffer moved, which would leave the caller's parts dangling, so it ends
/// the process ([`AbortOnUnwind`]) before any drop runs.
#[cold]
#[inline(never)]
#[track_caller]
fn grown<T, A: Allocator>(
    ptr: *mut T,
    len: usize,
    capacity: usize,
    place: A,
    more: usize,
) -> (*mut T, usize) {
    // SAFETY: the parts of a live `Vec`, which `grow_in_place` read from it.
    let mut items =
        ManuallyDrop::new(unsafe { ApiVec::from_raw_parts_in(ptr, len, capacity, place) });
    let guard = AbortOnUnwind;
    let refused = items.try_reserve(more).is_err();
    std::mem::forget(guard);
    if refused {
        full()
    }
    (items.as_mut_ptr(), items.capacity())
}

/// **Room for `more` in `items`' place, through [`grown`]**: only the
/// `Vec`'s parts cross the call, so its address does not escape.
#[inline(always)]
#[track_caller]
pub(crate) fn grow_in_place<T>(items: &mut PlacedVec<T>, more: usize) {
    let len = items.len();
    let (ptr, capacity) = grown_here(items.as_mut_ptr(), len, items.capacity(), more);
    // SAFETY: as in `grow_in_place_at`.
    unsafe {
        std::ptr::write(
            items,
            PlacedVec::from_raw_parts_in(ptr, len, capacity, Address),
        )
    }
}

/// **[`grown`] where the build does not tell the place** (D19): the mark of
/// an empty `Vec`, else its address, answers.
#[cold]
#[inline(never)]
#[track_caller]
fn grown_here<T>(ptr: *mut T, len: usize, capacity: usize, more: usize) -> (*mut T, usize) {
    // A `Vec` with room grows, never allocates afresh, and [`Address`]'s
    // growth asks the address itself: asking it here first as well
    // (`Where::of`) looked twice (#3596). Only an empty one reads its mark.
    // An empty one of no mark is outside, and grows with the global
    // allocator itself, not through [`Where`]'s branches (#4060).
    if capacity == 0 {
        match Where::marked(ptr) {
            Some(at) => grown(ptr, len, capacity, at, more),
            None => grown(ptr, len, capacity, crate::place::Outside, more),
        }
    } else {
        grown(ptr, len, capacity, Address, more)
    }
}

/// **Room for `more` in the place the build tells** (D19), through
/// [`grown`].
#[inline(always)]
#[track_caller]
pub(crate) fn grow_in_place_at<T, P: Place>(items: &mut PlacedVec<T>, place: P, more: usize) {
    let len = items.len();
    let (ptr, capacity) = grown(items.as_mut_ptr(), len, items.capacity(), place, more);
    // SAFETY: `grown` returned the grown buffer of the `Vec` whose parts it
    // took, with the same elements: written over the old parts without
    // dropping them, it has one owner again. Where `grown` does not return
    // (a refusal, or an abort), the place still holds the old parts, as they
    // were.
    unsafe {
        std::ptr::write(
            items,
            PlacedVec::from_raw_parts_in(ptr, len, capacity, Address),
        )
    }
}

/// **Exactly `more` for an empty `Vec` of a marked place** (D19): nothing
/// to move, so the room is made there and the parts written over the empty
/// ones.
#[cold]
#[inline(never)]
#[track_caller]
fn grow_exact_at<T>(items: &mut PlacedVec<T>, at: Where, more: usize) {
    let mut placed = ManuallyDrop::new(ApiVec::<T, Where>::new_in(at));
    if placed.try_reserve_exact(more).is_err() {
        full()
    }
    // SAFETY: a marked `Vec` has no room and no elements, so it holds
    // nothing to drop; the new buffer, with no elements, has one owner again.
    unsafe {
        std::ptr::write(
            items,
            PlacedVec::from_raw_parts_in(placed.as_mut_ptr(), 0, placed.capacity(), Address),
        )
    }
}

/// **A `Vec` with room for exactly `room`, made at the place the build
/// tells** (D19): the place's own allocator, so a place known while
/// building asks no mark and no address (#3596: through an empty marked
/// `Vec` and its growth, every copy of a text or list outside compared its
/// pointer with both marks first). Where the block refuses, the task ends
/// (D6).
#[inline(always)]
#[track_caller]
pub(crate) fn with_room_at<T, P: Place>(room: usize, place: P) -> PlacedVec<T> {
    if room == 0 {
        return empty_at(place.at());
    }
    let mut placed = ManuallyDrop::new(ApiVec::<T, P>::new_in(place));
    if placed.try_reserve_exact(room).is_err() {
        full()
    }
    // SAFETY: the new buffer, with no elements, has one owner again; it is
    // freed and grown by its address as every place's is.
    unsafe { PlacedVec::from_raw_parts_in(placed.as_mut_ptr(), 0, placed.capacity(), Address) }
}

/// **An empty `Vec` placed at `at`** (D19): no room, its pointer the
/// place's mark, so its first growth goes there.
#[inline(always)]
pub(crate) fn empty_at<T>(at: Where) -> PlacedVec<T> {
    // SAFETY: no room, so nothing is allocated or freed; a mark is aligned
    // for every `T` it is given to, else it is dangling.
    unsafe { PlacedVec::from_raw_parts_in(at.mark::<T>().as_ptr(), 0, 0, Address) }
}

impl<T> Grow<T> for PlacedVec<T> {
    #[inline]
    #[track_caller]
    fn grow(&mut self, more: usize) {
        if self.capacity() - self.len() < more {
            if Where::marked(self.as_ptr()).is_some() {
                grow_in_place(self, more);
            } else if self.try_reserve(more).is_err() {
                full()
            }
        }
    }

    #[inline]
    #[track_caller]
    fn grow_exact(&mut self, more: usize) {
        if self.capacity() - self.len() < more {
            if let Some(at) = Where::marked(self.as_ptr()) {
                grow_exact_at(self, at, more);
            } else if self.try_reserve_exact(more).is_err() {
                full()
            }
        }
    }

    /// **Only the store is inlined** (#1878), as `std`'s `Vec::push` keeps
    /// its `grow_one` out of line: with `try_reserve` and `allocator-api2`'s
    /// own `push` (which checks the room a second time) inlined, a byte loop
    /// spilled the byte and the slice to the stack, 14 instructions a byte.
    /// The growth takes the `Vec` as its parts ([`grow_in_place`], #3172).
    #[inline]
    #[track_caller]
    fn push_or_end(&mut self, item: T) {
        let len = self.len();
        if len == self.capacity() {
            grow_in_place(self, 1);
        }
        // SAFETY: `grow_in_place` left room for one more, or ended the task, so
        // the slot at `len` is allocated and unused.
        unsafe {
            self.as_mut_ptr().add(len).write(item);
            self.set_len(len + 1);
        }
    }

    #[inline]
    fn split_off_placed(&mut self, at: usize) -> PlacedVec<T> {
        assert!(
            at <= self.len(),
            "`at` split index (is {at}) should be <= len"
        );
        let mut tail = empty_at(Where::of(self.as_ptr(), self.capacity()));
        tail.grow_exact(self.len() - at);
        for item in self.drain(at..) {
            tail.push_or_end(item);
        }
        tail
    }

    #[inline]
    fn is_outside(&self) -> bool {
        self.capacity() == 0
            || size_of::<T>() == 0
            || Where::of_address(self.as_ptr().cast()) == Where::Outside
    }

    /// **One copy**, as `std`'s `Vec` does: `allocator-api2`'s
    /// `extend_from_slice` clones one element at a time on stable Rust,
    /// which doubled the tasks' count (`benches/fallible`).
    #[inline]
    #[track_caller]
    fn extend_copied(&mut self, run: &[T])
    where
        T: Copy,
    {
        self.grow(run.len());
        let len = self.len();
        // SAFETY: `grow` left room for `run.len()` more, and a `Copy`
        // element has nothing to drop; a `Vec` and a run it is extended from
        // are two values, so they do not overlap.
        unsafe {
            std::ptr::copy_nonoverlapping(run.as_ptr(), self.as_mut_ptr().add(len), run.len());
            self.set_len(len + run.len());
        }
    }
}

impl<T> List<T> {
    /// The list that holds `items`.
    #[inline(always)]
    pub(crate) const fn of(items: PlacedVec<T>) -> List<T> {
        List { items }
    }

    /// Its `Vec`.
    #[inline(always)]
    fn items(&self) -> &PlacedVec<T> {
        &self.items
    }

    /// Its `Vec`, to change.
    #[inline(always)]
    fn items_mut(&mut self) -> &mut PlacedVec<T> {
        &mut self.items
    }

    /// Its `Vec`, taken out.
    #[inline(always)]
    pub(crate) fn into_items(self) -> PlacedVec<T> {
        self.items
    }

    /// A new, empty list placed at `place`: no room, its first growth there
    /// (D19).
    #[inline]
    pub fn new_in(place: impl Place) -> List<T> {
        List::of(empty_at(place.at()))
    }

    /// A new, empty list outside every block (D9: where the compiler
    /// cannot tell, a value is built outside).
    #[inline]
    pub const fn new() -> List<T> {
        List::of(PlacedVec::new_in(Address))
    }

    /// A new list with room for `room` elements, placed at `place`.
    #[inline]
    #[track_caller]
    pub fn with_capacity_in(room: usize, place: impl Place) -> List<T> {
        List::of(with_room_at(room, place))
    }

    /// A new list with room for `room` elements, outside every block.
    #[inline]
    pub fn with_capacity(room: usize) -> List<T> {
        List::with_capacity_in(room, crate::place::Outside)
    }

    /// Where the list lives, as its address answers (D19).
    #[inline]
    pub fn place(&self) -> Where {
        Where::of(self.items().as_ptr(), self.capacity())
    }

    /// How many elements it holds. The slice has the same method, but behind
    /// [`Deref`], where a program's trait of that name on its `Vec` would be
    /// found before it (#3932).
    #[inline]
    pub fn len(&self) -> usize {
        self.items().len()
    }

    /// Whether it holds none, its own for [`len`](List::len)'s reason.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.items().is_empty()
    }

    /// How many elements it has room for.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.items().capacity()
    }

    /// Room for `more` elements, the list growing as `Vec` grows, or the
    /// task ends (D6).
    #[inline]
    #[track_caller]
    pub fn reserve(&mut self, more: usize) {
        self.items_mut().grow(more);
    }

    /// Room for exactly `more` elements, or the task ends (D6).
    #[inline]
    #[track_caller]
    pub fn reserve_exact(&mut self, more: usize) {
        self.items_mut().grow_exact(more);
    }

    /// Room for `more` elements, or the block's refusal.
    #[inline]
    pub fn try_reserve(
        &mut self,
        more: usize,
    ) -> Result<(), allocator_api2::collections::TryReserveError> {
        let items = self.items_mut();
        match Where::marked(items.as_ptr()) {
            // An empty list of a marked place: the room is made there.
            Some(at) if items.capacity() - items.len() < more => {
                let mut placed = ManuallyDrop::new(ApiVec::<T, Where>::new_in(at));
                placed.try_reserve(more)?;
                // SAFETY: a marked `Vec` has no room and no elements, so it
                // holds nothing to drop; the new buffer has one owner again.
                unsafe {
                    std::ptr::write(
                        items,
                        PlacedVec::from_raw_parts_in(
                            placed.as_mut_ptr(),
                            0,
                            placed.capacity(),
                            Address,
                        ),
                    );
                }
                Ok(())
            }
            _ => items.try_reserve(more),
        }
    }

    /// Push `item`, ending the task where the block refuses (D6).
    #[inline]
    #[track_caller]
    pub fn push(&mut self, item: T) {
        self.items_mut().push_or_end(item);
    }

    /// **Push `item`, grown at the place the build tells** (D19), or the
    /// task ends (D6).
    #[inline]
    #[track_caller]
    pub fn push_in(&mut self, item: T, place: impl Place) {
        let items = self.items_mut();
        let len = items.len();
        if len == items.capacity() {
            crate::list::grow_in_place_at(items, place, 1);
        }
        // SAFETY: room for one more was left, or the task ended, so the slot
        // at `len` is allocated and unused.
        unsafe {
            items.as_mut_ptr().add(len).write(item);
            items.set_len(len + 1);
        }
    }

    /// **Room for `more`, at the place the build tells** (D19), or the task
    /// ends (D6).
    #[inline]
    #[track_caller]
    pub fn reserve_in(&mut self, more: usize, place: impl Place) {
        let items = self.items_mut();
        if items.capacity() - items.len() < more {
            crate::list::grow_in_place_at(items, place, more);
        }
    }

    /// **Put `item` at `at`, its room made at the place the build tells**
    /// (D19), or the task ends (D6).
    #[inline]
    #[track_caller]
    pub fn insert_in(&mut self, at: usize, item: T, place: impl Place) {
        self.reserve_in(1, place);
        self.items_mut().insert(at, item);
    }

    /// **`extend`, its room made at the place the build tells** (D19): as
    /// many as the items' lower bound; a growth past it asks the address,
    /// which the room made answers with the same place.
    #[inline]
    #[track_caller]
    pub fn extend_in<I: IntoIterator>(&mut self, items: I, place: impl Place)
    where
        Self: Extend<I::Item>,
    {
        let items = items.into_iter();
        self.reserve_in(items.size_hint().0, place);
        self.extend(items);
    }

    /// **[`List::extend_from_slice`], its room made at the place the build
    /// tells** (D19).
    #[inline]
    #[track_caller]
    pub fn extend_from_slice_in(&mut self, run: &[T], place: impl Place)
    where
        T: Clone,
    {
        self.reserve_in(run.len(), place);
        self.extend_from_slice(run);
    }

    /// **[`List::resize`], its room made at the place the build tells**
    /// (D19).
    #[inline]
    #[track_caller]
    pub fn resize_in(&mut self, len: usize, item: T, place: impl Place)
    where
        T: Clone,
    {
        if len > self.len() {
            self.reserve_in(len - self.len(), place);
        }
        self.resize(len, item);
    }

    /// The last element, taken out.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        self.items_mut().pop()
    }

    /// Put `item` at `at`, moving the rest one on.
    #[inline]
    #[track_caller]
    pub fn insert(&mut self, at: usize, item: T) {
        self.reserve(1);
        self.items_mut().insert(at, item);
    }

    /// Take out the element at `at`, moving the rest one back.
    #[inline]
    pub fn remove(&mut self, at: usize) -> T {
        self.items_mut().remove(at)
    }

    /// Take out the element at `at`, the last taking its place.
    #[inline]
    pub fn swap_remove(&mut self, at: usize) -> T {
        self.items_mut().swap_remove(at)
    }

    /// Keep the first `len` elements.
    #[inline]
    pub fn truncate(&mut self, len: usize) {
        self.items_mut().truncate(len);
    }

    /// Drop every element, keeping the room.
    #[inline]
    pub fn clear(&mut self) {
        self.items_mut().clear();
    }

    /// Keep the elements `keep` says yes to.
    #[inline]
    pub fn retain(&mut self, keep: impl FnMut(&T) -> bool) {
        self.items_mut().retain(keep);
    }

    /// Keep the elements `keep` says yes to, each lent to it to change.
    #[inline]
    pub fn retain_mut(&mut self, keep: impl FnMut(&mut T) -> bool) {
        self.items_mut().retain_mut(keep);
    }

    /// Drop each element `same` finds equal to the one before it.
    #[inline]
    pub fn dedup_by(&mut self, same: impl FnMut(&mut T, &mut T) -> bool) {
        self.items_mut().dedup_by(same);
    }

    /// Drop each element whose key equals the one before it.
    #[inline]
    pub fn dedup_by_key<K: PartialEq>(&mut self, key: impl FnMut(&mut T) -> K) {
        self.items_mut().dedup_by_key(key);
    }

    /// Take out the elements of `range`, as an iterator.
    #[inline]
    pub fn drain<R: RangeBounds<usize>>(&mut self, range: R) -> crate::placed::Drain<'_, T> {
        self.items_mut().drain(range)
    }

    /// Move every element of `other` to the end.
    #[inline]
    pub fn append(&mut self, other: &mut List<T>) {
        self.reserve(other.len());
        self.items_mut().append(other.items_mut());
    }

    /// The elements from `at` on, as a new list in the same place.
    #[inline]
    pub fn split_off(&mut self, at: usize) -> List<T> {
        List::of(self.items_mut().split_off_placed(at))
    }

    /// Grow or shrink to `len`, new elements made by `make`.
    #[inline]
    pub fn resize_with(&mut self, len: usize, make: impl FnMut() -> T) {
        if len > self.len() {
            self.reserve(len - self.len());
        }
        self.items_mut().resize_with(len, make);
    }

    /// Give back the room it does not use.
    #[inline]
    pub fn shrink_to_fit(&mut self) {
        self.items_mut().shrink_to_fit();
    }

    /// Its elements.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        self.items()
    }

    /// Its elements, to change.
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self.items_mut()
    }

    /// Its first element's address.
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut T {
        self.items_mut().as_mut_ptr()
    }

    /// Set the length (`Vec::set_len`).
    ///
    /// # Safety
    ///
    /// As `Vec::set_len`: `len` is at most the capacity, and the first `len`
    /// elements are initialised.
    #[inline]
    pub unsafe fn set_len(&mut self, len: usize) {
        // SAFETY: the caller's.
        unsafe { self.items_mut().set_len(len) }
    }

    /// The elements of `run`, one clone each, after one reservation: each
    /// written into the room reserved, the length set once at the end, as
    /// `std`'s `to_vec` does. A `push` each checked the room and stored the
    /// length per element, so LLVM kept the loop and a clone of a list of
    /// numbers was no `memcpy` (fannkuch-redux, #1614).
    #[inline]
    #[track_caller]
    pub fn extend_from_slice(&mut self, run: &[T])
    where
        T: Clone,
    {
        self.reserve(run.len());
        // A clone that panics leaves the ones written before it owned by the
        // list, never half-counted.
        struct SetLen<T> {
            items: *mut PlacedVec<T>,
            len: usize,
        }
        impl<T> Drop for SetLen<T> {
            #[inline]
            fn drop(&mut self) {
                // SAFETY: the slots up to `len` are written, and `items` is
                // the list borrowed for the whole call.
                unsafe { (*self.items).set_len(self.len) }
            }
        }
        let items: *mut PlacedVec<T> = self.items_mut();
        // SAFETY: `items` is the list, borrowed mutably for the call;
        // `reserve` left room for `run.len()` more past its length.
        let base = unsafe { (*items).as_mut_ptr() };
        let mut guard = SetLen {
            items,
            len: unsafe { (*items).len() },
        };
        for item in run {
            // SAFETY: `guard.len` stays below the length plus `run.len()`.
            unsafe { base.add(guard.len).write(item.clone()) };
            guard.len += 1;
        }
    }

    /// Grow or shrink to `len`, new elements clones of `item`.
    #[inline]
    #[track_caller]
    pub fn resize(&mut self, len: usize, item: T)
    where
        T: Clone,
    {
        if len > self.len() {
            self.reserve(len - self.len());
        }
        self.items_mut().resize(len, item);
    }

    /// Drop each element equal to the one before it.
    #[inline]
    pub fn dedup(&mut self)
    where
        T: PartialEq,
    {
        self.items_mut().dedup();
    }

    /// A list built from `items`, placed at `place`.
    #[inline]
    pub fn from_iter_in(items: impl IntoIterator<Item = T>, place: impl Place) -> List<T> {
        let mut list = List::new_in(place);
        // Item by item, not through `extend`: with its exact-length path in
        // every `collect`, LLVM stops inlining the chain that collects, and
        // the 1brc row (`perfgate.nika`) costs 0.4 % more instructions.
        let items = items.into_iter();
        list.reserve(items.size_hint().0);
        for item in items {
            list.push(item);
        }
        list
    }

    /// The items listed, placed at `place`: an array, not an iterator, so
    /// that `rustc` carries the list's element type into each item (a
    /// closure becomes the list's `dyn Fn`), as `list_of` does outside.
    #[inline]
    pub fn from_array_in<const N: usize>(items: [T; N], place: impl Place) -> List<T> {
        let mut list = List::with_capacity_in(N, place);
        list.extend(items);
        list
    }

    /// A copy built at `place` (`Clone` builds outside, as the map's does).
    #[inline]
    pub fn clone_in(&self, place: impl Place) -> List<T>
    where
        T: Clone,
    {
        let mut copy = List::with_capacity_in(self.len(), place);
        copy.extend_from_slice(self);
        copy
    }

    /// Whether its memory is the global allocator's: outside the running
    /// task's block (where a block list built where no task runs lives
    /// too), or no memory at all.
    #[inline]
    pub fn is_outside(&self) -> bool {
        self.items().is_outside()
    }
}

impl<T: Copy> List<T> {
    /// **Append a run of elements with one copy**, as `std`'s `Vec` does:
    /// `allocator-api2`'s `extend_from_slice` clones one element at a time on
    /// stable Rust, which doubled the tasks' count (`benches/fallible`).
    #[inline]
    #[track_caller]
    pub fn extend_copied(&mut self, run: &[T]) {
        self.items_mut().extend_copied(run);
    }
}

impl<T> Default for List<T> {
    #[inline]
    fn default() -> List<T> {
        List::new()
    }
}

impl<T> Deref for List<T> {
    type Target = [T];

    #[inline]
    fn deref(&self) -> &[T] {
        self.items()
    }
}

impl<T> DerefMut for List<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut [T] {
        self.items_mut()
    }
}

// SAFETY: each method is the held `Vec`'s own, so a list meets `Room`'s
// guarantee as `Vec` does: `proven_index::push` and `extend` append into its
// room (ADR-prover-checks-v2 D13), never past it, and never grow it.
unsafe impl<T> proven_index::Room<T> for List<T> {
    #[inline(always)]
    fn length(&self) -> usize {
        self.items().len()
    }

    #[inline(always)]
    fn room(&self) -> usize {
        self.items().capacity()
    }

    #[inline(always)]
    fn start(&mut self) -> *mut T {
        self.items_mut().as_mut_ptr()
    }

    #[inline(always)]
    unsafe fn set_length(&mut self, length: usize) {
        // SAFETY: the caller's guarantee is `set_len`'s.
        unsafe { self.items_mut().set_len(length) }
    }
}

impl<T> Borrow<[T]> for List<T> {
    #[inline]
    fn borrow(&self) -> &[T] {
        self
    }
}

impl<T> BorrowMut<[T]> for List<T> {
    #[inline]
    fn borrow_mut(&mut self) -> &mut [T] {
        self
    }
}

impl<T> AsRef<[T]> for List<T> {
    #[inline]
    fn as_ref(&self) -> &[T] {
        self
    }
}

impl<T> AsMut<[T]> for List<T> {
    #[inline]
    fn as_mut(&mut self) -> &mut [T] {
        self
    }
}

/// **A clone is built outside** (D9), as the map's is: where it goes, the
/// compiler has not followed. [`List::clone_in`] places it.
impl<T: Clone> Clone for List<T> {
    #[inline]
    fn clone(&self) -> List<T> {
        self.clone_in(crate::place::Outside)
    }
}

impl<T: Hash> Hash for List<T> {
    /// As the slice's, so a list hashes as `Vec` does and a map keyed by
    /// lists keeps its order.
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state);
    }
}

impl<T: PartialEq<U>, U> PartialEq<List<U>> for List<T> {
    #[inline]
    fn eq(&self, other: &List<U>) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<T: PartialEq<U>, U> PartialEq<[U]> for List<T> {
    #[inline]
    fn eq(&self, other: &[U]) -> bool {
        self.as_slice() == other
    }
}

impl<T: PartialEq<U>, U> PartialEq<&[U]> for List<T> {
    #[inline]
    fn eq(&self, other: &&[U]) -> bool {
        self.as_slice() == *other
    }
}

impl<T: PartialEq<U>, U, const N: usize> PartialEq<[U; N]> for List<T> {
    #[inline]
    fn eq(&self, other: &[U; N]) -> bool {
        self.as_slice() == other
    }
}

impl<T: PartialEq<U>, U, const N: usize> PartialEq<&[U; N]> for List<T> {
    #[inline]
    fn eq(&self, other: &&[U; N]) -> bool {
        self.as_slice() == *other
    }
}

impl<T: PartialEq<U>, U> PartialEq<Vec<U>> for List<T> {
    #[inline]
    fn eq(&self, other: &Vec<U>) -> bool {
        self.as_slice() == other.as_slice()
    }
}

/// A slice compared with a list, element by element, as with a `Vec`.
impl<T: PartialEq<U>, U> PartialEq<List<U>> for [T] {
    #[inline]
    fn eq(&self, other: &List<U>) -> bool {
        *self == **other
    }
}

impl<T: Eq> Eq for List<T> {}

impl<T: PartialOrd> PartialOrd for List<T> {
    #[inline]
    fn partial_cmp(&self, other: &List<T>) -> Option<std::cmp::Ordering> {
        self.as_slice().partial_cmp(other.as_slice())
    }
}

impl<T: Ord> Ord for List<T> {
    #[inline]
    fn cmp(&self, other: &List<T>) -> std::cmp::Ordering {
        self.as_slice().cmp(other.as_slice())
    }
}

impl<T: fmt::Debug> fmt::Debug for List<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_slice(), f)
    }
}

/// **`.collect()` builds outside** (D9): where the list goes, the compiler
/// has not followed; [`List::from_iter_in`] places it.
impl<T> FromIterator<T> for List<T> {
    #[inline]
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> List<T> {
        List::from_iter_in(items, crate::place::Outside)
    }
}

/// Whether a loop writing elements of `T` can become a vector loop: a scalar's
/// size and nothing to drop. Known when compiling, so for any other `T` the
/// `std` path of `extend` is not compiled at all.
const fn vectorizes<T>() -> bool {
    size_of::<T>() <= 8 && !std::mem::needs_drop::<T>()
}

/// Room for the iterator's lower bound first, as `Vec` does. **An iterator
/// that says its length exactly goes through `std`'s `Vec::extend`** where the
/// list's memory is the global allocator's: on stable Rust only `std` can
/// write the elements of an iterator of trusted length (`TrustedLen`, a
/// slice's iterator mapped) as one loop, which vectorizes. A `push` each
/// checks the room each time: 10 instructions a byte in k-nucleotide's
/// mapped byte loop, which `std`'s `extend` writes in about one (#4514).
/// Every other iterator, and a list in a block, goes element by element
/// through the list's fallible growth. The room for the exact length is made
/// first, so `std`'s `Vec` grows only for an iterator that yields more than it
/// said, as `Vec::extend` would.
///
/// **Only for elements that can vectorize** ([`vectorizes`]): the second loop
/// in every list's `extend` made the function large enough that brc's report
/// no longer had its fallible `collect` inlined as before, 54,000
/// instructions of 16.3 million.
impl<T> Extend<T> for List<T> {
    #[inline]
    #[track_caller]
    fn extend<I: IntoIterator<Item = T>>(&mut self, items: I) {
        let items = items.into_iter();
        let (lower, upper) = items.size_hint();
        self.reserve(lower);
        let vec = self.items_mut();
        if vectorizes::<T>() && upper == Some(lower) && vec.is_outside() {
            // SAFETY: `is_outside`: its memory is the global allocator's.
            unsafe { vec.with_std(|vec| vec.extend(items)) };
            return;
        }
        for item in items {
            self.push(item);
        }
    }
}

impl<'a, T: Copy + 'a> Extend<&'a T> for List<T> {
    #[inline]
    #[track_caller]
    fn extend<I: IntoIterator<Item = &'a T>>(&mut self, items: I) {
        self.extend(items.into_iter().copied());
    }
}

/// What a grammar's repetition collects into where the grammar says
/// `collect List;` (winnow-grammar 0.2, #490): a new list outside every
/// block (D9), each element through the list's fallible growth.
#[cfg(feature = "collect")]
impl<T> winnow_grammar::Collect<T> for List<T> {
    #[inline(always)]
    fn empty() -> List<T> {
        List::new()
    }
    #[inline(always)]
    fn push(&mut self, item: T) {
        List::push(self, item)
    }
    #[inline(always)]
    fn len(&self) -> usize {
        self.items().len()
    }
}

/// **A parallel walk collects into a list** as into a `Vec` (#490): the
/// `Vec` rayon builds, taken over as it is (D8), outside every block (D9).
/// **A list of views is carried into a keep's handles** element by element,
/// as `Vec`'s is (#490: a task holding a list of a struct of views).
#[cfg(feature = "tether")]
impl<'a, T: tether::Rebase<'a>> tether::Rebase<'a> for List<T> {
    type At = List<T::At>;
    fn rebase<const N: usize>(self, keeps: &tether::Keeps<'a, N>) -> List<T::At> {
        self.into_iter().map(|value| value.rebase(keeps)).collect()
    }
}

#[cfg(feature = "rayon")]
impl<T: Send> rayon::iter::FromParallelIterator<T> for List<T> {
    #[inline]
    fn from_par_iter<I: rayon::iter::IntoParallelIterator<Item = T>>(items: I) -> List<T> {
        List::from(rayon::iter::ParallelIterator::collect::<Vec<T>>(
            items.into_par_iter(),
        ))
    }
}

impl<T> IntoIterator for List<T> {
    type Item = T;
    type IntoIter = crate::placed::IntoIter<T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.into_items().into_iter()
    }
}

impl<'a, T> IntoIterator for &'a List<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.items().iter()
    }
}

impl<'a, T> IntoIterator for &'a mut List<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.items_mut().iter_mut()
    }
}

impl<T: Clone> From<&[T]> for List<T> {
    #[inline]
    fn from(run: &[T]) -> List<T> {
        List::with_capacity(run.len()).with_clones_of(run)
    }
}

impl<T, const N: usize> From<[T; N]> for List<T> {
    #[inline]
    fn from(items: [T; N]) -> List<T> {
        List::from_array(items)
    }
}

impl<T> List<T> {
    /// A list of `items`, outside every block: what `vec![a, b]` is on the
    /// block types. An inherent function and not `From::from`, so that the
    /// expected element type reaches the items (a `Kept` closure is coerced
    /// to `Kept<dyn Fn>` there, as in `vec!`).
    #[inline]
    pub fn from_array<const N: usize>(items: [T; N]) -> List<T> {
        List::from_iter_in(items, crate::place::Outside)
    }
}

impl<T: Clone> List<T> {
    /// `n` clones of `item`, outside every block (`vec![item; n]`).
    #[inline]
    pub fn from_elem(item: T, n: usize) -> List<T> {
        let mut list = List::with_capacity(n);
        list.resize(n, item);
        list
    }

    /// `n` clones of `item`, placed at `place`: one allocation of `n`.
    #[inline]
    #[track_caller]
    pub fn from_elem_in(item: T, n: usize, place: impl Place) -> List<T> {
        let mut list = List::with_capacity_in(n, place);
        list.resize(n, item);
        list
    }
}

/// **All-zero bytes are a value of the type** (#3317): what lets a list of
/// zeros be taken from the allocator's zeroed path ([`List::zeroed_in`]),
/// where a large block comes from the system already zero and nothing is
/// written, as `std`'s `vec![0; n]` does.
///
/// # Safety
///
/// An implementation vouches that a `Self` whose every byte is zero is a
/// valid value. Whole numbers, floats (`0.0`), `bool` (`false`), and arrays
/// and tuples of such are; a reference, a `NonNull` or a `Box` is not.
pub unsafe trait Zeroed {}

/// `Zeroed` for each scalar named.
macro_rules! zeroed_scalars {
    ($($scalar:ty),*) => {
        $(
            // SAFETY: every bit pattern of a whole number is one, the
            // all-zero `f32` and `f64` are `0.0`, and the zero byte is
            // `false`.
            unsafe impl Zeroed for $scalar {}
        )*
    };
}

zeroed_scalars!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, bool
);

// SAFETY: an array is its elements, each all-zero valid, and no padding.
unsafe impl<T: Zeroed, const N: usize> Zeroed for [T; N] {}

/// `Zeroed` for the tuples of each length named.
macro_rules! zeroed_tuples {
    ($(($($part:ident),+)),*) => {
        $(
            // SAFETY: a tuple is its parts, each all-zero valid; its padding
            // holds no value.
            unsafe impl<$($part: Zeroed),+> Zeroed for ($($part,)+) {}
        )*
    };
}

zeroed_tuples!(
    (A),
    (A, B),
    (A, B, C),
    (A, B, C, D),
    (A, B, C, D, E),
    (A, B, C, D, E, F),
    (A, B, C, D, E, F, G),
    (A, B, C, D, E, F, G, H)
);

/// **What [`zeroed_list!`](crate::zeroed_list) asks of each field**: that its
/// type is [`Zeroed`]. Nothing runs; the call only has to type-check.
#[doc(hidden)]
#[inline(always)]
pub fn zeroed_field<T: Zeroed>(_: &T) {}

impl<T: Zeroed> List<T> {
    /// **`n` copies of `item`, which is all zeros** (#3317), outside every
    /// block: `vec![item; n]` taken from the allocator's zeroed path, with
    /// nothing written. `item` is only its type: the caller (the emitter)
    /// hands only a value whose every part is a literal zero, so the list
    /// equals `vec![item; n]`.
    #[inline]
    pub fn zeroed(item: T, n: usize) -> List<T> {
        List::zeroed_in(item, n, crate::place::Outside)
    }

    /// The same, placed at `place`.
    #[inline]
    pub fn zeroed_in(item: T, n: usize, place: impl Place) -> List<T> {
        // SAFETY: `T: Zeroed`.
        unsafe { List::zeroed_unchecked_in(item, n, place) }
    }
}

impl<T> List<T> {
    /// **`n` all-zero elements, placed at `place`** (#3317), for a `T` the
    /// type system cannot see is [`Zeroed`]: a struct whose fields are,
    /// which [`zeroed_list!`](crate::zeroed_list) checks. One allocation of
    /// `n` through [`Allocator::allocate_zeroed`]; a refusal ends the task
    /// in [`full`], as a list's growth does.
    ///
    /// # Safety
    ///
    /// All-zero bytes are a valid `T`.
    #[doc(hidden)]
    #[inline]
    pub unsafe fn zeroed_unchecked_in(item: T, n: usize, place: impl Place) -> List<T> {
        drop(item);
        let Ok(layout) = Layout::array::<T>(n) else {
            full()
        };
        if layout.size() == 0 {
            let mut items = empty_at::<T>(place.at());
            // SAFETY: no bytes to hold (`n` is 0 or `T` has no size), so the
            // empty `Vec` has room for `n`, and the caller vouches that the
            // all-zero `T` is valid.
            unsafe { items.set_len(n) };
            return List::of(items);
        }
        let Ok(memory) = place.allocate_zeroed(layout) else {
            full()
        };
        // SAFETY: `place` allocated `memory` for exactly `n` elements of `T`
        // (`layout`), every byte zero, which the caller vouches is a valid
        // `T`; the `Vec` frees it by its address.
        List::of(unsafe {
            PlacedVec::from_raw_parts_in(memory.cast::<T>().as_ptr(), n, n, Address)
        })
    }
}

/// **`n` copies of an all-zero struct literal** (#3317): the emitter's form of
/// `vec![Slot { w0: 0, … }; n]`. The pattern names every field of the
/// struct (with no `..`, so rustc refuses one left out) and asks each to be
/// [`Zeroed`]; then all-zero bytes are the struct, and the list is taken
/// from the allocator's zeroed path. Not for generic structs: the type is a
/// bare name.
#[macro_export]
#[doc(hidden)]
macro_rules! zeroed_list {
    ($item:expr, $n:expr, $place:expr, $ty:ident { $($field:ident),* $(,)? }) => {{
        let item: $ty = $item;
        let _every_field_zeroed = |whole: &$ty| {
            let $ty { $($field),* } = whole;
            $($crate::zeroed_field($field);)*
        };
        // SAFETY: the pattern above names every field of `$ty` and each is
        // `Zeroed`, so all-zero bytes are a `$ty`.
        unsafe { $crate::List::zeroed_unchecked_in(item, $n, $place) }
    }};
}

impl<T: Clone> List<T> {
    /// This list with clones of `run` after its elements.
    #[inline]
    fn with_clones_of(mut self, run: &[T]) -> List<T> {
        self.extend_from_slice(run);
        self
    }
}

/// **Memory a C function hands the caller, as a list** (ADR-c-boundary-v2
/// D16; a platform primitive, ADR-platform-layer-v1): the same memory, no
/// copy, in a place of the declaration's own that the emitter writes. The
/// list is never dropped as it is, nor grown through its address: the
/// emitter's owner of it grows it through that place and gives it back with
/// the declaration's release.
impl<T> List<T> {
    /// The list of `len` elements at `ptr`, with room for `capacity`.
    ///
    /// # Safety
    ///
    /// `ptr` is non-null and holds `capacity` elements' memory, the first
    /// `len` initialised; the list is freed and grown only through the place
    /// that memory is from.
    #[inline]
    pub unsafe fn from_raw_parts(ptr: *mut T, len: usize, capacity: usize) -> List<T> {
        // SAFETY: the caller's.
        List::of(unsafe { PlacedVec::from_raw_parts_in(ptr, len, capacity, Address) })
    }
}

/// **A Rust `Vec` is taken over as it is** (D8), outside every block: the
/// same memory, no copy.
impl<T> From<Vec<T>> for List<T> {
    #[inline]
    fn from(vec: Vec<T>) -> List<T> {
        let mut vec = ManuallyDrop::new(vec);
        let (ptr, len, room) = (vec.as_mut_ptr(), vec.len(), vec.capacity());
        // SAFETY: `std`'s `Vec` allocated `ptr` with its global allocator
        // for `room` elements (or not at all, for no room or a size of
        // nothing, which `allocator-api2`'s `Vec` treats alike);
        // `crate::place::Outside` frees with that same allocator, and the `Vec` is
        // never dropped.
        List::of(unsafe { PlacedVec::from_raw_parts_in(ptr, len, room, Address) })
    }
}

/// **Toward Rust a list crosses as it is** (D8) where its memory is the
/// global allocator's; one in the running task's block is moved out into a
/// new `Vec`, which D9 lets the emitter never ask for.
impl<T> From<List<T>> for Vec<T> {
    #[inline]
    fn from(list: List<T>) -> Vec<T> {
        let outside = list.is_outside();
        let (ptr, len, room, place) = list.into_items().into_raw_parts_with_alloc();
        if outside {
            if room == 0 {
                // No memory: an empty list's mark is no `std` pointer.
                return Vec::new();
            }
            // SAFETY: the memory is the global allocator's, for `room`
            // elements (or none), which `std`'s `Vec` frees with the same
            // allocator.
            return unsafe { Vec::from_raw_parts(ptr, len, room) };
        }
        let mut vec = Vec::with_capacity(len);
        // SAFETY: `vec` has room for `len`; the elements are moved, not
        // copied: the block's list is put back with no length, so it frees
        // only its memory.
        unsafe {
            std::ptr::copy_nonoverlapping(ptr, vec.as_mut_ptr(), len);
            vec.set_len(len);
            drop(PlacedVec::from_raw_parts_in(ptr, 0, room, place));
        }
        vec
    }
}

/// **A list of exactly `N` is an array**, as a `Vec` of `N` is (#490: a C
/// library's fixed array field read back from a list); a list of another
/// length is handed back as the error.
impl<T, const N: usize> TryFrom<List<T>> for [T; N] {
    type Error = List<T>;
    fn try_from(list: List<T>) -> Result<[T; N], List<T>> {
        <[T; N]>::try_from(Vec::from(list)).map_err(List::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Block, enter};
    use std::hash::BuildHasher;

    #[test]
    fn collect_builds_outside_and_a_clone_too() {
        let block = Block::default();
        let _in = enter(&block);
        let xs: List<u32> = (0..100).collect();
        assert_eq!(xs.place(), Where::Outside);
        let mut placed = List::from_iter_in(0..100u32, crate::place::Block);
        assert!(!placed.is_outside());
        let copy = placed.clone();
        assert!(copy.is_outside() && copy == xs && placed == xs);
        placed.retain(|x| x % 2 == 0);
        placed.insert(0, 7);
        assert_eq!(placed[..3], [7, 0, 2]);
        let tail = placed.split_off(49);
        assert_eq!((placed.len(), tail.as_slice()), (49, &[96, 98][..]));
        assert!(!tail.is_outside());
    }

    #[test]
    fn a_proved_append_writes_into_the_room_in_a_block_and_outside() {
        let block = Block::default();
        let _in = enter(&block);
        for place in [Where::Outside, Where::Block] {
            let mut xs: List<u8> = List::with_capacity_in(6, place);
            // SAFETY: 0 + 1 <= 6, 1 + 4 <= 6, 5 + 1 <= 6.
            unsafe {
                proven_index::push(&mut xs, 1);
                proven_index::extend(&mut xs, &[2, 3, 4, 5]);
                proven_index::push(&mut xs, 6);
            }
            assert_eq!(xs.as_slice(), &[1, 2, 3, 4, 5, 6]);
            assert_eq!(xs.place(), place);
        }
    }

    #[test]
    fn a_list_hashes_compares_and_prints_as_a_vec() {
        let vec = vec![3_i64, 1, 2];
        let list = List::from(vec.clone());
        let hasher = std::collections::hash_map::RandomState::new();
        assert_eq!(hasher.hash_one(&vec), hasher.hash_one(&list));
        assert_eq!(format!("{list:?}"), format!("{vec:?}"));
        let four = List::from(vec![4]);
        assert!(list == vec && list == [3, 1, 2] && list < four);
        let mut sorted = list.clone();
        sorted.sort();
        assert_eq!(sorted, [1, 2, 3]);
        assert_eq!((&list).into_iter().sum::<i64>(), 6);
        assert_eq!(list.into_iter().rev().collect::<List<_>>(), [2, 1, 3]);
    }

    #[test]
    fn toward_rust_a_list_outside_crosses_as_it_is() {
        let vec: Vec<String> = vec!["a".into(), "b".into()];
        let at = vec.as_ptr();
        let list = List::from(vec);
        let back: Vec<String> = list.into();
        assert_eq!(back.as_ptr(), at);
        assert_eq!(back, ["a", "b"]);
        // Built in the block where no task runs, it lives outside.
        let mut outside = List::new_in(crate::place::Block);
        outside.push(1_u8);
        assert!(outside.is_outside());
        let at = outside.as_ptr();
        let crossed = Vec::from(outside);
        assert_eq!(crossed.as_ptr(), at);
    }

    #[test]
    fn toward_rust_a_list_in_the_block_is_moved_out() {
        let block = Block::default();
        let _in = enter(&block);
        let mut list = List::new_in(crate::place::Block);
        list.extend(["x".to_string(), "y".to_string()]);
        assert!(!list.is_outside());
        let vec: Vec<String> = list.into();
        assert!(!block.ours(vec.as_ptr().cast_mut().cast()));
        assert_eq!(vec, ["x", "y"]);
        let empty: Vec<u8> = List::new_in(crate::place::Block).into();
        assert!(empty.is_empty());
    }
}
