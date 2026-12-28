//! **A task's memory block** ([ADR-327](../../../docs/specification/adr/adr-327.md)
//! D4, D5, D10, D12; #490 step 3).
//!
//! A task allocates from a block of its own, and the block is its budget: 16
//! pages of 4 KiB, each counting what it holds, so what the task frees it can
//! allocate again (D10) and its end hands the block back whole. The pages,
//! the handle and the lists and text whose growth the block may refuse are
//! `task-block`'s (`crates/unsafe/task-block`, ADR-218); [`crate::task`] puts
//! a task's block in place while the task is polled.
//!
//! **Where a value lives is known while building** (ADR-327 D19): a
//! [`Place`], the running task's block or outside, where `std`'s global
//! allocator answers (D8, D9). Which allocation sites are in the block is the
//! emitter's decision (#490 step 5); until it decides, every site is outside.
//!
//! **[`List`] and [`Text`] are the ground of Nikaia's `List` and `String`**
//! (D4): a list or text placed by its handle, `FromIterator` for `.collect()`
//! (a newtype, since the orphan rule allows none on `allocator-api2`'s `Vec`),
//! and the allocating text methods built where the handle says, with no
//! `String` between ([`to_uppercase`], [`to_lowercase`], [`replace`],
//! [`replacen`], [`repeat`], [`join`], [`format`]). Toward Rust they convert
//! with `From`/`Into`, the same memory where it is outside the running
//! task's block (D8). The emitter still writes `Vec` and `String` until it
//! switches to them (#490).
//!
//! **A full block ends the task in [`full`]**, outside the allocator, which
//! only refuses (D6); so every growth of a [`List`] or a [`Text`] goes
//! through `try_reserve` ([`push`], [`reserve`], [`extend`]).

/// A thread's start, which a Kani contract harness sets first
/// (ADR-proof-kani-v1 D4 amendment 2).
#[cfg(kani)]
pub use task_block::kani_thread_start;
pub use task_block::text::{
    Formatted, format, format_sized, join, repeat, replace, replacen, to_lowercase, to_uppercase,
};
pub use task_block::{
    AllocError, Allocator, BLOCK, Block, Boxed, Classes, Constants, Counting, Entered, Housed,
    InRegion, List, Lives, Place, Text, Turn, TurnMark, Where, count, count_nothing_outside, enter,
    extend, full, hand_over, held, here, leftover, list, outside, place, push, raw_alloc, raw_free,
    region, region_reset, reserve, take_over, turn_mark, turn_reset, zeroed_list,
};

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

thread_local! {
    /// **The budget of the next task this thread starts** (ADR-327 D15), as
    /// the decision that admitted it gave it; `-1` where none did.
    static NEXT: Cell<i64> = const { Cell::new(-1) };
    /// Task blocks made on this thread since the program's budget was last
    /// decided here.
    static BEAT: Cell<u32> = const { Cell::new(0) };
}

/// **The program's budget** (ADR-327 D7, D15): what a task gets that no
/// decision of its own admitted, `std`'s strategy deciding it before `main`
/// runs and again on the beat. Unbounded until the first decision.
static PROGRAM: AtomicI64 = AtomicI64::new(i64::MAX);

/// Whether the program's budget has been decided once: `main`'s block
/// decides when it first needs to, so the first task may be the first to ask.
static DECIDED: AtomicBool = AtomicBool::new(false);

/// How many task blocks a thread makes between two decisions of the
/// program's budget.
const BEAT_EVERY: u32 = 1024;

/// A budget in bytes as a block takes it.
fn bytes(budget: i64) -> usize {
    usize::try_from(budget.max(0)).unwrap_or(usize::MAX)
}

/// **A decision admitted the next task with `budget` bytes** (ADR-327 D15):
/// the next task block this thread makes takes it.
pub(crate) fn granted(budget: i64) {
    NEXT.with(|next| next.set(budget.max(0)));
}

/// **No task takes the budget a decision granted** (ADR-327 D15): the
/// admitted work runs in the block it is polled in, a `par_iter` step's
/// element ([`crate::par::fanned`]).
pub(crate) fn ungranted() {
    NEXT.with(|next| next.set(-1));
}

/// The running task's block takes the decision's budget (a detached task,
/// whose strategy is asked inside it before its body runs).
pub(crate) fn budget_running(budget: i64) {
    task_block::budget_running(bytes(budget));
}

