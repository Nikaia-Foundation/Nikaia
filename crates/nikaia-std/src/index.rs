//! What goes between the brackets, converted where it has to be.
//!
//! **A length is an `i64`** ([ADR-285](../../../docs/specification/adr/adr-285.md)
//! D1), so `for i in 0..xs.len()` gives an `i64` and `xs[i]` is an `i64` index.
//! Rust indexes a sequence by `usize`, and this is the conversion - emitted, never
//! written. D1's trade is that the ceremony a user would write cannot fail while
//! the conversion the compiler writes can, in one direction only: a **negative**
//! index.
//!
//! **A negative index reports as an access out of bounds**, which D1 requires: it
//! *is* one, and a diagnostic about a failed conversion would be about something
//! the user did not write. `as usize` would not do - `-3 as usize` is
//! 18446744073709551613, and the message a reader gets is then about a number
//! nothing in their program contains.
//!
//! **Why a trait and not a function.** The emitter puts this around *every* index
//! it writes, because it does not know types (ADR-grammar-lowering-v1 D2) and a map is indexed
//! too: `counts[path]` takes a `&str`. So the conversion has to be chosen by the
//! type of what is in the brackets, and choosing on a type is what a trait is. For
//! anything that is not an integer this is the identity, which is why a uniform
//! rule is safe here - and a uniform rule is the one that cannot be applied to the
//! wrong index.

/// What a value in brackets becomes.
pub trait At {
    type Out;
    fn at(self) -> Self::Out;
}

/// The one message, so a negative index reads the same however it arrived.
///
/// `#[track_caller]` all the way out to [`at`], so the location the panic hook is
/// handed is the **caller's** - the line of the generated file that wrote the
/// index - and not a line of this file. Without it,
/// [ADR-300](../../../docs/specification/adr/adr-300.md) D9's table has nothing
/// to look up and the reader is told about `nikaia_std/src/index.rs`, which is
/// the Part III C.1 defect one crate over.
#[cold]
#[inline(never)]
#[track_caller]
fn out_of_bounds(index: i64) -> ! {
    panic!("index out of bounds: the index is {index}")
}

macro_rules! signed {
    ($($t:ty),*) => {
        $(
            impl At for $t {
                type Out = usize;
                // **Inlined always, and a comparison rather than a
                // conversion** ([ADR-270](../../../docs/specification/adr/adr-270.md)
                // D8 step 1): written as `usize::try_from` and left to the
                // inliner's judgement, this cost the solver's kernels up to
                // 3.3 times the instructions of the same loop in Rust
                // (`docs/solver-workload.md` §8). A sign test before the cast
                // leaves the optimiser one branch to the cold path, which it
                // folds with the bounds check that follows.
                #[inline(always)]
                #[track_caller]
                fn at(self) -> usize {
                    if self < 0 {
                        out_of_bounds(self as i64)
                    }
                    self as usize
                }
            }

            impl At for std::ops::Range<$t> {
                type Out = std::ops::Range<usize>;
                #[inline]
                #[track_caller]
                fn at(self) -> std::ops::Range<usize> {
                    std::ops::Range { start: self.start.at(), end: self.end.at() }
                }
            }

            /// `xs[a..]` (#527): from `a` to the end.
            impl At for std::ops::RangeFrom<$t> {
                type Out = std::ops::RangeFrom<usize>;
                #[inline]
                #[track_caller]
                fn at(self) -> std::ops::RangeFrom<usize> {
                    self.start.at()..
                }
            }

            impl At for std::ops::RangeInclusive<$t> {
                type Out = std::ops::RangeInclusive<usize>;
                #[inline]
                #[track_caller]
                fn at(self) -> std::ops::RangeInclusive<usize> {
                    let (start, end) = self.into_inner();
                    start.at()..=end.at()
                }
            }
        )*
    };
}

signed!(i8, i16, i32, i64, isize);

macro_rules! unsigned {
    ($($t:ty),*) => {
        $(
            impl At for $t {
                type Out = usize;
                #[inline(always)]
                fn at(self) -> usize {
                    self as usize
                }
            }

            impl At for std::ops::Range<$t> {
                type Out = std::ops::Range<usize>;
                #[inline]
                fn at(self) -> std::ops::Range<usize> {
                    std::ops::Range { start: self.start.at(), end: self.end.at() }
                }
            }

            impl At for std::ops::RangeFrom<$t> {
                type Out = std::ops::RangeFrom<usize>;
                #[inline]
                fn at(self) -> std::ops::RangeFrom<usize> {
                    self.start.at()..
                }
            }
        )*
    };
}

unsigned!(u8, u16, u32, u64, usize);

/// **Anything that is not a number goes through untouched** - a map's key, most
/// of all. `&T` covers `&str`, `&String` and a reference to any key type, which
/// is the shape Rust's `Index` for a map wants anyway.
impl<'a, T: ?Sized> At for &'a T {
    type Out = &'a T;
    fn at(self) -> &'a T {
        self
    }
}

/// The emitted spelling: `xs[nikaia_std::index::at(i)]`.
///
/// `#[track_caller]`, so a negative index is reported at the line that wrote it -
/// see [`out_of_bounds`].
#[inline(always)]
#[track_caller]
pub fn at<I: At>(index: I) -> I::Out {
    index.at()
}

/// **A part as a place** (ADR-views-v5 D11, #1209): `v[a..<b].sort()`. The
/// output type is written out, so a method on the part resolves while the
/// bounds' integer type is still open (`let a = 3` in Rust is `{integer}`
/// until the end of the function); [`at`]'s `I::Out` is not known then.
#[inline(always)]
#[track_caller]
pub fn part<I: At<Out = std::ops::Range<usize>>>(index: I) -> std::ops::Range<usize> {
    index.at()
}

