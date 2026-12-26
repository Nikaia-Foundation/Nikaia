//! **The growable buffer under [`List`](crate::List) and
//! [`Text`](crate::Text)** (#3821): `len` first, then the pointer and the
//! capacity, `#[repr(C)]`, with [`Address`] as its allocator, a type of no
//! size. Growth and freeing stay [`Address`]'s, which asks the address where
//! the memory is ([`Where`](crate::Where), ADR-327 D19).
//!
//! **Why not `allocator-api2`'s `Vec`**: rustc lays a `Vec` with an allocator
//! of no size out as `[ptr, cap, len]`. In a loop that appends characters and
//! strings to a text it was handed (`push` and `push_str` in one loop, an
//! escaper), LLVM then reloaded `len` and `cap` from memory on every character:
//! 26 instructions a character against 22 with `len` first, +8.8 % on the
//! escape loop (#3821). The field order decides it, so it is fixed here.
//!
//! **What is rare goes through `allocator-api2`'s `Vec`**: a growth, `retain`,
//! `dedup`, `resize` and their kind rebuild that `Vec` from the parts
//! ([`PlacedVec::with_api`]), let it do the work, and write its parts back, on
//! an unwind too, so the code that decides room and order is one crate's. Only
//! what a loop calls per element (`push`, `pop`, the slice) is written here.

use crate::Address;
use allocator_api2::alloc::{Allocator, Layout};
use allocator_api2::vec::Vec as ApiVec;
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ops::{Bound, Deref, DerefMut, RangeBounds};
use std::ptr::{self, NonNull};

/// **A growable buffer of `T`, its length first** (#3821), its memory
/// [`Address`]'s.
#[repr(C)]
pub(crate) struct PlacedVec<T> {
    len: usize,
    ptr: NonNull<T>,
    cap: usize,
    owns: PhantomData<T>,
}

// Three words of the target: 24 bytes on a 64-bit one, 12 on wasm32.
const _: () = assert!(size_of::<PlacedVec<u8>>() == 3 * size_of::<usize>());
const _: () = assert!(std::mem::offset_of!(PlacedVec<u8>, len) == 0);

// SAFETY: it owns its elements, as `Vec` does; `Address` holds nothing.
unsafe impl<T: Send> Send for PlacedVec<T> {}
// SAFETY: as `Vec`'s.
unsafe impl<T: Sync> Sync for PlacedVec<T> {}

impl<T> PlacedVec<T> {
    /// An empty buffer with no room.
    #[inline(always)]
    pub(crate) const fn new_in(_: Address) -> PlacedVec<T> {
        PlacedVec {
            len: 0,
            ptr: NonNull::dangling(),
            cap: 0,
            owns: PhantomData,
        }
    }

    /// The buffer of `ptr`, `len` and `capacity`.
    ///
    /// # Safety
    ///
    /// As `Vec::from_raw_parts_in`: `ptr` is non-null, and where `capacity`
    /// is not 0 and `T` has a size, it is `capacity` elements' memory of
    /// [`Address`]; the first `len` are initialised.
    #[inline(always)]
    pub(crate) const unsafe fn from_raw_parts_in(
        ptr: *mut T,
        len: usize,
        capacity: usize,
        _: Address,
    ) -> PlacedVec<T> {
        PlacedVec {
            len,
            // SAFETY: the caller's.
            ptr: unsafe { NonNull::new_unchecked(ptr) },
            cap: capacity,
            owns: PhantomData,
        }
    }

    /// Its parts, handed over: the caller owns them.
    #[inline(always)]
    pub(crate) fn into_raw_parts_with_alloc(self) -> (*mut T, usize, usize, Address) {
        let this = ManuallyDrop::new(self);
        (this.ptr.as_ptr(), this.len, this.capacity(), Address)
    }

    /// How many elements it holds.
    #[inline(always)]
    pub(crate) const fn len(&self) -> usize {
        self.len
    }

    /// How many elements it has room for; as many as fit an address for a
    /// `T` of no size, as `Vec` answers.
    #[inline(always)]
    pub(crate) const fn capacity(&self) -> usize {
        if size_of::<T>() == 0 {
            usize::MAX
        } else {
            self.cap
        }
    }