/// **The program's budget, decided now by `std`'s strategy** (ADR-327 D14,
/// D15): when `main`'s block first needs it, and on the beat.
pub fn decide_program() -> i64 {
    let tasks = i64::try_from(held() / BLOCK).unwrap_or(i64::MAX);
    let decision = crate::task::Admission::decide(
        &mut crate::task::Adaptive::new(),
        crate::task::gate::load_of_the_program(tasks, 1),
    );
    PROGRAM.store(decision.budget, Ordering::Relaxed);
    DECIDED.store(true, Ordering::Relaxed);
    decision.budget
}

/// The program's budget, decided first where nothing has decided it yet.
fn program() -> i64 {
    if !DECIDED.load(Ordering::Relaxed) {
        return decide_program();
    }
    PROGRAM.load(Ordering::Relaxed)
}

/// **`main`'s block** (ADR-327 D14, D15 as amended, supervisor,
/// 2026-12-06): the first decision's budget, taken when the block first
/// needs more than its first segment, not before `main` runs. A program
/// that stays in one segment never pays for the decision.
pub fn for_main() -> Block {
    Block::deciding(|| bytes(program()))
}

/// **A new task's block** (ADR-327 D15): the budget of the decision that
/// admitted the task, else the program's. The task keeps it until it ends.
pub fn for_a_task() -> Block {
    let next = NEXT.with(|next| next.replace(-1));
    if next >= 0 {
        return Block::with_budget(bytes(next));
    }
    let beat = BEAT.with(|beat| {
        let now = beat.get().wrapping_add(1);
        beat.set(now);
        now
    });
    if beat.is_multiple_of(BEAT_EVERY) {
        decide_program();
    }
    Block::with_budget(bytes(program()))
}

/// **A `par_iter` piece's block** (ADR-async-v7 D28): the program's budget,
/// which each element that runs in it has as a task does. Unlike
/// [`for_a_task`], it leaves the budget a decision granted the next task to
/// that task.
pub fn for_a_piece() -> Block {
    Block::with_budget(bytes(program()))
}

/// **A map whose table may be refused**: `std`'s own map
/// ([`crate::map::HashMap`]), whose table is placed by its handle and grows
/// in a block only through `try_reserve`.
pub type Map<K, V, S> = crate::map::HashMap<K, V, S>;

/// **The block types under the names a program's Rust writes** (#490,
/// staged): `Vec` is [`List`], `String` is [`Text`], `vec![…]` builds a
/// [`List`] and `format!(…)` a [`Text`], so a program lowers to the block
/// types where its file imports these names (`lowers_to_block_types` in
/// `tools/emit_needs.nika`, the one place that decides it).
pub mod names {
    pub use super::CopyOwned;
    pub use super::List as Vec;
    pub use super::Text as String;
    pub use super::ToText;
    pub use crate::__nikaia_list as vec;
    pub use crate::__nikaia_text as format;
}

/// **The text form of a value as a block's text** (#490): what
/// `ToString::to_string` is in the compiler's own Rust, which is on the
/// block types (`names`), where `to_string` would answer Rust's `String`.
/// Outside every block (D9).
pub trait ToText {
    /// The value written with `Display`, into a new [`Text`].
    fn to_text(&self) -> Text;
}

impl<T: std::fmt::Display + ?Sized> ToText for T {
    fn to_text(&self) -> Text {
        use std::fmt::Write as _;
        let mut text = Text::new();
        let _ = write!(text, "{self}");
        text
    }
}

/// **A copy of a lent list or text that is a block's own** (#490): what
/// `.clone()` of a `&[T]` or a `&str` is on the block types, where Rust's
/// `to_owned` would answer a `Vec` or a `String`; of any other value, its
/// clone, as `to_owned` is. Outside every block (D9)
/// until the emitter places sites.
pub trait CopyOwned {
    /// The owned value: a [`List`] or a [`Text`].
    type Owned;
    /// The copy.
    fn copy_owned(&self) -> Self::Owned;
}

impl<T: Clone> CopyOwned for T {
    type Owned = T;
    fn copy_owned(&self) -> T {
        self.clone()
    }
}

impl<T: Clone> CopyOwned for [T] {
    type Owned = List<T>;
    fn copy_owned(&self) -> List<T> {
        List::from(self)
    }
}

impl CopyOwned for str {
    type Owned = Text;
    fn copy_owned(&self) -> Text {
        Text::from(self)
    }
}