/// [`part`] from a position to the end: `v[a..<v.len()]`.
#[inline(always)]
#[track_caller]
pub fn part_from<I: At<Out = std::ops::RangeFrom<usize>>>(index: I) -> std::ops::RangeFrom<usize> {
    index.at()
}

/// [`part`] with its end included: `v[a..=b]`.
#[inline(always)]
#[track_caller]
pub fn part_through<I: At<Out = std::ops::RangeInclusive<usize>>>(
    index: I,
) -> std::ops::RangeInclusive<usize> {
    index.at()
}

/// **A read through the brackets answers what the container can promise**
/// ([ADR-collections-v4](../../../docs/specification/adr/adr-collections-v4.md) D15).
///
/// One trait with an **output type per container**, which is the same
/// arrangement [`Set`] has and for the same reason: this emitter does not know
/// types ([ADR-grammar-lowering-v1](../../../docs/specification/adr/adr-grammar-lowering-v1.md) D2), so it
/// writes the same three tokens for a map and for a sequence and the language
/// below picks.
///
/// And what each can promise is different. A **sequence** has a `T` at every
/// index it has at all, and an index it does not have is the program's own
/// arithmetic gone wrong — [Part III A.2](../../../docs/specification/30-nikaia-tooling.md)'s
/// abort, kept (D3). A **map** has a `V` only where the key is, so what it
/// answers is a `T?`: *there is nothing there* is data about the world, not a
/// bug in the program, and a program that knows better says so with `??` (D1).
pub trait Get<K> {
    type Out<'a>
    where
        Self: 'a;

    fn get(&self, key: K) -> Self::Out<'_>;
}

/// **A sequence is indexed by a number or sliced by a range**, and one impl
/// covers both: `SliceIndex` already tells them apart in the language below —
/// its `Output` is the element for a number and a run of them for a range —
/// which is what keeps `xs[0]` and `xs[a..<b]` one rule here as they are one
/// rule in the source.
impl<V, I> Get<I> for Vec<V>
where
    // **`'static` on the index**, which costs nothing and is what lets the
    // output mention `I::Output` without the index's own lifetime leaking into
    // the trait: a sequence is read at a number or sliced at a range of them,
    // and both of those own everything they are.
    I: std::slice::SliceIndex<[V]> + 'static,
{
    type Out<'a>
        = &'a I::Output
    where
        Self: 'a;

    /// `#[track_caller]`, so an index past the end is reported at the line that
    /// wrote it rather than inside this file.
    #[track_caller]
    fn get(&self, key: I) -> &I::Output {
        &self[key]
    }
}

/// **A block's list is indexed as a `Vec` is** (ADR-327 D4, #490): a
/// number or a range, through the run it derefs to.
impl<V, I> Get<I> for crate::block::List<V>
where
    I: std::slice::SliceIndex<[V]> + 'static,
{
    type Out<'a>
        = &'a I::Output
    where
        Self: 'a;

    #[track_caller]
    fn get(&self, key: I) -> &I::Output {
        &self.as_slice()[key]
    }
}

impl<V, I, const N: usize> Get<I> for [V; N]
where
    // **`'static` on the index**, which costs nothing and is what lets the
    // output mention `I::Output` without the index's own lifetime leaking into
    // the trait: a sequence is read at a number or sliced at a range of them,
    // and both of those own everything they are.
    I: std::slice::SliceIndex<[V]> + 'static,
{
    type Out<'a>
        = &'a I::Output
    where
        Self: 'a;

    #[track_caller]
    fn get(&self, key: I) -> &I::Output {
        &self[key]
    }
}

/// **A run of elements, which is what a `&[T]` is**
/// ([ADR-179](../../../docs/specification/adr/adr-179.md) D1).
///
/// The same body the two above have, and it has to be written a third time
/// because `[V]` is neither a `Vec<V>` nor a `[V; N]` to the language below —
/// a blanket impl over `SliceIndex` would overlap with the map's. What a
/// `const` holds is this one: `const ROWS: &[Row] = &[…];` reaches `Get`
/// through the `&'b T` impl further down, whose `T` is `[Row]`.
impl<V, I> Get<I> for [V]
where
    I: std::slice::SliceIndex<[V]> + 'static,
{
    type Out<'a>
        = &'a I::Output
    where
        Self: 'a;

    #[track_caller]
    fn get(&self, key: I) -> &I::Output {
        &self[key]
    }
}

/// **Text is sliced by a range** and never indexed by a number: a byte of
/// UTF-8 is not a character, which is why Part I 2.2 has no such read.
/// **A `Bytes` is read as a run of bytes** (ADR-320 D7): `b[i]` is a `u8`,
/// `b[a..<b]` a run of them, and an index outside stops the program as a
/// list's does.
impl<I> Get<I> for crate::bytes::Bytes
where
    I: std::slice::SliceIndex<[u8]> + 'static,
{
    type Out<'a>
        = &'a I::Output
    where
        Self: 'a;

    #[track_caller]
    fn get(&self, key: I) -> &I::Output {
        &self.as_slice()[key]
    }
}

/// **A cut of text stops the program in the language's words** (ADR-320 D5):
/// a bound past the end, or one inside a scalar, is said as a byte position of
/// the text, not as the language below's *byte index is not a char boundary*.
pub trait TextCut {
    /// The byte positions the cut starts and ends at, an open end as `None`.
    fn bounds(&self) -> (usize, Option<usize>);
}