    /// Its first element's address.
    #[inline(always)]
    pub(crate) const fn as_ptr(&self) -> *const T {
        self.ptr.as_ptr()
    }

    /// Its first element's address, to write through.
    #[inline(always)]
    pub(crate) const fn as_mut_ptr(&mut self) -> *mut T {
        self.ptr.as_ptr()
    }

    /// Set the length.
    ///
    /// # Safety
    ///
    /// As `Vec::set_len`.
    #[inline(always)]
    pub(crate) unsafe fn set_len(&mut self, len: usize) {
        self.len = len;
    }

    /// **The work of `std`'s `Vec` on these parts**, for what only it does
    /// on stable Rust: its `extend` of an iterator of trusted length
    /// (`TrustedLen`) writes the elements as one loop, where a `push` each
    /// checks the room each time (#4514). The `Vec` is rebuilt from the parts,
    /// never dropped, and its parts are written back when `work` returns or
    /// unwinds, as [`PlacedVec::with_api`] does.
    ///
    /// # Safety
    ///
    /// The memory is the global allocator's ([`PlacedVec::is_outside`]), so
    /// `std`'s `Vec` may grow and free it.
    #[inline(always)]
    pub(crate) unsafe fn with_std<R>(&mut self, work: impl FnOnce(&mut Vec<T>) -> R) -> R {
        struct Back<'v, T> {
            to: &'v mut PlacedVec<T>,
            vec: ManuallyDrop<Vec<T>>,
        }
        impl<T> Drop for Back<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.to.len = self.vec.len();
                // SAFETY: a `Vec`'s pointer is never null.
                self.to.ptr = unsafe { NonNull::new_unchecked(self.vec.as_mut_ptr()) };
                self.to.cap = self.vec.capacity();
            }
        }
        // SAFETY: the parts of this live buffer, whose memory is the global
        // allocator's (the caller's), laid out as an array of `cap` as a
        // `Vec`'s.
        let vec = ManuallyDrop::new(unsafe {
            Vec::from_raw_parts(self.ptr.as_ptr(), self.len, self.cap)
        });
        let mut back = Back { to: self, vec };
        work(&mut back.vec)
    }

    /// **The work of `allocator-api2`'s `Vec` on these parts**: the `Vec` is
    /// rebuilt from them, never dropped, and its parts are written back when
    /// `work` returns or unwinds, so this buffer stays their one owner.
    #[inline(always)]
    fn with_api<R>(&mut self, work: impl FnOnce(&mut ApiVec<T, Address>) -> R) -> R {
        struct Back<'v, T> {
            to: &'v mut PlacedVec<T>,
            api: ManuallyDrop<ApiVec<T, Address>>,
        }
        impl<T> Drop for Back<'_, T> {
            #[inline(always)]
            fn drop(&mut self) {
                self.to.len = self.api.len();
                // SAFETY: a `Vec`'s pointer is never null.
                self.to.ptr = unsafe { NonNull::new_unchecked(self.api.as_mut_ptr()) };
                self.to.cap = self.api.capacity();
            }
        }
        // SAFETY: the parts of this live buffer, whose memory is `Address`'s.
        let api = ManuallyDrop::new(unsafe {
            ApiVec::from_raw_parts_in(self.ptr.as_ptr(), self.len, self.cap, Address)
        });
        let mut back = Back { to: self, api };
        work(&mut back.api)
    }

    /// Room for `more`, or the allocator's refusal.
    #[inline(always)]
    pub(crate) fn try_reserve(
        &mut self,
        more: usize,
    ) -> Result<(), allocator_api2::collections::TryReserveError> {
        self.with_api(|v| v.try_reserve(more))
    }

    /// Room for exactly `more`, or the allocator's refusal.
    #[inline(always)]
    pub(crate) fn try_reserve_exact(
        &mut self,
        more: usize,
    ) -> Result<(), allocator_api2::collections::TryReserveError> {
        self.with_api(|v| v.try_reserve_exact(more))
    }

    /// Give back the room it does not use.
    #[inline]
    pub(crate) fn shrink_to_fit(&mut self) {
        self.with_api(|v| v.shrink_to_fit())
    }

    /// The last element, taken out.
    #[inline]
    pub(crate) fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            None
        } else {
            self.len -= 1;
            // SAFETY: the element at the old last place is initialised, and
            // no longer counted.
            Some(unsafe { self.ptr.as_ptr().add(self.len).read() })
        }
    }

    /// Put `item` at `at`, moving the rest one on; the room is the caller's
    /// (`List::insert` reserves it), else it grows here.
    #[inline]
    #[track_caller]
    pub(crate) fn insert(&mut self, at: usize, item: T) {
        let len = self.len;
        assert!(
            at <= len,
            "insertion index (is {at}) should be <= len (is {len})"
        );
        if len == self.capacity() {
            crate::list::grow_in_place(self, 1);
        }
        // SAFETY: room for one more past `len`, and `at <= len`.
        unsafe {
            let p = self.ptr.as_ptr().add(at);
            if at < len {
                ptr::copy(p, p.add(1), len - at);
            }
            p.write(item);
            self.len = len + 1;
        }
    }

    /// Take out the element at `at`, moving the rest one back.
    #[inline]
    #[track_caller]
    pub(crate) fn remove(&mut self, at: usize) -> T {
        let len = self.len;
        assert!(
            at < len,
            "removal index (is {at}) should be < len (is {len})"
        );
        // SAFETY: `at < len`, so it is initialised; the rest moves over it.
        unsafe {
            let p = self.ptr.as_ptr().add(at);
            let item = p.read();
            ptr::copy(p.add(1), p, len - at - 1);
            self.len = len - 1;
            item
        }
    }

    /// Take out the element at `at`, the last taking its place.
    #[inline]
    #[track_caller]
    pub(crate) fn swap_remove(&mut self, at: usize) -> T {
        let len = self.len;
        assert!(
            at < len,
            "swap_remove index (is {at}) should be < len (is {len})"
        );
        // SAFETY: `at < len`; the last moves into its place.
        unsafe {
            let base = self.ptr.as_ptr();
            let item = base.add(at).read();
            ptr::copy(base.add(len - 1), base.add(at), 1);
            self.len = len - 1;
            item
        }
    }

    /// Keep the first `len` elements.
    #[inline]
    pub(crate) fn truncate(&mut self, len: usize) {
        if len < self.len {
            let tail = self.len - len;
            // The length first: a drop that panics leaves no element counted
            // twice.
            self.len = len;
            // SAFETY: the `tail` elements after `len` are initialised and no
            // longer counted.
            unsafe {
                ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                    self.ptr.as_ptr().add(len),
                    tail,
                ))
            }
        }
    }

    /// Drop every element, keeping the room.
    #[inline]
    pub(crate) fn clear(&mut self) {
        self.truncate(0)
    }

    /// Keep the elements `keep` says yes to.
    #[inline]
    pub(crate) fn retain(&mut self, keep: impl FnMut(&T) -> bool) {
        self.with_api(|v| v.retain(keep))
    }

    /// Keep the elements `keep` says yes to, each lent to change.
    #[inline]
    pub(crate) fn retain_mut(&mut self, keep: impl FnMut(&mut T) -> bool) {
        self.with_api(|v| v.retain_mut(keep))
    }

    /// Drop each element `same` finds equal to the one before it.
    #[inline]
    pub(crate) fn dedup_by(&mut self, same: impl FnMut(&mut T, &mut T) -> bool) {
        self.with_api(|v| v.dedup_by(same))
    }

    /// Drop each element whose key equals the one before it.
    #[inline]
    pub(crate) fn dedup_by_key<K: PartialEq>(&mut self, key: impl FnMut(&mut T) -> K) {
        self.with_api(|v| v.dedup_by_key(key))
    }

    /// Drop each element equal to the one before it.
    #[inline]
    pub(crate) fn dedup(&mut self)
    where
        T: PartialEq,
    {
        self.with_api(|v| v.dedup())
    }

    /// Grow or shrink to `len`, new elements made by `make`; the room is the
    /// caller's.
    #[inline]
    pub(crate) fn resize_with(&mut self, len: usize, make: impl FnMut() -> T) {
        self.with_api(|v| v.resize_with(len, make))
    }

    /// Grow or shrink to `len`, new elements clones of `item`; the room is
    /// the caller's.
    #[inline]
    pub(crate) fn resize(&mut self, len: usize, item: T)
    where
        T: Clone,
    {
        self.with_api(|v| v.resize(len, item))
    }

    /// Move every element of `other` to the end; the room is the caller's.
    #[inline]
    pub(crate) fn append(&mut self, other: &mut PlacedVec<T>) {
        let more = other.len;
        if self.capacity() - self.len < more {
            crate::list::grow_in_place(self, more);
        }
        // SAFETY: room for `more` past `len`; two buffers do not overlap, and
        // `other` no longer counts what moved.
        unsafe {
            ptr::copy_nonoverlapping(other.as_ptr(), self.as_mut_ptr().add(self.len), more);
            other.len = 0;
            self.len += more;
        }
    }

    /// **Take out the elements of `range`**, as an iterator; what it does
    /// not hand out is dropped with it, and the rest moves back then, as
    /// `Vec::drain` does.
    #[inline]
    #[track_caller]
    pub(crate) fn drain<R: RangeBounds<usize>>(&mut self, range: R) -> Drain<'_, T> {
        let len = self.len;
        let start = match range.start_bound() {
            Bound::Included(&n) => n,
            Bound::Excluded(&n) => n.checked_add(1).expect("range start overflows"),
            Bound::Unbounded => 0,
        };
        let end = match range.end_bound() {
            Bound::Included(&n) => n.checked_add(1).expect("range end overflows"),
            Bound::Excluded(&n) => n,
            Bound::Unbounded => len,
        };
        assert!(
            start <= end,
            "slice index starts at {start} but ends at {end}"
        );
        assert!(
            end <= len,
            "range end index {end} out of range for slice of length {len}"
        );
        // Until the drain ends, only the elements before `start` are counted:
        // a drain forgotten leaks the rest, never frees it twice.
        self.len = start;
        Drain {
            vec: NonNull::from(&mut *self),
            next: start,
            end,
            tail: end,
            tail_len: len - end,
            lent: PhantomData,
        }
    }
}