/// `vec![…]` for a [`List`]: empty, `n` clones of one item, or the items
/// listed, all outside every block (D9) until the emitter places sites.
#[macro_export]
#[doc(hidden)]
macro_rules! __nikaia_list {
    () => {
        $crate::block::List::new()
    };
    ($item:expr; $n:expr) => {
        $crate::block::List::from_elem($item, $n)
    };
    ($($item:expr),+ $(,)?) => {
        $crate::block::List::from_array([$($item),+])
    };
}

/// `format!(…)` for a [`Text`], built with no `String` between ([`format`]),
/// outside every block (D9) until the emitter places sites.
#[macro_export]
#[doc(hidden)]
macro_rules! __nikaia_text {
    // In a block of its own, as `std`'s `format!` is: the arguments
    // `format_args!` borrows end there, so a `format!` handed to a call that
    // is awaited keeps no `!Send` temporary across the await.
    ($($part:tt)*) => {{
        let text = $crate::block::format($crate::block::place::Outside, ::std::format_args!($($part)*));
        text
    }};
}

/// **An `f"…"` whose length is known ahead** (#4772): each hole bound once, in
/// the order written, then the room, which may read them, then the text, in
/// one allocation where the room holds it. In a block of its own, as
/// [`__nikaia_text`] is.
#[macro_export]
#[doc(hidden)]
macro_rules! __nikaia_sized_format {
    ([$($name:ident = $hole:expr),+] $room:expr, $($part:tt)*) => {{
        let text = match ($(&$hole,)+) {
            ($($name,)+) => $crate::block::format_sized(
                $crate::block::place::Outside,
                $room,
                ::std::format_args!($($part)*),
            ),
        };
        text
    }};
}

/// **An `f"…"` whose text is only read where it stands** (#4772): appended to
/// a text, written to a file or a connection. Short, it is on the stack
/// ([`Formatted`]). In a block of its own, as [`__nikaia_text`] is.
#[macro_export]
#[doc(hidden)]
macro_rules! __nikaia_short_format {
    ($($part:tt)*) => {{
        let text = $crate::block::Formatted::of(::std::format_args!($($part)*));
        text
    }};
}

/// The bytes of a text hole of an `f"…"` ([`__nikaia_sized_format`]). Taken as
/// `&str`, so that a text a lambda holds shared is read through its handle.
#[inline(always)]
pub fn room(text: &str) -> usize {
    text.len()
}

/// **An `f"…"` appended is written into the text it goes to** (#4772):
/// `s += f"…"` builds no text of its own.
#[inline]
pub fn append(to: &mut impl std::fmt::Write, args: std::fmt::Arguments<'_>) {
    // Writing into a text does not fail, only a `Display` could: `format!`'s
    // stop.
    to.write_fmt(args)
        .expect("a Display implementation returned an error unexpectedly");
}

/// **What a value holds on the heap** (ADR-327 D9): the walk a hand-over
/// measures it with, to move its deep size from the giver's account to the
/// receiver's. The emitter writes it for every declared struct and enum; a
/// closure and a Rust-owned type count their own size only, which holds
/// nothing beyond the value itself (decision (a), #1543).
pub trait DeepSize {
    /// The bytes the value holds beyond its own size.
    fn heap(&self) -> usize;
}

/// **A value's deep size as it crosses** (D9): what it holds on the heap.
/// Its own bytes move with it, from one frame or slot to another, and were
/// never counted outside: a closure or a Rust-owned type has no deep size
/// beyond its own.
pub fn deep_size<T: DeepSize>(value: &T) -> usize {
    value.heap()
}

/// **A value that does not fit where it is handed** (ADR-327 D9, decision
/// (c)): the receiving task panics at the take and ends `task::Crashed`; a
/// shared value is poisoned (D6). It unwinds without the panic hook, as
/// `OverBudget` does: the sentence is the payload `task::Crashed` carries,
/// not a line on stderr naming a runtime file and thread.
#[cold]
#[inline(never)]
pub fn does_not_fit(size: usize) -> ! {
    std::panic::resume_unwind(Box::new(format!(
        "a value of {size} bytes handed over does not fit the receiver's memory budget"
    )))
}

/// **Take a value of `size` bytes over** (D9) into the running task or
/// shared value: counted, and a panic where it does not fit.
#[inline]
#[track_caller]
pub fn received(size: usize) {
    if !take_over(size) {
        does_not_fit(size)
    }
}

/// **A list handed to a Rust owner leaves the giver's account** at the call
/// (D8, D9; #1541): the owner keeps it, and what it frees later counts
/// against whoever runs. Its elements are Rust's to measure, so only its memory
/// moves. What Rust hands back was allocated by [`Counting`] in the task
/// that called it, and is in that task's account already.
#[inline]
pub fn handed_list<T>(list: impl Into<Vec<T>>) -> Vec<T> {
    let list = list.into();
    hand_over(list.capacity() * std::mem::size_of::<T>());
    list
}