impl TextCut for std::ops::Range<usize> {
    fn bounds(&self) -> (usize, Option<usize>) {
        (self.start, Some(self.end))
    }
}

impl TextCut for std::ops::RangeFrom<usize> {
    fn bounds(&self) -> (usize, Option<usize>) {
        (self.start, None)
    }
}

impl TextCut for std::ops::RangeTo<usize> {
    fn bounds(&self) -> (usize, Option<usize>) {
        (0, Some(self.end))
    }
}

impl TextCut for std::ops::RangeInclusive<usize> {
    fn bounds(&self) -> (usize, Option<usize>) {
        (*self.start(), Some(self.end().saturating_add(1)))
    }
}

impl TextCut for std::ops::RangeFull {
    fn bounds(&self) -> (usize, Option<usize>) {
        (0, None)
    }
}

/// Checks a cut of `text` and stops the program where it falls outside the
/// text, inside a scalar, or ends before it starts.
#[inline]
#[track_caller]
fn text_cut<I: TextCut>(text: &str, key: &I) {
    let (start, end) = key.bounds();
    let end_at = end.unwrap_or(text.len());
    if start > text.len() || end_at > text.len() || start > end_at {
        text_cut_outside(start, end_at, text.len())
    }
    if !text.is_char_boundary(start) {
        text_cut_inside(start)
    }
    if !text.is_char_boundary(end_at) {
        text_cut_inside(end_at)
    }
}

#[cold]
#[inline(never)]
#[track_caller]
fn text_cut_outside(start: usize, end: usize, len: usize) -> ! {
    panic!("the cut {start}..<{end} is outside the text, which has {len} bytes")
}

#[cold]
#[inline(never)]
#[track_caller]
fn text_cut_inside(at: usize) -> ! {
    panic!(
        "byte position {at} is inside a scalar of the text: cut it at a position it handed out, or through `.bytes`"
    )
}

impl<I> Get<I> for str
where
    I: std::slice::SliceIndex<str> + TextCut + 'static,
{
    type Out<'a>
        = &'a I::Output
    where
        Self: 'a;

    #[track_caller]
    fn get(&self, key: I) -> &I::Output {
        text_cut(self, &key);
        &self[key]
    }
}

impl<I> Get<I> for String
where
    I: std::slice::SliceIndex<str> + TextCut + 'static,
{
    type Out<'a>
        = &'a I::Output
    where
        Self: 'a;

    #[track_caller]
    fn get(&self, key: I) -> &I::Output {
        text_cut(self, &key);
        &self.as_str()[key]
    }
}

/// **A block's text is sliced as a `String` is** (ADR-327 D4, #490).
impl<I> Get<I> for crate::block::Text
where
    I: std::slice::SliceIndex<str> + TextCut + 'static,
{
    type Out<'a>
        = &'a I::Output
    where
        Self: 'a;

    #[track_caller]
    fn get(&self, key: I) -> &I::Output {
        text_cut(self, &key);
        &self.as_str()[key]
    }
}

/// **A view of a container reads like the container**, because this emitter
/// writes `get(&x, …)` whether `x` is owned or already a view
/// ([ADR-grammar-lowering-v1](../../../docs/specification/adr/adr-grammar-lowering-v1.md) D2) — so a `&&str`
/// arrives here and has to answer what a `&str` would.
///
/// **The answer is tied to the inner reference and not to this borrow**, which
/// is the whole of what this impl has to get right: `&dna[a..<b]` on a
/// `dna: &str` parameter is a view of what `dna` points at, and answering with
/// the lifetime of the `&dna` the emitter wrote would make it a view of a local
/// — *cannot return value referencing function parameter*, about a file nobody
/// wrote ([Part III C.1](../../../docs/specification/30-nikaia-tooling.md)).
impl<'b, K, T> Get<K> for &'b T
where
    T: Get<K> + ?Sized,
{
    type Out<'a>
        = T::Out<'b>
    where
        Self: 'a;

    #[track_caller]
    fn get(&self, key: K) -> Self::Out<'_> {
        let inner: &'b T = self;
        inner.get(key)
    }
}

/// **A container a function was lent to change reads like the container**
/// ([ADR-270](../../../docs/specification/adr/adr-270.md) D8 step 1): a
/// `mut out: Vec[u32]` parameter is a `&mut Vec<u32>` in the language below,
/// and the emitter writes `get(&out, …)` for it as for any other - so a
/// `&&mut Vec<u32>` arrives here. Before this, `out[i]` on such a parameter was
/// *the trait `Get<_>` is not implemented for `&mut Vec<u32>`*, about a file
/// nobody wrote.
impl<K, T> Get<K> for &mut T
where
    T: Get<K> + ?Sized,
{
    type Out<'a>
        = T::Out<'a>
    where
        Self: 'a;

    #[inline(always)]
    #[track_caller]
    fn get(&self, key: K) -> Self::Out<'_> {
        (**self).get(key)
    }
}

/// **A `Shared[T]` reads like the `T` it hands out** (Part I 6.2: a shared
/// value is read through, never changed): the emitter writes `get(&s, …)` for
/// a `Shared[Vec[i64]]` as for the list itself, and a `Shared` is an `Rc` or,
/// where it crosses threads, an `Arc` in the language below. Before this,
/// `s[1]` was *the trait `Get<_>` is not implemented for `Rc<Vec<i64>>`*,
/// about a file nobody wrote (#2965).
impl<K, T> Get<K> for std::rc::Rc<T>
where
    T: Get<K> + ?Sized,
{
    type Out<'a>
        = T::Out<'a>
    where
        Self: 'a;

    #[inline(always)]
    #[track_caller]
    fn get(&self, key: K) -> Self::Out<'_> {
        (**self).get(key)
    }
}

