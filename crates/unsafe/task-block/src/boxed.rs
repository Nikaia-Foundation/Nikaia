//! **The box of a recursive type** ([ADR-327](../../../docs/specification/adr/adr-327.md)
//! D16, #2406): one pointer wide, built in the running task's block or outside
//! it as its site was placed (D9), and freed where its address says.
//!
//! A recursive enum or struct holds its children through a box, and a tree
//! holds one per node: a box that carried its place would double every child
//! pointer for a fact the address already holds. So [`Boxed`] is the pointer
//! alone, one type for both places: [`Boxed::new`] builds outside, with the
//! global allocator; [`Boxed::placed`] builds in the running task's block,
//! where one runs. Its free asks the address, as a list's does
//! ([`Where::deallocate`](crate::Where)): a cut of the running task's block,
//! or a segment of its chain (D15), goes back to it, every other pointer to
//! the global allocator.
//!
//! **A placed box never leaves its task** (D9): the compiler places a box
//! site in the block only where the value it is part of cannot outlive the
//! task, so the box is freed while its task is polled, its block in place.
//! A clone is built outside: where the clone goes is not the original's
//! site.
//!
//! **A variant without values takes no box** (ADR-246 D6, #4768): where the
//! type held has one, its box is a `Boxed<T, true>`, whose pointer may be the
//! address of a constant of the program instead, its lowest bit set. Built by
//! the `…_or_constant` constructors alone; a `Boxed<T>` has no such pointer
//! and pays nothing for them.

use crate::{Block, Place, Where, full};
use allocator_api2::alloc::{Allocator, Layout};
use std::marker::PhantomData;
use std::ptr::NonNull;

/// **A type with variants that hold no value** (ADR-246 D6), written by the
/// emitter for an enum a boxed field holds.
///
/// # Safety
///
/// Where `constant` answers, the pointer is to a value equal to `self` that
/// lives as long as the program, and such a value holds nothing: a copy of
/// its bits is another such value, and one that is never dropped leaks
/// nothing.
pub unsafe trait Constants: Sized {
    /// The program's constant equal to `self`, for a variant without values.
    fn constant(&self) -> Option<*const Self>;
}

/// A value on its own memory, in the task's block or outside it, one
/// pointer wide. With `CONSTANTS`, a variant without values is the address
/// of a constant instead (D6 of ADR-246).
pub struct Boxed<T, const CONSTANTS: bool = false> {
    /// The value, written at construction and dropped once, in [`Drop`] or
    /// [`Boxed::into_inner`]; a constant's address where the lowest bit is
    /// set ([`Boxed::is_constant`]).
    ptr: NonNull<T>,
    /// The box owns a `T`: for the drop check and the auto traits.
    owns: PhantomData<T>,
}

// SAFETY: a `Boxed<T>` owns its `T` alone, as a `Box<T>` does; a placed one
// crosses to no other task (D9), and an outside one is the global
// allocator's, which any thread frees.
// A constant holds nothing and is never written, so any thread reads it.
unsafe impl<T: Send, const C: bool> Send for Boxed<T, C> {}
// SAFETY: a shared `Boxed<T>` hands out only `&T`.
unsafe impl<T: Sync, const C: bool> Sync for Boxed<T, C> {}

impl<T> Boxed<T> {
    /// **A box built outside every block** (D9): the value can outlive the
    /// task, or the compiler cannot tell.
    #[inline]
    pub fn new(value: T) -> Boxed<T> {
        Boxed::at(value, crate::place::Outside)
    }

    /// **A box built in the running task's block** (D16), outside where no
    /// task runs. A full block ends the task (D6).
    #[inline]
    #[track_caller]
    pub fn placed(value: T) -> Boxed<T> {
        Boxed::at(value, crate::place::Block)
    }

    /// **A box built in the open loop turn's region** (ADR-327 D18), given
    /// back whole with its turn; in the block's pages where no turn is open,
    /// outside where no task runs. A full block ends the task (D6).
    #[inline]
    #[track_caller]
    pub fn turned(value: T) -> Boxed<T> {
        Boxed::at(value, crate::place::Turn)
    }