/// [`handed_list`], for a text.
#[inline]
pub fn handed_text(text: impl Into<String>) -> String {
    let text = text.into();
    hand_over(text.capacity());
    text
}

macro_rules! shallow_only {
    ($($t:ty),* $(,)?) => {
        $(impl DeepSize for $t {
            #[inline]
            fn heap(&self) -> usize {
                0
            }
        })*
    };
}

shallow_only!(
    (),
    bool,
    char,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    f32,
    f64,
    std::time::Duration,
    std::time::Instant,
);

impl DeepSize for String {
    fn heap(&self) -> usize {
        self.capacity()
    }
}

impl DeepSize for Text {
    fn heap(&self) -> usize {
        if self.is_outside() {
            self.capacity()
        } else {
            0
        }
    }
}

// **A container's walk is never inlined**: a struct's `heap` is the sum of its
// fields' (`emit_item.nika`), and with one loop per field in one function LLVM's
// work on that sum grows with every field: with the checker's
// `CheckFacts` the compiler took 26 minutes to build, and 4 without.
impl<T: DeepSize> DeepSize for Vec<T> {
    #[inline(never)]
    fn heap(&self) -> usize {
        self.capacity() * std::mem::size_of::<T>() + self.iter().map(DeepSize::heap).sum::<usize>()
    }
}

impl<T: DeepSize> DeepSize for List<T> {
    #[inline(never)]
    fn heap(&self) -> usize {
        let own = if self.is_outside() {
            self.capacity() * std::mem::size_of::<T>()
        } else {
            0
        };
        own + self.iter().map(DeepSize::heap).sum::<usize>()
    }
}

impl<T: DeepSize> DeepSize for std::collections::VecDeque<T> {
    #[inline(never)]
    fn heap(&self) -> usize {
        self.capacity() * std::mem::size_of::<T>() + self.iter().map(DeepSize::heap).sum::<usize>()
    }
}

impl<T: DeepSize> DeepSize for Option<T> {
    fn heap(&self) -> usize {
        self.as_ref().map_or(0, DeepSize::heap)
    }
}

impl<T: DeepSize, E: DeepSize> DeepSize for Result<T, E> {
    fn heap(&self) -> usize {
        match self {
            Ok(value) => value.heap(),
            Err(error) => error.heap(),
        }
    }
}

impl<T: DeepSize + ?Sized> DeepSize for Box<T> {
    fn heap(&self) -> usize {
        std::mem::size_of_val::<T>(self) + T::heap(self)
    }
}

/// **A box of a recursive type weighs as `Box` does** (ADR-327 D16); a
/// constant in its place weighs nothing (ADR-246 D6).
impl<T: DeepSize, const C: bool> DeepSize for Boxed<T, C> {
    fn heap(&self) -> usize {
        match self.is_constant() {
            true => 0,
            false => std::mem::size_of::<T>() + T::heap(self),
        }
    }
}

/// **A view has no deep size**: what it shows is its owner's.
impl<T: ?Sized> DeepSize for &T {
    fn heap(&self) -> usize {
        0
    }
}

/// **A shared value has no deep size where it crosses**: what it holds stays
/// counted where it was built, and another holder keeps it alive.
impl<T: ?Sized> DeepSize for std::sync::Arc<T> {
    fn heap(&self) -> usize {
        0
    }
}

impl<T: ?Sized> DeepSize for std::rc::Rc<T> {
    fn heap(&self) -> usize {
        0
    }
}

/// **A held view has no deep size where it crosses**: its text is a stream
/// buffer's, counted in the pool that read it (ADR-stream-buffers-v1 D2, D3),
/// and its handle keeps that buffer alive, as an `Arc` does.
impl<K: ::tether::Counted> DeepSize for ::tether::Held<K> {
    fn heap(&self) -> usize {
        0
    }
}

/// **A closure counts its own size** (decision (a)): its captures stay
/// counted where it was made.
impl<F: ?Sized> DeepSize for crate::func::Kept<F> {
    fn heap(&self) -> usize {
        0
    }
}