/// The `Arc` twin of the `Rc` impl above: a `Shared[T]` that crosses threads.
impl<K, T> Get<K> for std::sync::Arc<T>
where
    T: Get<K> + ?Sized,
{
    type Out<'a>
        = T::Out<'a>
    where
        Self: 'a;

    #[inline(always)]
    #[track_caller]
    fn get(&self, key: K) -> Self::Out<'_> {
        (**self).get(key)
    }
}

/// What a **map** read answers, before the `*` the emitter writes around every
/// read takes it apart ([ADR-collections-v4](../../../docs/specification/adr/adr-collections-v4.md)
/// D17).
///
/// A sequence read has to be a **value** — `return xs[at]` on a `-> i64` is the
/// shape that says so — and a map read has to be an **option**. One trait
/// cannot answer both unless the caller writes the same thing for each, so the
/// caller writes `*`: for a sequence that is the element in its place, and for
/// a map it is this, whose `Deref` hands back the option.
pub struct Found<'a, V>(Option<&'a V>);

impl<'a, V> std::ops::Deref for Found<'a, V> {
    type Target = Option<&'a V>;

    fn deref(&self) -> &Option<&'a V> {
        &self.0
    }
}

impl<K, Q, V, S> Get<&Q> for crate::hash::HashMap<K, V, S>
where
    K: std::cmp::Eq + std::hash::Hash + std::borrow::Borrow<Q>,
    Q: std::cmp::Eq + std::hash::Hash + ?Sized,
    S: std::hash::BuildHasher,
{
    type Out<'a>
        = Found<'a, V>
    where
        Self: 'a;

    fn get(&self, key: &Q) -> Found<'_, V> {
        Found(crate::hash::HashMap::get(self, key))
    }
}

impl<K, Q, V> Get<&Q> for std::collections::BTreeMap<K, V>
where
    K: Ord + std::borrow::Borrow<Q>,
    Q: Ord + ?Sized,
{
    type Out<'a>
        = Found<'a, V>
    where
        Self: 'a;

    fn get(&self, key: &Q) -> Found<'_, V> {
        Found(std::collections::BTreeMap::get(self, key))
    }
}