    /// **[`Boxed::placed`] in the block at hand** (#3865): `block` is the
    /// one [`here`](crate::here) handed, so the cut reads no thread-local.
    #[inline]
    #[track_caller]
    pub fn placed_in(value: T, block: &Block) -> Boxed<T> {
        Boxed::at_in(value, crate::place::Block, Some(block))
    }

    /// **[`Boxed::turned`] in the block at hand** (#3865), as
    /// [`Boxed::placed_in`].
    #[inline]
    #[track_caller]
    pub fn turned_in(value: T, block: &Block) -> Boxed<T> {
        Boxed::at_in(value, crate::place::Turn, Some(block))
    }

    /// A box built at `place`. Always inlined (#3560): its fast path is a
    /// bump and a store, cheaper than the call.
    #[inline(always)]
    #[track_caller]
    pub fn at(value: T, place: impl Place) -> Boxed<T> {
        Boxed::at_in(value, place, None)
    }
}

impl<T, const C: bool> Boxed<T, C> {
    /// A box built at `place`, in `block` where one is at hand, else in the running
    /// task's.
    #[inline(always)]
    #[track_caller]
    fn at_in(value: T, place: impl Place, block: Option<&Block>) -> Boxed<T, C> {
        let layout = Layout::new::<T>();
        if layout.size() == 0 {
            // Nothing to allocate: a dangling, aligned pointer holds a
            // zero-sized value, as `Box` does.
            return Boxed {
                ptr: NonNull::dangling(),
                owns: PhantomData,
            };
        }
        // The cut without a call first (#3560): the value then lives across
        // no call, and the fast path keeps no frame. Outside, `quick` is
        // `None` while building, and the allocator serves at once.
        let quick = match block {
            Some(block) => place.at().quick_in(block, layout),
            None => place.at().quick(layout),
        };
        if let Some(memory) = quick {
            let ptr = memory.cast::<T>();
            // SAFETY: fresh memory with `T`'s layout, written once.
            unsafe { ptr.as_ptr().write(value) };
            return Boxed {
                ptr,
                owns: PhantomData,
            };
        }
        if place.at() == Where::Outside {
            return Self::allocated(value, place);
        }
        Self::allocated_slowly(value, place)
    }

    /// [`Boxed::at`] through the place's allocator, out of line: the block's
    /// page or turn space is full, or no task runs.
    #[cold]
    #[inline(never)]
    #[track_caller]
    fn allocated_slowly(value: T, place: impl Place) -> Boxed<T, C> {
        Self::allocated(value, place)
    }

    /// A box of `value` from `place`'s allocator; a full block ends the task
    /// (D6).
    #[inline(always)]
    #[track_caller]
    fn allocated(value: T, place: impl Place) -> Boxed<T, C> {
        let layout = Layout::new::<T>();
        let ptr = match place.allocate(layout) {
            Ok(memory) => memory.cast::<T>(),
            Err(_) if place.at() != Where::Outside => full(),
            Err(_) => std::alloc::handle_alloc_error(layout),
        };
        // SAFETY: fresh memory with `T`'s layout, written once.
        unsafe { ptr.as_ptr().write(value) };
        Boxed {
            ptr,
            owns: PhantomData,
        }
    }

    /// Whether a pointer of this box can be a constant's: its lowest bit is
    /// free where the type is aligned to two bytes or more, which every type
    /// that holds a box is.
    const MARKS: bool = C && std::mem::align_of::<T>() > 1;

    /// Whether the box is the address of a constant (ADR-246 D6).
    #[inline(always)]
    pub fn is_constant(&self) -> bool {
        Self::MARKS && self.ptr.as_ptr().addr() & 1 != 0
    }

    /// Where the value is, the constant's mark taken off.
    #[inline(always)]
    fn value(&self) -> *mut T {
        match Self::MARKS {
            true => self.ptr.as_ptr().map_addr(|at| at & !1),
            false => self.ptr.as_ptr(),
        }
    }

    /// **The value, the box freed** (ADR-246 D2's `open` of a box taken by
    /// value).
    #[inline(always)]
    pub fn into_inner(self) -> T {
        let boxed = std::mem::ManuallyDrop::new(self);
        // SAFETY: the value was written at construction, and the box is not
        // dropped (`ManuallyDrop`), so it is read once; a constant's bits are
        // read as often as asked (`Constants`).
        let value = unsafe { boxed.value().read() };
        if !boxed.is_constant() {
            // SAFETY: the memory is this box's, and nothing reads it after.
            unsafe { free(boxed.ptr) };
        }
        value
    }