impl<T> Drop for PlacedVec<T> {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: the first `len` elements are initialised and owned.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.ptr.as_ptr(), self.len));
        }
        if self.cap != 0 && size_of::<T>() != 0 {
            // SAFETY: `cap` elements' memory of `Address`, as `Vec` frees it.
            unsafe { free(self.ptr.cast(), size_of::<T>() * self.cap, align_of::<T>()) }
        }
    }
}

/// **[`Address`]'s free, out of line**, as `Vec`'s drop calls it: inlined,
/// it called [`Where`](crate::Where)'s free with the place as a value to
/// compare, one instruction more a text (#3821's small texts).
///
/// # Safety
///
/// As `Allocator::deallocate` of the layout of `size` and `align`, and
/// `size` is not 0: told to the global free, which else checks it again (two
/// instructions a text). The size and alignment come apart, in the global
/// free's order, so a free sent there moves no register (#4060: a `Layout`
/// came as alignment and size, three moves a free).
#[inline(never)]
unsafe fn free(ptr: NonNull<u8>, size: usize, align: usize) {
    // SAFETY: the caller's.
    unsafe {
        std::hint::assert_unchecked(size != 0);
        Address.deallocate(ptr, Layout::from_size_align_unchecked(size, align))
    }
}

impl<T> Deref for PlacedVec<T> {
    type Target = [T];