/// **Text of either kind read out of a map keyed by text of its own**
/// (ADR-text-representation-v2 D14): a name both kinds of text flow into is lent to the brackets
/// as it is lent anywhere, and looked up as the `str` it holds.
impl<V, S> Get<&crate::either_text::EitherText<'_>> for crate::hash::HashMap<String, V, S>
where
    S: std::hash::BuildHasher,
{
    type Out<'a>
        = Found<'a, V>
    where
        Self: 'a;

    fn get(&self, key: &crate::either_text::EitherText<'_>) -> Found<'_, V> {
        Found(crate::hash::HashMap::get(self, key.as_str()))
    }
}

impl<V> Get<&crate::either_text::EitherText<'_>> for std::collections::BTreeMap<String, V> {
    type Out<'a>
        = Found<'a, V>
    where
        Self: 'a;

    fn get(&self, key: &crate::either_text::EitherText<'_>) -> Found<'_, V> {
        Found(std::collections::BTreeMap::get(self, key.as_str()))
    }
}

/// The same in a map keyed by a block's text (#490), which borrows as the
/// `str` it holds.
impl<V, S> Get<&crate::either_text::EitherText<'_>>
    for crate::hash::HashMap<crate::block::Text, V, S>
where
    S: std::hash::BuildHasher,
{
    type Out<'a>
        = Found<'a, V>
    where
        Self: 'a;

    fn get(&self, key: &crate::either_text::EitherText<'_>) -> Found<'_, V> {
        Found(crate::hash::HashMap::get(self, key.as_str()))
    }
}

impl<V> Get<&crate::either_text::EitherText<'_>>
    for std::collections::BTreeMap<crate::block::Text, V>
{
    type Out<'a>
        = Found<'a, V>
    where
        Self: 'a;

    fn get(&self, key: &crate::either_text::EitherText<'_>) -> Found<'_, V> {
        Found(std::collections::BTreeMap::get(self, key.as_str()))
    }
}

/// What a key is looked up as.
pub trait AsKey {
    type Q: ?Sized;
    fn as_key(&self) -> &Self::Q;
}

macro_rules! keyed_by_value {
    ($($t:ty),*) => {
        $(
            impl AsKey for $t {
                type Q = $t;
                fn as_key(&self) -> &$t {
                    self
                }
            }
        )*
    };
}

keyed_by_value!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, char, bool, String
);

impl<T: ?Sized> AsKey for &T {
    type Q = T;
    fn as_key(&self) -> &T {
        self
    }
}

/// **Text looked up among views of text** (#659): a key of its own, a view, or
/// a reference to either, as the `str` every key of text borrows as.
///
/// Through [`AsText`], not `AsRef<str>` (#3773): `AsRef`'s impls are std's and
/// stay calls at opt-level 0 (`<&T as AsRef>` calls `<str as AsRef>`), while
/// each `AsText` step is `#[inline(always)]`, so a view of text costs what
/// `&*s` costs and a `String` what `s.as_str()` costs. At opt-level 3 the
/// forms are one function.
#[inline(always)]
pub fn as_text<T: AsText + ?Sized>(key: &T) -> &str {
    key.as_text()
}

/// **Text a key reads as** (#3773): every Rust type a text of the language
/// lowers to, and references of them, each step inlined.
pub trait AsText {
    /// The `str` the text holds.
    fn as_text(&self) -> &str;
}

impl AsText for str {
    #[inline(always)]
    fn as_text(&self) -> &str {
        self
    }
}

impl AsText for String {
    #[inline(always)]
    fn as_text(&self) -> &str {
        self.as_str()
    }
}

impl AsText for crate::block::Text {
    #[inline(always)]
    fn as_text(&self) -> &str {
        self
    }
}

impl AsText for std::borrow::Cow<'_, str> {
    #[inline(always)]
    fn as_text(&self) -> &str {
        match self {
            std::borrow::Cow::Borrowed(text) => text,
            std::borrow::Cow::Owned(text) => text.as_str(),
        }
    }
}

impl AsText for Box<str> {
    #[inline(always)]
    fn as_text(&self) -> &str {
        self
    }
}

impl AsText for std::rc::Rc<str> {
    #[inline(always)]
    fn as_text(&self) -> &str {
        self
    }
}

impl AsText for std::sync::Arc<str> {
    #[inline(always)]
    fn as_text(&self) -> &str {
        self
    }
}

impl<T: AsText + ?Sized> AsText for &T {
    #[inline(always)]
    fn as_text(&self) -> &str {
        (**self).as_text()
    }
}

impl<T: AsText + ?Sized> AsText for &mut T {
    #[inline(always)]
    fn as_text(&self) -> &str {
        (**self).as_text()
    }
}

/// The emitted spelling: `nikaia_std::index::get(&m, nikaia_std::index::at(k))`.
#[track_caller]
pub fn get<T, K>(target: &T, key: K) -> T::Out<'_>
where
    T: Get<K> + ?Sized,
{
    target.get(key)
}

/// **A place of a `mut` container, lent for change** (#816): what
/// `let mut x = m[k] ?? continue` binds - a mutable view of the entry, not a
/// copy (ADR-text-representation-v2 D7). A map answers `Option<&mut V>`; a list of options
/// answers the `Option<&mut T>` inside the element.
pub trait GetMut<K> {
    type Out<'a>
    where
        Self: 'a;

    fn get_mut(&mut self, key: K) -> Self::Out<'_>;
}

impl<K, Q, V, S> GetMut<&Q> for crate::hash::HashMap<K, V, S>
where
    K: std::cmp::Eq + std::hash::Hash + std::borrow::Borrow<Q>,
    Q: std::cmp::Eq + std::hash::Hash + ?Sized,
    S: std::hash::BuildHasher,
{
    type Out<'a>
        = Option<&'a mut V>
    where
        Self: 'a;

    fn get_mut(&mut self, key: &Q) -> Option<&mut V> {
        crate::hash::HashMap::get_mut(self, key)
    }
}

impl<K, Q, V> GetMut<&Q> for std::collections::BTreeMap<K, V>
where
    K: Ord + std::borrow::Borrow<Q>,
    Q: Ord + ?Sized,
{
    type Out<'a>
        = Option<&'a mut V>
    where
        Self: 'a;

    fn get_mut(&mut self, key: &Q) -> Option<&mut V> {
        std::collections::BTreeMap::get_mut(self, key)
    }
}

impl<V> GetMut<usize> for Vec<Option<V>> {
    type Out<'a>
        = Option<&'a mut V>
    where
        Self: 'a;

    #[track_caller]
    fn get_mut(&mut self, key: usize) -> Option<&mut V> {
        self[key].as_mut()
    }
}

/// A block's list of optional values, as a `Vec`'s (#490).
impl<V> GetMut<usize> for crate::block::List<Option<V>> {
    type Out<'a>
        = Option<&'a mut V>
    where
        Self: 'a;

    #[track_caller]
    fn get_mut(&mut self, key: usize) -> Option<&mut V> {
        self[key].as_mut()
    }
}

/// The emitted spelling: `nikaia_std::index::get_mut(&mut m, nikaia_std::index::at(k))`.
#[track_caller]
pub fn get_mut<T, K>(target: &mut T, key: K) -> T::Out<'_>
where
    T: GetMut<K> + ?Sized,
{
    target.get_mut(key)
}

/// What `??` does, once the left of it may be a **view into a container**
/// ([ADR-collections-v4](../../../docs/specification/adr/adr-collections-v4.md) D15).
///
/// A map read answers `Option<&V>`, because the value reached is the map's and
/// copying it is never something a compiler does on its own
/// ([ADR-tether-v1](../../../docs/specification/adr/adr-tether-v1.md) D3). But the fallback
/// is written as the value it stands for — `m[k] ?? 0` — so the two sides do
/// not have the same type, and `unwrap_or_else` cannot join them.
///
/// **Two impls, and the language below picks**, which is the same arrangement
/// [`Get`] has. They do not overlap: one is `Or<T> for Option<T>` and the other
/// `Or<T> for Option<&T>`, and a `T` is never a `&T`.
///
/// `T: Copy` on the second and not `Clone`: a copy of a number is what
/// `m[k] ?? 0` means, and a **clone** of a `String` is an allocation the
/// program did not write ([ADR-tether-v1](../../../docs/specification/adr/adr-tether-v1.md)
/// D5). Where the value does not copy, the fallback has to be a view too — or
/// the program says `.to_owned()`, which is the same sentence that section has
/// everywhere else.
pub trait Or<T> {
    fn or(self, fallback: impl FnOnce() -> T) -> T;
}

impl<T> Or<T> for Option<T> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> T) -> T {
        match self {
            Some(value) => value,
            None => fallback(),
        }
    }
}