    /// Whether the box lives in the running task's block; a constant lives
    /// in none.
    #[inline]
    pub fn in_block(&self) -> bool {
        !self.is_constant() && Where::Turn.holds(self.ptr.as_ptr().cast())
    }
}

/// **The box of a type with variants without values** (ADR-246 D6): each
/// constructor of [`Boxed`] once more, which allocates only for a value that
/// is no constant.
impl<T: Constants> Boxed<T, true> {
    /// [`Boxed::new`], or the constant.
    #[inline]
    pub fn new_or_constant(value: T) -> Boxed<T, true> {
        Boxed::at_or_constant(value, crate::place::Outside, None)
    }

    /// [`Boxed::placed`], or the constant.
    #[inline]
    #[track_caller]
    pub fn placed_or_constant(value: T) -> Boxed<T, true> {
        Boxed::at_or_constant(value, crate::place::Block, None)
    }

    /// [`Boxed::turned`], or the constant.
    #[inline]
    #[track_caller]
    pub fn turned_or_constant(value: T) -> Boxed<T, true> {
        Boxed::at_or_constant(value, crate::place::Turn, None)
    }

    /// [`Boxed::placed_in`], or the constant.
    #[inline]
    #[track_caller]
    pub fn placed_in_or_constant(value: T, block: &Block) -> Boxed<T, true> {
        Boxed::at_or_constant(value, crate::place::Block, Some(block))
    }

    /// [`Boxed::turned_in`], or the constant.
    #[inline]
    #[track_caller]
    pub fn turned_in_or_constant(value: T, block: &Block) -> Boxed<T, true> {
        Boxed::at_or_constant(value, crate::place::Turn, Some(block))
    }

    /// The constant equal to `value`, or a box of it at `place`.
    #[inline(always)]
    #[track_caller]
    fn at_or_constant(value: T, place: impl Place, block: Option<&Block>) -> Boxed<T, true> {
        match Boxed::of_constant(&value) {
            Some(constant) => {
                // A constant holds nothing (`Constants`): nothing to drop.
                std::mem::forget(value);
                constant
            }
            None => Boxed::at_in(value, place, block),
        }
    }

    /// The box that is the constant equal to `value`, where it has one.
    #[inline(always)]
    fn of_constant(value: &T) -> Option<Boxed<T, true>> {
        if !Self::MARKS {
            return None;
        }
        let constant = value.constant()?.cast_mut().map_addr(|at| at | 1);
        NonNull::new(constant).map(|ptr| Boxed {
            ptr,
            owns: PhantomData,
        })
    }

    /// **The value taken out of a box that is filled again**
    /// ([ADR-views-v5](../../../docs/specification/adr/adr-views-v5.md) D36):
    /// `stand_in` is left in its memory, a constant left as it is.
    #[inline]
    pub fn take_leaving(&mut self, stand_in: T) -> T {
        if self.is_constant() {
            // SAFETY: a constant's bits are another such value (`Constants`).
            return unsafe { self.value().read() };
        }
        // SAFETY: a live box holds a written value, borrowed mutably here.
        std::mem::replace(unsafe { &mut *self.value() }, stand_in)
    }

    /// **The box with `value` in it** (D36 of ADR-views-v5): its memory used
    /// again. A constant needs none, so the box is freed; and a box that was
    /// a constant has none, so it is built at `place`.
    #[inline]
    #[track_caller]
    pub fn refilled(self, value: T, place: impl Place) -> Boxed<T, true> {
        if self.is_constant() {
            return Boxed::at_or_constant(value, place, None);
        }
        if let Some(constant) = Boxed::of_constant(&value) {
            std::mem::forget(value);
            return constant;
        }
        // SAFETY: a live box holds a written value, owned here.
        unsafe { *self.value() = value };
        self
    }
}

