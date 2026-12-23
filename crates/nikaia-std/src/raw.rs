//! **Pointers into raw memory** ([ADR-pointers-v1](../../../docs/specification/adr/adr-pointers-v1.md)).
//!
//! `raw::Pointer[T]` and `raw::PointerMut[T]` are Rust's `NonNull<T>`, so
//! `raw::Pointer[T]?` is `Option<NonNull<T>>`, one machine word (D1). Every
//! operation on one is written inside the program's `unsafe` block, and the
//! emitter writes it there (ADR-218 D5): nothing here dereferences an address,
//! which is why this file needs no `unsafe` of its own.
//!
//! What is here is the arithmetic of `raw::alloc` and `raw::free` (D7): Rust's
//! allocator wants the size and alignment back at the free, and `raw::free(p)`
//! is given only the address, as C's `free` is. So the room starts with a
//! header of two words, the size and the alignment of the whole block, right
//! before the first value; [`room`] says how large that is.

use std::alloc::Layout;
use std::ptr::NonNull;

/// What reads through a pointer (D1).
pub type Pointer<T> = NonNull<T>;

/// What reads and writes through a pointer (D1).
pub type PointerMut<T> = NonNull<T>;

/// The header before the first value: at least two words, and a multiple of
/// the alignment so the values after it stay aligned.
pub fn header(align: usize) -> usize {
    align.max(2 * std::mem::size_of::<usize>())
}

/// The block for `count` values of `T` and the offset of the first one, or
/// `None` where the count is negative or the size does not fit an address.
pub fn room<T>(count: i64) -> Option<(Layout, usize)> {
    let count = usize::try_from(count).ok()?;
    let values = Layout::array::<T>(count).ok()?;
    let offset = header(values.align());
    let layout = Layout::from_size_align(values.size().checked_add(offset)?, offset).ok()?;
    Some((layout, offset))
}

/// **The places raw memory is made in** (D18, ADR-327 D19): types of no
/// size, handed to `raw::alloc_in[T, P]` as a type, so nothing of the place
/// is kept in a value or read while the program runs.
pub use task_block::place::{Block, Outside, Turn};

/// **A place `raw::alloc_in` takes** (D18): [`Outside`], [`Block`] or
/// [`Turn`], and no other; the address's answer is not one.
pub trait Place: task_block::Place + Default {}

impl Place for Outside {}
impl Place for Block {}
impl Place for Turn {}

/// What `raw::alloc_in[T, P](count)` asks the allocator for: the block, and
/// where the first value stands in it. The emitter allocates it inside the
/// program's `unsafe` and writes the header.
pub struct Room<T, P = Outside> {
    layout: Option<(Layout, usize)>,
    of: std::marker::PhantomData<(T, P)>,
}

impl<T, P: Place> Room<T, P> {
    /// The block and the offset of the first value, or `None` where it
    /// cannot be had.
    pub fn layout(&self) -> Option<(Layout, usize)> {
        self.layout
    }

    /// The block of `layout` in the place `P`, null where none is left; a
    /// full task block ends its task (D18, `task_block::raw_alloc`).
    #[inline(always)]
    pub fn allocate(&self, layout: Layout) -> *mut u8 {
        task_block::raw_alloc(P::default(), layout)
    }

    /// The pointer to the first value, `first` the address the emitter
    /// computed in the block it was handed.
    pub fn at(self, first: *mut u8) -> NonNull<T> {
        NonNull::new(first.cast::<T>()).expect("an address inside an allocated block")
    }
}

/// `raw::alloc[T](count)`: the room the emitter allocates (D7), outside
/// every block, `raw::alloc_in[T, raw::Outside]` (D18).
pub fn alloc<T>(count: i64) -> Room<T, Outside> {
    alloc_in::<T, Outside>(count)
}

/// `raw::alloc_in[T, P](count)`: the room the emitter allocates in the
/// place `P` (D18).
pub fn alloc_in<T, P: Place>(count: i64) -> Room<T, P> {
    Room {
        layout: room::<T>(count),
        of: std::marker::PhantomData,
    }
}

/// `raw::free(p)`: the address the emitter reads the header before and gives
/// the block back from (D7), by the address, whatever the place it was made
/// in (D18, `task_block::raw_free`).
pub fn free<T>(p: NonNull<T>) -> *mut u8 {
    p.as_ptr().cast::<u8>()
}

/// `raw::address(place)`: the address of a place, read through (D2). The
/// borrow ends at once; what holds the pointer valid is the checker's (D4).
pub fn address<T>(place: &T) -> NonNull<T> {
    NonNull::from(place)
}

/// `raw::address_mut(place)`: the address of a place the function may
/// change, read and written through (D2, D3).
pub fn address_mut<T>(place: &mut T) -> NonNull<T> {
    NonNull::from(place)
}

/// `raw::address(xs[i])` of an element of a `Vec` or an `Array`: the address
/// of the run moved to element `at` (D2), so that the pointer carries the
/// provenance of the whole run and `p.offset(n)` reaches its other elements
/// (D11: a borrow of the one element would end at it). `at` is checked as
/// `xs[i]` is.
#[track_caller]
pub fn element_address<T>(run: &[T], at: usize) -> NonNull<T> {
    let _ = &run[at];
    let first = NonNull::from(run).cast::<T>();
    NonNull::new(first.as_ptr().wrapping_add(at)).unwrap_or(first)
}

/// `raw::address_mut(xs[i])` of an element of a `Vec` or an `Array`, read
/// and written through, with the provenance of the whole run (D2, D3, D11).
#[track_caller]
pub fn element_address_mut<T>(run: &mut [T], at: usize) -> NonNull<T> {
    let _ = &mut run[at];
    let first = NonNull::from(run).cast::<T>();
    NonNull::new(first.as_ptr().wrapping_add(at)).unwrap_or(first)
}

/// `raw::from_address[T](a)`: the pointer at an integer address, `None` for
/// `0` (D2). Its provenance is the one `to_address` exposed, as C's is.
pub fn from_address<T>(a: u64) -> Option<NonNull<T>> {
    NonNull::new(std::ptr::with_exposed_provenance_mut::<T>(
        usize::try_from(a).ok()?,
    ))
}

/// `p.to_address()`: the address as an integer (D2), its provenance exposed
/// so that `raw::from_address` may make a pointer of it again.
pub trait Address {
    /// The address, as a `u64`.
    fn to_address(self) -> u64;
}

impl<T> Address for NonNull<T> {
    fn to_address(self) -> u64 {
        self.as_ptr().expose_provenance() as u64
    }
}

/// `raw::size_of[T]()`: the bytes one `T` takes in raw memory, the step of
/// `p.offset(1)` (D16). Rust's `size_of`, as a whole number of the program.
#[inline(always)]
pub const fn size_of<T>() -> i64 {
    std::mem::size_of::<T>() as i64
}

/// `raw::align_of[T]()`: the alignment `raw::alloc[T]` gives (D16).
#[inline(always)]
pub const fn align_of<T>() -> i64 {
    std::mem::align_of::<T>() as i64
}

/// `raw::static_bytes(b, n)`: `n` bytes aligned to 16 (D17). The emitter
/// lays one down per call site as a block's own `static`, so the run lives as
/// long as the program and is never written through.
#[repr(align(16))]
pub struct Run<const N: usize>(pub [u8; N]);

impl<const N: usize> Run<N> {
    /// The address of the first byte.
    pub fn pointer(&'static self) -> NonNull<u8> {
        NonNull::from(&self.0).cast::<u8>()
    }
}