impl<T: Copy> Or<T> for Option<&T> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> T) -> T {
        match self {
            Some(value) => *value,
            None => fallback(),
        }
    }
}

/// **A view of an optional copy value** is read as the copy, as a view of a
/// copy value is: `for x in xs { x ?? -1 }` over a `Vec[i64?]` binds each `x`
/// as `&Option<i64>`, which no `Or` took - `rustc` refused the file (#312).
impl<T: Copy> Or<T> for &Option<T> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> T) -> T {
        match *self {
            Some(value) => value,
            None => fallback(),
        }
    }
}

/// **A view of an optional value that does not copy, with a view after
/// `??`** (#2588): a `b` bound by a pattern over a `ref` value is
/// `&Option<B>`, and `let o: ref B = b ?? a` answers the view either side is.
/// Apart from the impl above: that one answers a `T`, this one a `&T`.
impl<'a, T> Or<&'a T> for &'a Option<T> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a T) -> &'a T {
        match self {
            Some(value) => value,
            None => fallback(),
        }
    }
}

/// **A list view, with an empty list after `??`** (#812): `x?.items ?? []`
/// answers the slice, and `&[][..]` is as static as a text literal.
impl<'a, T> Or<&'a [T]> for Option<&'a Vec<T>> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a [T]) -> &'a [T] {
        match self {
            Some(value) => value.as_slice(),
            None => fallback(),
        }
    }
}

impl<'a, T> Or<&'a [T]> for &'a Option<Vec<T>> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a [T]) -> &'a [T] {
        match self {
            Some(value) => value,
            None => fallback(),
        }
    }
}

/// **A map's text, read, with a literal after `??`**
/// ([ADR-collections-v4](../../../docs/specification/adr/adr-collections-v4.md) D38): the map hands
/// out its `String` by reference and the literal is a `&str`, so what the two
/// can both be is a view of text - with nothing copied and nothing allocated.
impl<'a> Or<&'a str> for Option<&'a String> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a str) -> &'a str {
        match self {
            Some(value) => value.as_str(),
            None => fallback(),
        }
    }
}

/// **A map of held text views, read, with a literal after `??`**
/// (ADR-tether-v1 D12): a map or list of views that drops entries holds each
/// view as a `Held`, which reads as text, so what it and the literal can both
/// be is a view of text, as a map's `String` is (ADR-collections-v4 D38).
impl<'a> Or<&'a str> for Option<&'a crate::tether::Held> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a str) -> &'a str {
        match self {
            Some(held) => held,
            None => fallback(),
        }
    }
}

/// **A list's optional text, read, with a literal after `??`** (#342,
/// ADR-279 D12): the list keeps its `String`, so the read is lent -
/// `get(&ys, 1)` - and what it and the literal can both be is a view of text,
/// as a map's is (ADR-collections-v4 D38).
impl<'a> Or<&'a str> for &'a Option<String> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a str) -> &'a str {
        match self {
            Some(value) => value,
            None => fallback(),
        }
    }
}

/// **A list's optional text of either kind, read, with a literal after
/// `??`** (ADR-text-representation-v2 D14, #3187): a `String?` both kinds
/// flow into is an `Option<EitherText>`, which reads as text, so what it and
/// the literal can both be is a view of text, as a `String`'s is.
impl<'a> Or<&'a str> for &'a Option<crate::either_text::EitherText<'_>> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a str) -> &'a str {
        match self {
            Some(value) => value,
            None => fallback(),
        }
    }
}

/// The same for a map's value of either kind, handed out by reference.
impl<'a> Or<&'a str> for Option<&'a crate::either_text::EitherText<'_>> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a str) -> &'a str {
        match self {
            Some(text) => text,
            None => fallback(),
        }
    }
}

/// **A block's text, read, with a literal after `??`**, as a `String`'s
/// (#490): a view of text, nothing copied.
impl<'a> Or<&'a str> for Option<&'a crate::block::Text> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a str) -> &'a str {
        match self {
            Some(text) => text.as_str(),
            None => fallback(),
        }
    }
}

impl<'a> Or<&'a str> for &'a Option<crate::block::Text> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a str) -> &'a str {
        match self {
            Some(value) => value,
            None => fallback(),
        }
    }
}

impl<'a, T> Or<&'a [T]> for Option<&'a crate::block::List<T>> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a [T]) -> &'a [T] {
        match self {
            Some(list) => &list[..],
            None => fallback(),
        }
    }
}

impl<'a, T> Or<&'a [T]> for &'a Option<crate::block::List<T>> {
    #[inline(always)]
    fn or(self, fallback: impl FnOnce() -> &'a [T]) -> &'a [T] {
        match self {
            Some(value) => value,
            None => fallback(),
        }
    }
}

/// **A map's tuple that holds text, with a tuple of literals after `??`**
/// (#846, #848): `let (s, n) = m.get(k) ?? ("", 0)` over a map of
/// `(String, i64)`. The map keeps the tuple, so the read is lent, and what the
/// tuple and the literal tuple can both be is a tuple of views of text and the
/// copy values, as for a lone text (ADR-collections-v4 D38). Nothing is copied. One impl
/// per arity (2, 3) and text position; a position is `String` (a view) or a
/// `Copy` parameter (copied).
macro_rules! or_tuple {
    ($( [$($g:ident),*] ($($x:ident: $own:ty => $view:ty = $conv:expr),+) ;)+) => {$(
        impl<'a, $($g: Copy),*> Or<($($view,)+)> for Option<&'a ($($own,)+)> {
            #[inline(always)]
            fn or(self, fallback: impl FnOnce() -> ($($view,)+)) -> ($($view,)+) {
                match self {
                    Some(($($x,)+)) => ($($conv,)+),
                    None => fallback(),
                }
            }
        }
    )+};
}