/// **Give back a box's memory where its address says** (D16): the running
/// task's block, or the global allocator.
///
/// # Safety
///
/// `ptr` is a box's, allocated for a `T`, and its value is dropped or moved
/// out already; it is freed once.
#[inline]
unsafe fn free<T>(ptr: NonNull<T>) {
    let layout = Layout::new::<T>();
    if layout.size() != 0 {
        // SAFETY: `Where::Turn` frees by the address: a cut of the turn
        // region goes with its turn (D18), a cut of the running block goes
        // back to it, any other pointer to the global allocator, which
        // allocated it (the caller's contract).
        unsafe { Where::Turn.deallocate(ptr.cast(), layout) };
    }
}

impl<T, const C: bool> Drop for Boxed<T, C> {
    #[inline]
    fn drop(&mut self) {
        if self.is_constant() {
            return;
        }
        // SAFETY: the value was written at construction and is dropped once,
        // here; then its memory is freed once.
        unsafe {
            std::ptr::drop_in_place(self.ptr.as_ptr());
            free(self.ptr);
        }
    }
}

impl<T, const C: bool> std::ops::Deref for Boxed<T, C> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        // SAFETY: a live box holds a written value; the borrow is the box's.
        unsafe { &*self.value() }
    }
}

impl<T, const C: bool> std::ops::DerefMut for Boxed<T, C> {
    #[inline]
    fn deref_mut(&mut self) -> &mut T {
        if self.is_constant() {
            // A constant is written by nobody: what is written into gets a
            // box of its own first, outside, as a clone does.
            // SAFETY: a constant's bits are another such value (`Constants`).
            let own = unsafe { self.value().read() };
            *self = Boxed::at_in(own, crate::place::Outside, None);
        }
        // SAFETY: as `deref`, and the box is borrowed mutably.
        unsafe { self.ptr.as_mut() }
    }
}

impl<T, const C: bool> AsRef<T> for Boxed<T, C> {
    fn as_ref(&self) -> &T {
        self
    }
}

impl<T, const C: bool> std::borrow::Borrow<T> for Boxed<T, C> {
    fn borrow(&self) -> &T {
        self
    }
}

/// A clone is built outside: where it goes is not the original's site (D9).
/// A constant's clone is the constant.
impl<T: Clone, const C: bool> Clone for Boxed<T, C> {
    fn clone(&self) -> Boxed<T, C> {
        if self.is_constant() {
            return Boxed {
                ptr: self.ptr,
                owns: PhantomData,
            };
        }
        Boxed::at_in(T::clone(self), crate::place::Outside, None)
    }
}

impl<T: Default> Default for Boxed<T> {
    fn default() -> Boxed<T> {
        Boxed::new(T::default())
    }
}

impl<T> From<T> for Boxed<T> {
    fn from(value: T) -> Boxed<T> {
        Boxed::new(value)
    }
}

impl<T: std::fmt::Debug, const C: bool> std::fmt::Debug for Boxed<T, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        T::fmt(self, f)
    }
}

impl<T: std::fmt::Display, const C: bool> std::fmt::Display for Boxed<T, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        T::fmt(self, f)
    }
}

impl<T: PartialEq, const C: bool> PartialEq for Boxed<T, C> {
    fn eq(&self, other: &Boxed<T, C>) -> bool {
        T::eq(self, other)
    }
}

impl<T: Eq, const C: bool> Eq for Boxed<T, C> {}

impl<T: PartialOrd, const C: bool> PartialOrd for Boxed<T, C> {
    fn partial_cmp(&self, other: &Boxed<T, C>) -> Option<std::cmp::Ordering> {
        T::partial_cmp(self, other)
    }
}

impl<T: Ord, const C: bool> Ord for Boxed<T, C> {
    fn cmp(&self, other: &Boxed<T, C>) -> std::cmp::Ordering {
        T::cmp(self, other)
    }
}

impl<T: std::hash::Hash, const C: bool> std::hash::Hash for Boxed<T, C> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        T::hash(self, state);
    }
}

/// A view's keep rebases the value into a new box, built outside, as
/// `Box`'s does.
#[cfg(feature = "tether")]
impl<'a, T: tether::Rebase<'a>> tether::Rebase<'a> for Boxed<T> {
    type At = Boxed<T::At>;
    fn rebase<const N: usize>(self, keeps: &tether::Keeps<'a, N>) -> Boxed<T::At> {
        Boxed::new(self.into_inner().rebase(keeps))
    }
}