/// **`std`'s own map** (`collections::HashMap`): its table as hashbrown's
/// layout sizes it (`runtime/table.nika`), and what its keys and values hold.
impl<K: DeepSize, V: DeepSize, S> DeepSize for crate::map::HashMap<K, V, S> {
    #[inline(never)]
    fn heap(&self) -> usize {
        self.outside_size() + self.iter().map(|(k, v)| k.heap() + v.heap()).sum::<usize>()
    }
}

/// **What the standard library's `hashbrown` allocates for a table** of
/// `capacity` entries of `T`: its buckets, a power of two its capacity is
/// read back from (seven in eight of them past eight, all but one below),
/// their slots, padded to the control bytes' alignment, and a control byte
/// per bucket plus one group's worth more. The table's own figure is not
/// public there, so it is worked out from the layout: exact, so a weight
/// handed over leaves nothing behind on the giver (ADR-327 D9).
fn std_table_size<T>(capacity: usize) -> usize {
    if capacity == 0 {
        return 0;
    }
    let buckets = if capacity < 8 {
        capacity + 1
    } else {
        capacity / 7 * 8
    };
    // The group a control byte scan reads: SSE2's on x86, a word elsewhere.
    let group = if cfg!(all(
        any(target_arch = "x86", target_arch = "x86_64"),
        target_feature = "sse2"
    )) {
        16
    } else {
        std::mem::size_of::<usize>()
    };
    let align = std::mem::align_of::<T>().max(group);
    (buckets * std::mem::size_of::<T>()).next_multiple_of(align) + buckets + group
}

impl<K: DeepSize, V: DeepSize, S> DeepSize for std::collections::HashMap<K, V, S> {
    #[inline(never)]
    fn heap(&self) -> usize {
        std_table_size::<(K, V)>(self.capacity())
            + self.iter().map(|(k, v)| k.heap() + v.heap()).sum::<usize>()
    }
}

impl<K: DeepSize, S> DeepSize for std::collections::HashSet<K, S> {
    #[inline(never)]
    fn heap(&self) -> usize {
        std_table_size::<K>(self.capacity()) + self.iter().map(DeepSize::heap).sum::<usize>()
    }
}

impl<K: DeepSize, V: DeepSize> DeepSize for std::collections::BTreeMap<K, V> {
    #[inline(never)]
    fn heap(&self) -> usize {
        self.iter()
            .map(|(k, v)| std::mem::size_of::<(K, V)>() + k.heap() + v.heap())
            .sum()
    }
}

impl<K: DeepSize> DeepSize for std::collections::BTreeSet<K> {
    #[inline(never)]
    fn heap(&self) -> usize {
        self.iter()
            .map(|k| std::mem::size_of::<K>() + k.heap())
            .sum()
    }
}

macro_rules! deep_size_tuples {
    ($(($($name:ident),+)),* $(,)?) => {
        $(impl<$($name: DeepSize),+> DeepSize for ($($name,)+) {
            #[allow(non_snake_case)]
            fn heap(&self) -> usize {
                let ($($name,)+) = self;
                0 $(+ $name.heap())+
            }
        })*
    };
}

deep_size_tuples!(
    (A),
    (A, B),
    (A, B, C),
    (A, B, C, D),
    (A, B, C, D, E),
    (A, B, C, D, E, G),
);

/// **The field walk the emitter writes** (decision (a)): a field whose type
/// has [`DeepSize`] is walked, any other - a Rust-owned type - counts its own
/// size only. Picked by method resolution on the field's concrete type.
pub struct Sizing<'a, T: ?Sized>(pub &'a T);

/// The walk, where the field's type has [`DeepSize`].
pub trait DeepSizeKnown {
    fn deep_size(&self) -> usize;
}

impl<T: DeepSize + ?Sized> DeepSizeKnown for Sizing<'_, T> {
    #[inline]
    fn deep_size(&self) -> usize {
        self.0.heap()
    }
}

/// Its own size only, where the field's type has no [`DeepSize`].
pub trait DeepSizeOwn {
    fn deep_size(&self) -> usize;
}

impl<T: ?Sized> DeepSizeOwn for &Sizing<'_, T> {
    #[inline]
    fn deep_size(&self) -> usize {
        0
    }
}

/// `nikaia_std::__nikaia_deep_size!(self.field)`: what a field holds on the
/// heap, as the emitter's `DeepSize` impls write it.
#[doc(hidden)]
#[macro_export]
macro_rules! __nikaia_deep_size {
    ($e:expr) => {{
        #[allow(unused_imports)]
        use $crate::block::{DeepSizeKnown as _, DeepSizeOwn as _};
        (&$crate::block::Sizing(&$e)).deep_size()
    }};
}