    #[inline(always)]
    fn deref(&self) -> &[T] {
        // SAFETY: the first `len` elements are initialised.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl<T> DerefMut for PlacedVec<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut [T] {
        // SAFETY: as `deref`, borrowed mutably.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

/// **[`PlacedVec::drain`]'s iterator**.
pub struct Drain<'v, T> {
    vec: NonNull<PlacedVec<T>>,
    /// The next element handed out from the front.
    next: usize,
    /// One past the last element handed out from the back.
    end: usize,
    /// Where the elements after the range start.
    tail: usize,
    tail_len: usize,
    lent: PhantomData<&'v mut PlacedVec<T>>,
}

// SAFETY: as `Vec`'s `Drain`.
unsafe impl<T: Send> Send for Drain<'_, T> {}
// SAFETY: as `Vec`'s `Drain`.
unsafe impl<T: Sync> Sync for Drain<'_, T> {}

impl<T> Drain<'_, T> {
    #[inline(always)]
    fn base(&self) -> *mut T {
        // SAFETY: the buffer is borrowed for the drain's life.
        unsafe { (*self.vec.as_ptr()).ptr.as_ptr() }
    }
}

impl<T> Iterator for Drain<'_, T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<T> {
        if self.next == self.end {
            return None;
        }
        // SAFETY: `next` lies in the range, initialised and not handed out.
        let item = unsafe { self.base().add(self.next).read() };
        self.next += 1;
        Some(item)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end - self.next;
        (n, Some(n))
    }
}