/// As [`Boxed`]'s; a constant is kept as the constant of the type it becomes.
#[cfg(feature = "tether")]
impl<'a, T: tether::Rebase<'a>> tether::Rebase<'a> for Boxed<T, true>
where
    T::At: Constants,
{
    type At = Boxed<T::At, true>;
    fn rebase<const N: usize>(self, keeps: &tether::Keeps<'a, N>) -> Boxed<T::At, true> {
        Boxed::new_or_constant(self.into_inner().rebase(keeps))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Block, enter};

    /// A tree as the emitter writes one (ADR-246): its children in boxes.
    #[derive(Debug, Clone, PartialEq)]
    enum Tree {
        Leaf,
        Node(Boxed<Tree>, Boxed<Tree>),
    }

    fn placed(depth: u32) -> Tree {
        if depth == 0 {
            return Tree::Leaf;
        }
        Tree::Node(
            Boxed::placed(placed(depth - 1)),
            Boxed::placed(placed(depth - 1)),
        )
    }

    fn count(tree: &Tree) -> u32 {
        match tree {
            Tree::Leaf => 1,
            Tree::Node(left, right) => 1 + count(left) + count(right),
        }
    }

    #[test]
    fn a_box_is_one_pointer_wide() {
        assert_eq!(
            std::mem::size_of::<Boxed<Tree>>(),
            std::mem::size_of::<usize>()
        );
        assert_eq!(
            std::mem::size_of::<Option<Boxed<Tree>>>(),
            std::mem::size_of::<usize>()
        );
    }

    #[test]
    fn without_a_task_a_placed_box_lives_outside() {
        let tree = placed(4);
        assert_eq!(count(&tree), 31);
        let Tree::Node(left, _) = &tree else { panic!() };
        assert!(!left.in_block());
    }

    #[test]
    fn a_placed_tree_lives_in_the_block_and_goes_back_to_it() {
        let block = Block::default();
        let _in = enter(&block);
        let before = crate::usage();
        {
            let tree = placed(6);
            assert_eq!(count(&tree), 127);
            let Tree::Node(left, right) = &tree else {
                panic!()
            };
            assert!(left.in_block() && right.in_block());
        }
        assert_eq!(crate::usage(), before);
    }

    #[test]
    fn an_outside_box_is_freed_outside_inside_a_task() {
        let outside = Boxed::new(Tree::Leaf);
        let block = Block::default();
        let _in = enter(&block);
        assert!(!outside.in_block());
        drop(outside);
        let mut tree = Tree::Node(Boxed::new(Tree::Leaf), Boxed::placed(Tree::Leaf));
        if let Tree::Node(left, _) = &mut tree {
            **left = placed(2);
        }
        assert_eq!(count(&tree), 9);
    }

    #[test]
    fn a_clone_is_built_outside_and_compares_equal() {
        let block = Block::default();
        let _in = enter(&block);
        let tree = placed(3);
        let copy = tree.clone();
        assert_eq!(tree, copy);
        let Tree::Node(left, _) = &copy else { panic!() };
        assert!(!left.in_block());
        assert_eq!(format!("{:?}", Boxed::new(5)), "5");
    }

    #[test]
    fn a_box_taken_apart_frees_its_memory_and_keeps_the_value() {
        let block = Block::default();
        let _in = enter(&block);
        let boxed = Boxed::placed(String::from("kept"));
        assert!(boxed.in_block());
        let text = boxed.into_inner();
        assert_eq!(text, "kept");
        let unit = Boxed::placed(());
        assert!(!unit.in_block());
        unit.into_inner();
    }

    #[test]
    fn a_full_block_ends_the_task_where_a_box_is_placed() {
        let block = Block::with_budget(crate::BLOCK);
        let _in = enter(&block);
        let mut kept: Vec<Boxed<[u8; 1024]>> = Vec::new();
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for _ in 0..200 {
                kept.push(Boxed::placed([0; 1024]));
            }
        }));
        assert!(ended.is_err_and(|payload| payload.is::<crate::OverBudget>()));
        drop(kept);
    }
}