or_tuple! {
    [B] (a: String => &'a str = a.as_str(), b: B => B = *b);
    [A] (a: A => A = *a, b: String => &'a str = b.as_str());
    [] (a: String => &'a str = a.as_str(), b: String => &'a str = b.as_str());
    [B, C] (a: String => &'a str = a.as_str(), b: B => B = *b, c: C => C = *c);
    [A, C] (a: A => A = *a, b: String => &'a str = b.as_str(), c: C => C = *c);
    [A, B] (a: A => A = *a, b: B => B = *b, c: String => &'a str = c.as_str());
    [C] (a: String => &'a str = a.as_str(), b: String => &'a str = b.as_str(), c: C => C = *c);
    [B] (a: String => &'a str = a.as_str(), b: B => B = *b, c: String => &'a str = c.as_str());
    [A] (a: A => A = *a, b: String => &'a str = b.as_str(), c: String => &'a str = c.as_str());
    [] (a: String => &'a str = a.as_str(), b: String => &'a str = b.as_str(), c: String => &'a str = c.as_str());
    // The same over a block's text (#490), the `String` of a program.
    [B] (a: crate::block::Text => &'a str = a.as_str(), b: B => B = *b);
    [A] (a: A => A = *a, b: crate::block::Text => &'a str = b.as_str());
    [] (a: crate::block::Text => &'a str = a.as_str(), b: crate::block::Text => &'a str = b.as_str());
    [B, C] (a: crate::block::Text => &'a str = a.as_str(), b: B => B = *b, c: C => C = *c);
    [A, C] (a: A => A = *a, b: crate::block::Text => &'a str = b.as_str(), c: C => C = *c);
    [A, B] (a: A => A = *a, b: B => B = *b, c: crate::block::Text => &'a str = c.as_str());
    [C] (a: crate::block::Text => &'a str = a.as_str(), b: crate::block::Text => &'a str = b.as_str(), c: C => C = *c);
    [B] (a: crate::block::Text => &'a str = a.as_str(), b: B => B = *b, c: crate::block::Text => &'a str = c.as_str());
    [A] (a: A => A = *a, b: crate::block::Text => &'a str = b.as_str(), c: crate::block::Text => &'a str = c.as_str());
    [] (a: crate::block::Text => &'a str = a.as_str(), b: crate::block::Text => &'a str = b.as_str(), c: crate::block::Text => &'a str = c.as_str());
}

/// The emitted spelling: `nikaia_std::index::or(value, || fallback)`.
///
/// A **free function** and not a method, because `Option` has an inherent `or`
/// of its own and an inherent method wins over a trait's.
#[inline(always)]
pub fn or<S, T>(value: S, fallback: impl FnOnce() -> T) -> T
where
    S: Or<T>,
{
    value.or(fallback)
}

/// **A read of a map whose values are `T?` is one `T?`**
/// ([ADR-collections-v4](../../../docs/specification/adr/adr-collections-v4.md) D25): the map answers
/// `Option<&Option<T>>`, and a stored `None` and an absent key are both
/// `None` here. Still a view of what the map keeps: nothing is copied.
pub fn flat<T>(read: Option<&Option<T>>) -> Option<&T> {
    read.and_then(Option::as_ref)
}

/// What `??` does where the fallback **may be absent too** (Part I 3.5): the
/// first that has a value, and an option still. `m[k] ?? maybe` reads the map
/// as `Option<&V>` beside an `Option<V>`, which `or_else` cannot join - and
/// written as a method after the read, the read's `*` took the whole chain
/// (found moving `sharing`'s classes into Nikaia, #125). The same two shapes
/// as [`Or`], and the same `T: Copy` on the view.
pub trait OrMaybe<T> {
    fn or_maybe(self, fallback: impl FnOnce() -> Option<T>) -> Option<T>;
}

impl<T> OrMaybe<T> for Option<T> {
    fn or_maybe(self, fallback: impl FnOnce() -> Option<T>) -> Option<T> {
        self.or_else(fallback)
    }
}

impl<T: Copy> OrMaybe<T> for Option<&T> {
    fn or_maybe(self, fallback: impl FnOnce() -> Option<T>) -> Option<T> {
        self.copied().or_else(fallback)
    }
}

/// The emitted spelling: `nikaia_std::index::or_maybe(value, || fallback)`.
pub fn or_maybe<S, T>(value: S, fallback: impl FnOnce() -> Option<T>) -> Option<T>
where
    S: OrMaybe<T>,
{
    value.or_maybe(fallback)
}

/// **A write through the brackets is not an index**, and that is what this
/// exists to say ([ADR-080](../../../docs/specification/adr/adr-080.md) D2).
///
/// `scores["Player1"] = 100` on a map used to lower to an indexed assignment,
/// and Rust's `Index` for a map is over anything the key **borrows** as — so
/// indexing a `HashMap<K, V>` with a `&str` leaves `K` unpinned and the program
/// failed with
///
/// ```text
/// error[E0282]: type annotations needed for
///               `HashMap<_, i32, BuildHasherDefault<FxHasher>>`
/// ```
///
/// naming `TrustedMap`, `BuildHasherDefault<FxHasher>` and a type parameter `K`:
/// three spellings the program never wrote, which is Part III C.1's class at its
/// worst. `insert` takes `K` by value and pins it exactly, and a sequence's
/// write is still an indexed assignment — so the two are one trait for the same
/// reason `At` above is one: **this emitter does not know types** (ADR-grammar-lowering-v1 D2),
/// and a rule applied everywhere cannot be applied to the wrong container.
pub trait Set<K, V> {
    fn set(&mut self, key: K, value: V);
}

impl<V> Set<usize, V> for Vec<V> {
    #[track_caller]
    fn set(&mut self, key: usize, value: V) {
        self[key] = value;
    }
}

/// A block's list is written in place as a `Vec` is (#490).
impl<V> Set<usize, V> for crate::block::List<V> {
    #[track_caller]
    fn set(&mut self, key: usize, value: V) {
        self[key] = value;
    }
}

/// An `Array[T, N]` is written in place the same way: `xs[1] = 5`.
impl<V, const N: usize> Set<usize, V> for [V; N] {
    #[track_caller]
    fn set(&mut self, key: usize, value: V) {
        self[key] = value;
    }
}

/// A changeable run, `mut xs: Array[T]` lowered to `&mut [T]`, is written in
/// place too ([ADR-views-v5](../../../docs/specification/adr/adr-views-v5.md)
/// D11, #1209).
impl<V> Set<usize, V> for [V] {
    #[track_caller]
    fn set(&mut self, key: usize, value: V) {
        self[key] = value;
    }
}

/// The write of the same: `out[i] = x` on a `mut out: Vec[u32]` parameter is
/// `set(&mut out, …)` on what is already a `&mut Vec<u32>`.
impl<K, V, T> Set<K, V> for &mut T
where
    T: Set<K, V> + ?Sized,
{
    #[inline(always)]
    #[track_caller]
    fn set(&mut self, key: K, value: V) {
        (**self).set(key, value);
    }
}

impl<K, V, S> Set<K, V> for crate::hash::HashMap<K, V, S>
where
    K: std::cmp::Eq + std::hash::Hash,
    S: std::hash::BuildHasher,
{
    fn set(&mut self, key: K, value: V) {
        self.insert(key, value);
    }
}

impl<K, V> Set<K, V> for std::collections::BTreeMap<K, V>
where
    K: Ord,
{
    fn set(&mut self, key: K, value: V) {
        self.insert(key, value);
    }
}

/// The emitted spelling: `nikaia_std::index::set(&mut m, nikaia_std::index::at(k), v)`.
///
/// `#[track_caller]`, so a write past the end of a sequence is reported at the
/// line that wrote it, the same as a read.
#[track_caller]
pub fn set<T, K, V>(target: &mut T, key: K, value: V)
where
    T: Set<K, V> + ?Sized,
{
    target.set(key, value);
}

/// **Where a cut lies in the text it was cut from** (ADR-text-representation-v2 D32,
/// #1589): its first byte and the byte after its last, found by where its
/// bytes are, so any form the cut was written in (`line[a..]`, `line.trim()`)
/// is read the same. The borrow ends here, and the text can then be given.
#[inline]
pub fn cut_span<W: AsRef<str> + ?Sized, P: AsRef<str> + ?Sized>(
    whole: &W,
    part: &P,
) -> (usize, usize) {
    let whole = whole.as_ref();
    let part = part.as_ref();
    let start = part.as_ptr() as usize - whole.as_ptr() as usize;
    debug_assert!(start + part.len() <= whole.len());
    (start, start + part.len())
}

/// **Text a changed cut is given** (ADR-text-representation-v2 D32, #1589): owned text
/// gives its buffer, cut down to the span in place; a view is copied, since
/// it is not ours to give.
pub trait GivenText {
    fn given(self, span: (usize, usize)) -> crate::block::Text;
    /// The whole text, in its own buffer where it owns one (D4).
    fn given_whole(self) -> crate::block::Text;
}

impl GivenText for crate::block::Text {
    #[inline]
    fn given(mut self, (start, end): (usize, usize)) -> crate::block::Text {
        self.keep_only(start, end);
        self
    }

    #[inline]
    fn given_whole(self) -> crate::block::Text {
        self
    }
}

impl GivenText for std::string::String {
    #[inline]
    fn given(self, span: (usize, usize)) -> crate::block::Text {
        crate::block::Text::from(self).given(span)
    }

    #[inline]
    fn given_whole(self) -> crate::block::Text {
        crate::block::Text::from(self)
    }
}

impl<T: AsRef<str> + ?Sized> GivenText for &T {
    #[inline]
    fn given(self, (start, end): (usize, usize)) -> crate::block::Text {
        crate::block::Text::from(&self.as_ref()[start..end])
    }

    #[inline]
    fn given_whole(self) -> crate::block::Text {
        crate::block::Text::from(self.as_ref())
    }
}

/// **A given cut's text where it leaves** (ADR-text-representation-v2 D32, #1589):
/// returned, pushed or stored, text that fills less than half its buffer
/// gives the rest back, so a short tail does not hold a long line's memory.
#[inline]
pub fn shrunk(mut text: crate::block::Text) -> crate::block::Text {
    if text.len() < text.capacity() / 2 {
        text.shrink_to_fit();
    }
    text
}

/// `text` cut down to `span`, in its own buffer where it owns one.
#[inline]
pub fn given_cut<G: GivenText>(text: G, span: (usize, usize)) -> crate::block::Text {
    text.given(span)
}