impl<T> DoubleEndedIterator for Drain<'_, T> {
    #[inline]
    fn next_back(&mut self) -> Option<T> {
        if self.next == self.end {
            return None;
        }
        self.end -= 1;
        // SAFETY: as in `next`.
        Some(unsafe { self.base().add(self.end).read() })
    }
}

impl<T> ExactSizeIterator for Drain<'_, T> {}

impl<T> FusedIterator for Drain<'_, T> {}

impl<T> Drop for Drain<'_, T> {
    fn drop(&mut self) {
        /// Moves the tail back on every way out, a panicking drop too.
        struct Tail<'d, 'v, T>(&'d mut Drain<'v, T>);
        impl<T> Drop for Tail<'_, '_, T> {
            fn drop(&mut self) {
                let drain = &mut *self.0;
                // SAFETY: the buffer is borrowed for the drain's life; its
                // length is the range's start, and the tail lies past it.
                unsafe {
                    let vec = &mut *drain.vec.as_ptr();
                    let start = vec.len;
                    if drain.tail_len > 0 && drain.tail != start {
                        let base = vec.ptr.as_ptr();
                        ptr::copy(base.add(drain.tail), base.add(start), drain.tail_len);
                    }
                    vec.len = start + drain.tail_len;
                }
            }
        }
        let rest = (self.next, self.end - self.next);
        self.next = self.end;
        let guard = Tail(self);
        // SAFETY: the elements not handed out are initialised and owned by
        // the drain.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                guard.0.base().add(rest.0),
                rest.1,
            ));
        }
    }
}

/// **A [`PlacedVec`] handed out element by element**, as `Vec`'s
/// `IntoIter`.
pub struct IntoIter<T> {
    /// The buffer, its length 0: it only frees the memory when dropped.
    buffer: PlacedVec<T>,
    next: usize,
    end: usize,
}

impl<T> IntoIterator for PlacedVec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    #[inline]
    fn into_iter(mut self) -> IntoIter<T> {
        let end = self.len;
        self.len = 0;
        IntoIter {
            buffer: self,
            next: 0,
            end,
        }
    }
}

impl<T> IntoIter<T> {
    /// The elements not handed out yet.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: `next..end` are initialised and owned.
        unsafe {
            std::slice::from_raw_parts(self.buffer.as_ptr().add(self.next), self.end - self.next)
        }
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<T> {
        if self.next == self.end {
            return None;
        }
        // SAFETY: `next` is initialised and not handed out.
        let item = unsafe { self.buffer.as_ptr().add(self.next).read() };
        self.next += 1;
        Some(item)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end - self.next;
        (n, Some(n))
    }
}

impl<T> DoubleEndedIterator for IntoIter<T> {
    #[inline]
    fn next_back(&mut self) -> Option<T> {
        if self.next == self.end {
            return None;
        }
        self.end -= 1;
        // SAFETY: as in `next`.
        Some(unsafe { self.buffer.as_ptr().add(self.end).read() })
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {}

impl<T> FusedIterator for IntoIter<T> {}

impl<T: Clone> Clone for IntoIter<T> {
    fn clone(&self) -> IntoIter<T> {
        let mut buffer = crate::list::with_room_at(self.end - self.next, crate::place::Outside);
        for item in self.as_slice() {
            crate::list::Grow::push_or_end(&mut buffer, item.clone());
        }
        buffer.into_iter()
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for IntoIter<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("IntoIter").field(&self.as_slice()).finish()
    }
}

impl<T> Drop for IntoIter<T> {
    fn drop(&mut self) {
        let (next, n) = (self.next, self.end - self.next);
        self.next = self.end;
        // SAFETY: the elements not handed out are initialised and owned; the
        // buffer, of length 0, frees the memory after, an unwind too.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                self.buffer.as_mut_ptr().add(next),
                n,
            ))
        }
    }
}
