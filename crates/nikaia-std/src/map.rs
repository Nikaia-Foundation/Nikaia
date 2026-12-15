//! **A map: `std`'s own type over `std`'s own table**, written in Nikaia
//! (`runtime/table.nika`, #3754; ADR-grammar-lowering-v1 D5).
//!
//! Every Nikaia map, keyed or trusted, is this one type. Its table is
//! hashbrown 0.17's `RawTable` written in Nikaia (`runtime::MapTable`), with
//! the hash and the equality chosen here per key type, and otherwise the same
//! calls in the same order `hashbrown`'s `HashTable` made, so a map holds its
//! entries where that map held them and iterates in the same order.
//!
//! **Text keys** (`&str`, `String`, `str` and the other types `text-key`
//! names) are read a word at a time through their pointer: the equality
//! compares the two keys' first and last words (or halves, or bytes, for a
//! key under 8 bytes) and never calls `memcmp`, which Rust's `str` `==`
//! always does; with the fast hasher the hash is the one [`FxHasher`] gives
//! the text, worked out inline for a key of up to 16 bytes. Which keys the map
//! reads, and how, is chosen in Nikaia (`runtime/hash.nika`: `key_words`,
//! `key_hash`, `same_key`), by kind tests the optimiser folds to one branch
//! (ADR-type-kinds-v1 D11, #3546). Every other key, and every key under the
//! keyed hasher, is hashed and compared by its own `Hash` and `Eq`.
//!
//! Keys are not copied into the slot: a view handed in is the view handed
//! back by `keys()` and `drain`.
//!
//! **What is Rust here is the platform layer** (ADR-platform-layer-v1): the
//! glue to Rust's traits (`Iterator`, `Index`, `Clone`, `Debug`, `PartialEq`,
//! `FromIterator`, `Extend`, `IntoIterator`, `Drop`, `Send`, `Sync`) and the
//! borrows of a slot the table hands out as a pointer. Where an element
//! stands, when the table grows and what an erase leaves is the table's, in
//! Nikaia.
//!
//! [`FxHasher`]: crate::hash::FxHasher

use std::borrow::Borrow;
use std::fmt;
use std::hash::{BuildHasher, Hash};
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::block::Where;
use crate::hash::{Fast, Keyed};
use crate::raw::{self, Place};
use crate::runtime;
use crate::runtime::{MapCursor, MapTable};

/// A table from keys to values, with the hasher `S`.
///
/// **Its table is where the map lives** (ADR-327 D19, ADR-pointers-v1 D18):
/// nothing of the place is kept in the map. An operation that may grow it
/// has an `_in` form the emitter tells the place, a type of no size
/// (`insert_in`, `entry_in`, `extend_in`, `with_capacity_and_hasher_in`);
/// the plain form asks the table's address, only where it grows ([`Asked`]).
pub struct HashMap<K, V, S = Keyed> {
    table: MapTable<(K, V)>,
    hash_builder: S,
}

// **A table moves between threads, and is shared, as its elements do**: its
// pointer is the only owner of the slots, as `hashbrown`'s `RawTable` says
// of its own (ADR-pointers-v1 D9 is about a program's pointers; this one is
// `std`'s, behind the map's API). A cursor reads control bytes only.
#[allow(unsafe_code)]
unsafe impl<T: Send> Send for MapTable<T> {}
#[allow(unsafe_code)]
unsafe impl<T: Sync> Sync for MapTable<T> {}
#[allow(unsafe_code)]
unsafe impl Send for MapCursor {}
#[allow(unsafe_code)]
unsafe impl Sync for MapCursor {}

/// The element of bucket `index`, borrowed for as long as the table is.
#[allow(unsafe_code)]
#[inline(always)]
fn slot<K, V>(table: &MapTable<(K, V)>, index: i64) -> &(K, V) {
    // SAFETY: `index` is a full bucket `find` or a cursor answered, and the
    // table, borrowed for the result's life, neither moves nor drops it.
    unsafe { &*table.bucket(index).as_ptr() }
}

/// The element of bucket `index`, changeable for as long as the borrow `'a`
/// the caller holds of the table, `&mut` or the one an `IterMut` holds.
#[allow(unsafe_code)]
#[inline(always)]
fn slot_mut<'a, K, V>(table: &MapTable<(K, V)>, index: i64) -> &'a mut (K, V) {
    // SAFETY: as `slot`; each bucket is handed out once per borrow `'a`.
    unsafe { &mut *table.bucket(index).as_ptr() }
}

/// The bytes from the slot `bucket` to the table's control bytes, which an
/// occupied entry holds in place of the slot (#3905).
#[inline(always)]
fn gap_of<T>(table: &MapTable<T>, bucket: NonNull<T>) -> usize {
    (table.end.as_ptr() as usize).wrapping_sub(bucket.as_ptr() as usize)
}

/// The slot `gap` bytes below the table's control bytes, `gap_of` of it.
/// Wrapping, as the table's `slot` is for a slot of no size, whose address
/// lies below the region.
#[allow(unsafe_code)]
#[inline(always)]
fn at_gap<T>(table: &MapTable<T>, gap: usize) -> NonNull<T> {
    // SAFETY: `gap` is `gap_of` of a slot the table handed out, never null.
    unsafe { NonNull::new_unchecked(table.end.as_ptr().wrapping_byte_sub(gap)) }
}

/// The element of the slot `bucket`, which the table's `find`, `find_or_insert`
/// or `insert` handed out (hashbrown's `Bucket::as_ref`), borrowed for the
/// borrow `'a` the caller holds of the table.
#[allow(unsafe_code)]
#[inline(always)]
fn held<'a, K, V>(bucket: NonNull<(K, V)>) -> &'a (K, V) {
    // SAFETY: `bucket` is a full slot of a table borrowed for `'a`, which
    // neither moves nor drops it while borrowed.
    unsafe { &*bucket.as_ptr() }
}

/// The element of the slot `bucket`, changeable (hashbrown's
/// `Bucket::as_mut`), for the borrow `'a` the caller holds of the table.
#[allow(unsafe_code)]
#[inline(always)]
fn held_mut<'a, K, V>(bucket: NonNull<(K, V)>) -> &'a mut (K, V) {
    // SAFETY: as `held`; the caller's borrow of the table is `&mut`.
    unsafe { &mut *bucket.as_ptr() }
}

// ---------------------------------------------------------------------------
// The hash and the equality
// ---------------------------------------------------------------------------

/// The hash of a stored key: `runtime::key_hash`, a kind test in Nikaia
/// (ADR-type-kinds-v1 D11, #3546), which under the fast hasher hashes a key
/// whose bytes the map reads from them alone, `runtime::hash_bytes`, with no
/// hasher round after it and no length or closing byte before it (#3541);
/// every other key, and every key under another hasher, by `hash_one`. A
/// lookup hashes its key the same way only where the stored type is read
/// too (`runtime::reads_key`), so a stored type the map does not read keeps
/// `hash_one` on both sides. Whether `S` is the fast hasher is a fact about
/// the Rust type handed through (ADR-platform-layer-v1 D2).
#[inline(always)]
fn hash_of<Q: Hash + ?Sized, S: BuildHasher>(hash_builder: &S, key: &Q) -> u64 {
    runtime::key_hash(key, text_key::same::<S, Fast>(), &mut || {
        hash_builder.hash_one(key)
    })
}

/// **Binds `$hash` to `$key`'s hash and `$eq` to "this stored entry's key
/// equals `$key`"** and evaluates `$body` with them. Which key the map reads
/// itself, and how, is decided in Nikaia (`runtime::key_words`,
/// `runtime::same_key`, kind tests, ADR-type-kinds-v1 D11, #3546): a text or
/// byte-run key's length class and words come from one call, before the
/// search, and serve both (#3346): the hash under the fast hasher, where the
/// stored type is read too (`runtime::reads_key`), is mixed from them
/// (`runtime::short_mix`, the value `hash_of` gives a stored key), and each
/// stored key, borrowed as the query's type, is compared with them
/// (`runtime::same_key`), so a lookup branches on the length once and reads
/// the key once. Each class gets a search of its own, with the class a
/// constant in its closure; one closure deciding it per stored key made
/// `HashTable::find` too big for LLVM to inline, and a fold paid a call per
/// row. Every other key (`runtime::TEXT_NONE`) is hashed by `hash_one` and
/// compared by its own `==`.
macro_rules! with_key {
    ($hash_builder:expr, $key:expr, |$hash:ident, $eq:ident| $body:expr) => {{
        let query = $key;
        let hash_builder = $hash_builder;
        let (class, n, first, last) = runtime::key_words(query);
        let fast = text_key::same::<S, Fast>() && runtime::reads_key::<K>();
        match class {
            runtime::TEXT_NONE => {
                // A stored key the map reads hashes by its bytes (`hash_of`),
                // so a query it cannot read could not find it.
                debug_assert!(!fast);
                let $hash = hash_builder.hash_one(query);
                let $eq = |(k, _): &(K, V)| query == k.borrow();
                $body
            }
            runtime::TEXT_WORDS => {
                let $hash = short_hash(fast, n, first, last, || hash_builder.hash_one(query));
                let $eq = |(k, _): &(K, V)| {
                    runtime::same_key(k.borrow(), runtime::TEXT_WORDS, n, first, last)
                };
                $body
            }
            runtime::TEXT_HALVES => {
                let $hash = short_hash(fast, n, first, last, || hash_builder.hash_one(query));
                let $eq = |(k, _): &(K, V)| {
                    runtime::same_key(k.borrow(), runtime::TEXT_HALVES, n, first, last)
                };
                $body
            }
            runtime::TEXT_BYTES => {
                let $hash = short_hash(fast, n, first, last, || hash_builder.hash_one(query));
                let $eq = |(k, _): &(K, V)| {
                    runtime::same_key(k.borrow(), runtime::TEXT_BYTES, n, first, last)
                };
                $body
            }
            runtime::TEXT_EMPTY => {
                let $hash = short_hash(fast, n, first, last, || hash_builder.hash_one(query));
                let $eq =
                    |(k, _): &(K, V)| runtime::same_key(k.borrow(), runtime::TEXT_EMPTY, 0, 0, 0);
                $body
            }
            _ => {
                let $hash = if fast {
                    runtime::key_hash_long(query)
                } else {
                    hash_builder.hash_one(query)
                };
                let $eq = |(k, _): &(K, V)| runtime::same_long_key(query, k.borrow());
                $body
            }
        }
    }};
}

/// A short text or byte-run key's hash: from its words under the fast
/// hasher, else the hasher's own.
#[inline(always)]
fn short_hash(fast: bool, n: i64, first: u64, last: u64, keyed: impl FnOnce() -> u64) -> u64 {
    if fast {
        runtime::short_mix(n, first, last)
    } else {
        keyed()
    }
}

// ---------------------------------------------------------------------------
// The map
// ---------------------------------------------------------------------------

/// A count of the map's API as the table's whole number: what does not fit
/// asks for more than any table holds, and is refused by the table.
#[inline(always)]
fn count(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

/// **Where the build cannot tell a map's place, the address answers**
/// (ADR-327 D19): the plain operations' place, of no size. Asked only where
/// the table grows, it is the place its region is in, or outside for the
/// empty table, whose static group is no place's memory (ADR-pointers-v1
/// D18).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asked;

/// **How an operation that may grow a table is told its place** (ADR-327
/// D19): one of `raw`'s places, known while building, or [`Asked`]. Each
/// calls the table's operation for its place; only [`Asked`] reads
/// anything, and only on the way to a growth.
pub trait Grows: Copy {
    /// The table's `find_or_insert`, room for one more made in this place.
    fn find_or_insert<T>(
        self,
        table: &mut MapTable<T>,
        hash: u64,
        eq: &mut impl FnMut(&T) -> bool,
        hasher: &mut impl FnMut(&T) -> u64,
    ) -> (Option<NonNull<T>>, i64);
    /// The table's `insert`, grown in this place where it must; inlined
    /// (`insert_here`) where `here`, a constant at each call
    /// (`runtime::insert_inlined`).
    fn insert<T>(
        self,
        table: &mut MapTable<T>,
        hash: u64,
        value: T,
        hasher: &mut impl FnMut(&T) -> u64,
        here: bool,
    ) -> NonNull<T>;
    /// The table's `reserve`, a new region in this place.
    fn reserve<T>(
        self,
        table: &mut MapTable<T>,
        additional: i64,
        hasher: &mut impl FnMut(&T) -> u64,
    );
}

impl<P: Place> Grows for P {
    #[inline(always)]
    fn find_or_insert<T>(
        self,
        table: &mut MapTable<T>,
        hash: u64,
        eq: &mut impl FnMut(&T) -> bool,
        hasher: &mut impl FnMut(&T) -> u64,
    ) -> (Option<NonNull<T>>, i64) {
        table.find_or_insert::<P>(hash, eq, hasher)
    }

    #[inline(always)]
    fn insert<T>(
        self,
        table: &mut MapTable<T>,
        hash: u64,
        value: T,
        hasher: &mut impl FnMut(&T) -> u64,
        here: bool,
    ) -> NonNull<T> {
        if here {
            return table.insert_here::<P>(hash, value, hasher);
        }
        table.insert::<P>(hash, value, hasher)
    }

    #[inline(always)]
    fn reserve<T>(
        self,
        table: &mut MapTable<T>,
        additional: i64,
        hasher: &mut impl FnMut(&T) -> u64,
    ) {
        table.reserve::<P>(additional, hasher)
    }
}

/// The place a table's region is in, as its address answers: the empty
/// table's static group is outside.
#[inline]
fn asked<T>(table: &MapTable<T>) -> Where {
    Where::of_address(table.end.as_ptr().cast::<u8>())
}

impl Grows for Asked {
    /// Room made first where none is left, in the place the address
    /// answers, as `find_or_insert` makes it; then nothing grows.
    #[inline(always)]
    fn find_or_insert<T>(
        self,
        table: &mut MapTable<T>,
        hash: u64,
        eq: &mut impl FnMut(&T) -> bool,
        hasher: &mut impl FnMut(&T) -> u64,
    ) -> (Option<NonNull<T>>, i64) {
        self.reserve(table, 1, hasher);
        table.find_or_insert::<raw::Outside>(hash, eq, hasher)
    }

    /// The table's `insert`, which grows only where no room is left: there
    /// the address is asked, out of line. Where room is left the table's
    /// own `insert` is called as the told places call it: a vacant entry's
    /// insert is hot where most keys are new (`benches/game` k-nucleotide's
    /// longer fragments), and a call more there cost it 1.5 % (#3587).
    #[inline(always)]
    fn insert<T>(
        self,
        table: &mut MapTable<T>,
        hash: u64,
        value: T,
        hasher: &mut impl FnMut(&T) -> u64,
        here: bool,
    ) -> NonNull<T> {
        if table.growth_left > 0 {
            if here {
                return table.insert_here::<raw::Outside>(hash, value, hasher);
            }
            return table.insert::<raw::Outside>(hash, value, hasher);
        }
        insert_asked(table, hash, value, hasher)
    }

    #[inline(always)]
    fn reserve<T>(
        self,
        table: &mut MapTable<T>,
        additional: i64,
        hasher: &mut impl FnMut(&T) -> u64,
    ) {
        if additional > table.growth_left {
            reserve_asked(table, additional, hasher);
        }
    }
}

/// [`Asked`]'s insert into a table with no room left, in the place the
/// address answers.
#[cold]
#[inline(never)]
fn insert_asked<T>(
    table: &mut MapTable<T>,
    hash: u64,
    value: T,
    hasher: &mut impl FnMut(&T) -> u64,
) -> NonNull<T> {
    match asked(table) {
        Where::Block => table.insert::<raw::Block>(hash, value, hasher),
        Where::Turn => table.insert::<raw::Turn>(hash, value, hasher),
        Where::Outside => table.insert::<raw::Outside>(hash, value, hasher),
    }
}

/// [`Asked`]'s growth, out of line as the table's own is.
#[inline(never)]
fn reserve_asked<T>(table: &mut MapTable<T>, additional: i64, hasher: &mut impl FnMut(&T) -> u64) {
    match asked(table) {
        Where::Block => table.reserve::<raw::Block>(additional, hasher),
        Where::Turn => table.reserve::<raw::Turn>(additional, hasher),
        Where::Outside => table.reserve::<raw::Outside>(additional, hasher),
    }
}

impl<K, V, S> HashMap<K, V, S> {
    /// An empty map with the hasher given.
    #[inline]
    pub fn with_hasher(hash_builder: S) -> Self {
        Self {
            table: runtime::map_table_new(),
            hash_builder,
        }
    }

    /// An empty map with room for `capacity` entries.
    #[inline]
    pub fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self {
        Self::with_capacity_and_hasher_in(capacity, hash_builder, raw::Outside)
    }

    /// An empty map with room for `capacity` entries in the place `P`.
    #[inline]
    pub fn with_capacity_and_hasher_in<P: Place>(
        capacity: usize,
        hash_builder: S,
        _place: P,
    ) -> Self {
        Self {
            table: runtime::map_table_with_capacity::<(K, V), P>(count(capacity)),
            hash_builder,
        }
    }

    /// The hasher.
    #[inline]
    pub fn hasher(&self) -> &S {
        &self.hash_builder
    }

    /// How many entries fit without growing.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.table.capacity() as usize
    }

    /// The number of entries.
    #[inline]
    pub fn len(&self) -> usize {
        self.table.len() as usize
    }

    /// Whether there are none.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.table.len() == 0
    }

    /// **The bytes its table holds outside every block** (ADR-327 D9): the
    /// whole allocation, slots and control bytes, as `hashbrown` laid it out.
    pub fn outside_size(&self) -> usize {
        self.table.allocation_size() as usize
    }

    /// Every entry, in the table's order.
    #[inline]
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            inner: Walk::of(&self.table),
        }
    }

    /// Every entry, its value changeable.
    #[inline]
    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut {
            inner: WalkMut::of(&mut self.table),
        }
    }

    /// Every key.
    #[inline]
    pub fn keys(&self) -> Keys<'_, K, V> {
        Keys {
            inner: Walk::of(&self.table),
        }
    }

    /// Every value.
    #[inline]
    pub fn values(&self) -> Values<'_, K, V> {
        Values {
            inner: Walk::of(&self.table),
        }
    }

    /// Every value, changeable.
    #[inline]
    pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
        ValuesMut {
            inner: WalkMut::of(&mut self.table),
        }
    }

    /// The keys, the map consumed.
    #[inline]
    pub fn into_keys(self) -> IntoKeys<K, V> {
        IntoKeys {
            inner: Owned::of(self),
        }
    }

    /// The values, the map consumed.
    #[inline]
    pub fn into_values(self) -> IntoValues<K, V> {
        IntoValues {
            inner: Owned::of(self),
        }
    }

    /// Every entry taken out; the map is left empty, its room kept.
    #[inline]
    pub fn drain(&mut self) -> Drain<'_, K, V> {
        Drain {
            inner: Drained::of(&mut self.table),
        }
    }

    /// Keeps the entries `f` says yes to, erasing the others in bucket
    /// order (`HashTable::retain`).
    #[inline]
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut f: F) {
        let mut cursor = self.table.cursor();
        while let Some(index) = cursor.next() {
            let (k, v) = slot_mut(&self.table, index);
            if !f(k, v) {
                drop(self.table.remove_at(index));
            }
        }
    }

    /// Removes every entry, keeping the room.
    #[inline]
    pub fn clear(&mut self) {
        self.table.clear();
    }
}

/// **A map's table is given back when the map ends**, each entry dropped
/// first (`hashbrown`'s `drop_inner_table`).
impl<K, V, S> Drop for HashMap<K, V, S> {
    fn drop(&mut self) {
        self.table.free();
    }
}

impl<K, V, S: Default> HashMap<K, V, S> {
    /// An empty map; nothing is allocated until the first entry.
    #[inline]
    pub fn new() -> Self {
        Self::with_hasher(S::default())
    }

    /// An empty map with room for `capacity` entries.
    #[inline]
    pub fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_hasher(capacity, S::default())
    }
}

impl<K: Eq + Hash, V, S: BuildHasher> HashMap<K, V, S> {
    /// Room for `additional` more entries.
    #[inline]
    pub fn reserve(&mut self, additional: usize) {
        self.reserve_in(additional, Asked);
    }

    /// Room for `additional` more entries, grown in the place `G`.
    #[inline]
    pub fn reserve_in<G: Grows>(&mut self, additional: usize, place: G) {
        let hash_builder = &self.hash_builder;
        place.reserve(&mut self.table, count(additional), &mut |(k, _): &(
            K,
            V,
        )| {
            hash_of(hash_builder, k)
        });
    }

    /// As little room as the entries need, the smaller region where the
    /// address answers.
    #[inline]
    pub fn shrink_to_fit(&mut self) {
        let hash_builder = &self.hash_builder;
        let hasher = &mut |(k, _): &(K, V)| hash_of(hash_builder, k);
        match asked(&self.table) {
            Where::Block => self.table.shrink_to::<raw::Block>(0, hasher),
            Where::Turn => self.table.shrink_to::<raw::Turn>(0, hasher),
            Where::Outside => self.table.shrink_to::<raw::Outside>(0, hasher),
        }
    }

    /// The place `key` names, filled or not.
    ///
    /// **Always inlined**: a fold's step is this call and little else
    /// (ADR-grammar-lowering-v1 D4), and returned through memory the place costs more than
    /// the search.
    #[inline(always)]
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S> {
        self.entry_in(key, Asked)
    }

    /// The place `key` names, whose insert grows the table in the place `G`.
    #[inline(always)]
    pub fn entry_in<G: Grows>(&mut self, key: K, place: G) -> Entry<'_, K, V, S, G> {
        let hash_builder = &self.hash_builder;
        let table = &mut self.table;
        let (found, hash) = with_key!(hash_builder, &key, |hash, eq| {
            let mut eq = eq;
            (table.find(hash, &mut eq), hash)
        });
        match found {
            Some(bucket) => Entry::Occupied(OccupiedEntry {
                bucket: gap_of(table, bucket),
                table,
            }),
            None => Entry::Vacant(VacantEntry {
                hash,
                key,
                table,
                hash_builder,
                place,
            }),
        }
    }

    #[inline]
    fn find<Q>(&self, key: &Q) -> Option<&(K, V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if self.is_empty() {
            return None;
        }
        let table = &self.table;
        with_key!(&self.hash_builder, key, |hash, eq| {
            let mut eq = eq;
            table.find(hash, &mut eq)
        })
        .map(|bucket| held(bucket))
    }

    #[inline]
    fn find_mut<Q>(&mut self, key: &Q) -> Option<&mut (K, V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if self.is_empty() {
            return None;
        }
        let table = &self.table;
        with_key!(&self.hash_builder, key, |hash, eq| {
            let mut eq = eq;
            table.find(hash, &mut eq)
        })
        .map(|bucket| held_mut(bucket))
    }

    /// The value at `key`.
    #[inline]
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.find(key).map(|(_, v)| v)
    }

    /// The key as stored and the value at `key`.
    #[inline]
    pub fn get_key_value<Q>(&self, key: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.find(key).map(|(k, v)| (k, v))
    }

    /// The value at `key`, changeable.
    #[inline]
    pub fn get_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.find_mut(key).map(|(_, v)| v)
    }

    /// Whether `key` is there.
    #[inline]
    pub fn contains_key<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.find(key).is_some()
    }

    /// Puts `value` at `key`, handing back the value that was there: room
    /// for one more made first, then one search (`HashTable::entry`).
    #[inline]
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert_in(key, value, Asked)
    }

    /// [`insert`](Self::insert), the table grown in the place `G`.
    #[inline]
    pub fn insert_in<G: Grows>(&mut self, key: K, value: V, place: G) -> Option<V> {
        let hash_builder = &self.hash_builder;
        let table = &mut self.table;
        let (found, index, hash) = with_key!(hash_builder, &key, |hash, eq| {
            let mut eq = eq;
            let (found, index) =
                place.find_or_insert(table, hash, &mut eq, &mut |(k, _): &(K, V)| {
                    hash_of(hash_builder, k)
                });
            (found, index, hash)
        });
        match found {
            Some(bucket) => Some(std::mem::replace(&mut held_mut(bucket).1, value)),
            None => {
                table.insert_at(hash, index, (key, value));
                None
            }
        }
    }

    /// Takes the value at `key` out.
    #[inline]
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.remove_entry(key).map(|(_, v)| v)
    }

    /// Takes the key and the value at `key` out.
    #[inline]
    pub fn remove_entry<Q>(&mut self, key: &Q) -> Option<(K, V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if self.is_empty() {
            return None;
        }
        let table = &mut self.table;
        let found = with_key!(&self.hash_builder, key, |hash, eq| {
            let mut eq = eq;
            table.find(hash, &mut eq)
        });
        found.and_then(|bucket| table.remove_bucket(bucket))
    }
}

impl<K, V, S: Default> Default for HashMap<K, V, S> {
    #[inline]
    fn default() -> Self {
        Self::with_hasher(S::default())
    }
}

/// **A copy of a map is built outside** (ADR-327 D9), whatever the place of
/// the map: the same buckets, each entry cloned where it stands.
impl<K: Clone, V: Clone, S: Clone> Clone for HashMap<K, V, S> {
    fn clone(&self) -> Self {
        Self {
            table: self.table.copy::<raw::Outside>(),
            hash_builder: self.hash_builder.clone(),
        }
    }
}

impl<K: fmt::Debug, V: fmt::Debug, S> fmt::Debug for HashMap<K, V, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

impl<K: Eq + Hash, V: PartialEq, S: BuildHasher> PartialEq for HashMap<K, V, S> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().all(|(k, v)| other.get(k) == Some(v))
    }
}

impl<K: Eq + Hash, V: Eq, S: BuildHasher> Eq for HashMap<K, V, S> {}

impl<K, Q, V, S> std::ops::Index<&Q> for HashMap<K, V, S>
where
    K: Eq + Hash + Borrow<Q>,
    Q: Hash + Eq + ?Sized,
    S: BuildHasher,
{
    type Output = V;

    #[inline]
    fn index(&self, key: &Q) -> &V {
        self.get(key).expect("no entry found for key")
    }
}

impl<K: Eq + Hash, V, S: BuildHasher + Default> FromIterator<(K, V)> for HashMap<K, V, S> {
    fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> Self {
        let iter = iter.into_iter();
        let mut map = Self::with_capacity_and_hasher(iter.size_hint().0, S::default());
        iter.for_each(|(k, v)| {
            map.insert(k, v);
        });
        map
    }
}

impl<K: Eq + Hash, V, S: BuildHasher + Default, const N: usize> From<[(K, V); N]>
    for HashMap<K, V, S>
{
    fn from(entries: [(K, V); N]) -> Self {
        entries.into_iter().collect()
    }
}

impl<K: Eq + Hash, V, S: BuildHasher> Extend<(K, V)> for HashMap<K, V, S> {
    fn extend<T: IntoIterator<Item = (K, V)>>(&mut self, iter: T) {
        self.extend_in(iter, Asked);
    }
}

impl<K: Eq + Hash, V, S: BuildHasher> HashMap<K, V, S> {
    /// `extend`, the table grown in the place `G`. As `hashbrown` reserves:
    /// the whole hint into an empty map, half of it otherwise, since keys may
    /// already be there.
    pub fn extend_in<T: IntoIterator<Item = (K, V)>, G: Grows>(&mut self, iter: T, place: G) {
        let iter = iter.into_iter();
        let reserve = if self.is_empty() {
            iter.size_hint().0
        } else {
            iter.size_hint().0.div_ceil(2)
        };
        self.reserve_in(reserve, place);
        iter.for_each(move |(k, v)| {
            self.insert_in(k, v, place);
        });
    }
}

impl<'a, K: Eq + Hash + Copy, V: Copy, S: BuildHasher> Extend<(&'a K, &'a V)> for HashMap<K, V, S> {
    fn extend<T: IntoIterator<Item = (&'a K, &'a V)>>(&mut self, iter: T) {
        self.extend(iter.into_iter().map(|(&k, &v)| (k, v)));
    }
}

impl<K, V, S> IntoIterator for HashMap<K, V, S> {
    type Item = (K, V);
    type IntoIter = IntoIter<K, V>;

    #[inline]
    fn into_iter(self) -> IntoIter<K, V> {
        IntoIter {
            inner: Owned::of(self),
        }
    }
}

impl<'a, K, V, S> IntoIterator for &'a HashMap<K, V, S> {
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V>;

    #[inline]
    fn into_iter(self) -> Iter<'a, K, V> {
        self.iter()
    }
}

impl<'a, K, V, S> IntoIterator for &'a mut HashMap<K, V, S> {
    type Item = (&'a K, &'a mut V);
    type IntoIter = IterMut<'a, K, V>;

    #[inline]
    fn into_iter(self) -> IterMut<'a, K, V> {
        self.iter_mut()
    }
}

// ---------------------------------------------------------------------------
// The entry API
// ---------------------------------------------------------------------------

/// The place in a [`HashMap`] a key names, filled or not.
pub enum Entry<'a, K, V, S, G = Asked> {
    /// The key is there.
    Occupied(OccupiedEntry<'a, K, V>),
    /// It is not.
    Vacant(VacantEntry<'a, K, V, S, G>),
}

/// A place that holds an entry: its slot as the bytes from it to the
/// control bytes (`gap_of`), a number. Held as a pointer from `entry` to
/// `and_modify`, the slot made `benches/brc/naive.nika`'s loop keep the
/// state of `lines()` on the stack and call `bcmp` once a row (+8.6 %); held
/// as the bucket's index, the address was worked out again, 4 instructions
/// a row (#3754, #3905).
pub struct OccupiedEntry<'a, K, V> {
    table: &'a mut MapTable<(K, V)>,
    bucket: usize,
}

/// A place a key names that holds nothing yet; its insert grows the table
/// in the place `G`, of no size.
pub struct VacantEntry<'a, K, V, S, G = Asked> {
    hash: u64,
    key: K,
    table: &'a mut MapTable<(K, V)>,
    hash_builder: &'a S,
    place: G,
}
impl<'a, K: Hash, V, S: BuildHasher, G: Grows> Entry<'a, K, V, S, G> {
    // The combinators are **always inlined**, as `HashMap::entry` is: a
    // fold's step is `entry(k).and_modify(..).or_insert_with(..)` and little
    // else (ADR-grammar-lowering-v1 D4), and at 16 codegen units rustc left
    // `or_insert_with` out of line, about 18 instructions a row (#3200).
    /// The value there, or `default` put there first.
    #[inline(always)]
    pub fn or_insert(self, default: V) -> &'a mut V {
        match self {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(empty) => empty.insert(default),
        }
    }

    /// The value there, or what `default` makes put there first.
    #[inline(always)]
    pub fn or_insert_with<F: FnOnce() -> V>(self, default: F) -> &'a mut V {
        match self {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(empty) => empty.insert(default()),
        }
    }

    /// The value there, or what `default` makes of the key put there first.
    #[inline(always)]
    pub fn or_insert_with_key<F: FnOnce(&K) -> V>(self, default: F) -> &'a mut V {
        match self {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(empty) => {
                let value = default(&empty.key);
                empty.insert(value)
            }
        }
    }

    /// The value there, or the default value put there first.
    #[inline(always)]
    pub fn or_default(self) -> &'a mut V
    where
        V: Default,
    {
        self.or_insert_with(V::default)
    }

    /// Changes the value where there is one.
    #[inline(always)]
    pub fn and_modify<F: FnOnce(&mut V)>(self, f: F) -> Self {
        match self {
            Entry::Occupied(mut found) => {
                f(found.get_mut());
                Entry::Occupied(found)
            }
            vacant => vacant,
        }
    }

    /// Puts `value` there, filled or not.
    #[inline]
    pub fn insert(self, value: V) -> OccupiedEntry<'a, K, V> {
        match self {
            Entry::Occupied(mut found) => {
                found.insert(value);
                found
            }
            Entry::Vacant(empty) => empty.insert_entry(value),
        }
    }

    /// The key this place is for.
    #[inline]
    pub fn key(&self) -> &K {
        match self {
            Entry::Occupied(found) => found.key(),
            Entry::Vacant(empty) => empty.key(),
        }
    }
}

#[allow(unsafe_code)]
impl<'a, K, V> OccupiedEntry<'a, K, V> {
    /// The key as stored.
    #[inline]
    pub fn key(&self) -> &K {
        &held::<K, V>(at_gap(self.table, self.bucket)).0
    }

    /// The value.
    #[inline]
    pub fn get(&self) -> &V {
        &held::<K, V>(at_gap(self.table, self.bucket)).1
    }

    /// The value, changeable.
    #[inline]
    pub fn get_mut(&mut self) -> &mut V {
        &mut held_mut::<K, V>(at_gap(self.table, self.bucket)).1
    }

    /// The value, changeable for as long as the map is borrowed.
    #[inline]
    pub fn into_mut(self) -> &'a mut V {
        &mut held_mut::<K, V>(at_gap(self.table, self.bucket)).1
    }

    /// Puts `value` there, handing back the one that was.
    #[inline]
    pub fn insert(&mut self, value: V) -> V {
        std::mem::replace(self.get_mut(), value)
    }

    /// Takes the value out.
    #[inline]
    pub fn remove(self) -> V {
        self.remove_entry().1
    }

    /// Takes the key and the value out.
    #[inline]
    pub fn remove_entry(self) -> (K, V) {
        self.table
            .remove_at(self.table.index_of(at_gap(self.table, self.bucket)))
            .expect("an occupied entry holds its pair")
    }
}

impl<'a, K: Hash, V, S: BuildHasher, G: Grows> VacantEntry<'a, K, V, S, G> {
    /// The key this place is for.
    #[inline]
    pub fn key(&self) -> &K {
        &self.key
    }

    /// The key, the place given up.
    #[inline]
    pub fn into_key(self) -> K {
        self.key
    }

    /// Puts `value` there.
    #[inline(always)]
    pub fn insert(self, value: V) -> &'a mut V {
        self.insert_entry(value).into_mut()
    }

    /// Puts `value` there, handing back the filled place
    /// (`HashTable::insert_unique`). Always inlined, as the combinators are:
    /// where the key is not read the table's insert is inlined here too
    /// (`runtime::insert_inlined`), and a call to this one cost `std_map.nika`
    /// knuc 13.6 M instructions (#3905).
    #[inline(always)]
    pub fn insert_entry(self, value: V) -> OccupiedEntry<'a, K, V> {
        let pair = (self.key, value);
        let bucket = if runtime::insert_inlined::<K>() {
            vacant_insert(self.table, self.hash, pair, self.hash_builder, self.place)
        } else {
            vacant_insert_out(self.table, self.hash, pair, self.hash_builder, self.place)
        };
        let bucket = gap_of(self.table, bucket);
        OccupiedEntry {
            table: self.table,
            bucket,
        }
    }
}

/// A vacant entry's insert: the pair put in, grown in the place `G` where
/// it must, and its bucket.
#[inline(always)]
fn vacant_insert<K: Hash, V, S: BuildHasher, G: Grows>(
    table: &mut MapTable<(K, V)>,
    hash: u64,
    pair: (K, V),
    hash_builder: &S,
    place: G,
) -> NonNull<(K, V)> {
    place.insert(
        table,
        hash,
        pair,
        &mut |(k, _): &(K, V)| hash_of(hash_builder, k),
        true,
    )
}

/// `vacant_insert` out of line, one call, where the table keeps a vacant
/// insert out of the caller's loop (`runtime::insert_inlined`).
#[inline(never)]
fn vacant_insert_out<K: Hash, V, S: BuildHasher, G: Grows>(
    table: &mut MapTable<(K, V)>,
    hash: u64,
    pair: (K, V),
    hash_builder: &S,
    place: G,
) -> NonNull<(K, V)> {
    vacant_insert(table, hash, pair, hash_builder, place)
}

impl<K: fmt::Debug, V: fmt::Debug, S, G> fmt::Debug for Entry<'_, K, V, S, G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Entry::Occupied(found) => f.debug_tuple("Entry").field(found).finish(),
            Entry::Vacant(empty) => f.debug_tuple("Entry").field(empty).finish(),
        }
    }
}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for OccupiedEntry<'_, K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OccupiedEntry")
            .field("key", self.key())
            .field("value", self.get())
            .finish()
    }
}

impl<K: fmt::Debug, V, S, G> fmt::Debug for VacantEntry<'_, K, V, S, G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("VacantEntry").field(&self.key).finish()
    }
}

// ---------------------------------------------------------------------------
// The iterators
// ---------------------------------------------------------------------------

/// A walk of a borrowed table's entries in bucket order (`RawIter`).
struct Walk<'a, K, V> {
    table: &'a MapTable<(K, V)>,
    cursor: MapCursor,
}

impl<'a, K, V> Walk<'a, K, V> {
    #[inline]
    fn of(table: &'a MapTable<(K, V)>) -> Self {
        Self {
            cursor: table.cursor(),
            table,
        }
    }

    #[inline]
    fn next(&mut self) -> Option<&'a (K, V)> {
        let table = self.table;
        self.cursor.next().map(|index| slot(table, index))
    }

    #[inline]
    fn len(&self) -> usize {
        self.cursor.left() as usize
    }
}

impl<K, V> Clone for Walk<'_, K, V> {
    fn clone(&self) -> Self {
        Self {
            table: self.table,
            cursor: self.cursor.clone(),
        }
    }
}

/// A walk of a table's entries, each handed out changeable once.
struct WalkMut<'a, K, V> {
    table: &'a MapTable<(K, V)>,
    cursor: MapCursor,
    of: PhantomData<&'a mut (K, V)>,
}

impl<'a, K, V> WalkMut<'a, K, V> {
    #[inline]
    fn of(table: &'a mut MapTable<(K, V)>) -> Self {
        let table: &'a MapTable<(K, V)> = table;
        Self {
            cursor: table.cursor(),
            table,
            of: PhantomData,
        }
    }

    #[inline]
    fn next(&mut self) -> Option<&'a mut (K, V)> {
        let table = self.table;
        self.cursor.next().map(|index| slot_mut(table, index))
    }

    #[inline]
    fn len(&self) -> usize {
        self.cursor.left() as usize
    }
}

/// A walk of an owned table, each entry moved out; what is left is dropped
/// and the region given back at the end (`RawIntoIter`).
struct Owned<K, V> {
    table: MapTable<(K, V)>,
    cursor: MapCursor,
}

impl<K, V> Owned<K, V> {
    #[inline]
    fn of<S>(mut map: HashMap<K, V, S>) -> Self {
        let table = std::mem::replace(&mut map.table, runtime::map_table_new());
        Self {
            cursor: table.cursor(),
            table,
        }
    }

    #[inline]
    fn next(&mut self) -> Option<(K, V)> {
        let index = self.cursor.next()?;
        Some(self.table.move_out(index))
    }

    #[inline]
    fn len(&self) -> usize {
        self.cursor.left() as usize
    }
}

impl<K, V> Drop for Owned<K, V> {
    fn drop(&mut self) {
        while let Some(index) = self.cursor.next() {
            drop(self.table.move_out(index));
        }
        self.table.free_no_drop();
    }
}

/// A walk of a table taken out of its map, each entry moved out; at the end
/// what is left is dropped and the table, emptied with its room, put back
/// (`RawDrain`). A drain forgotten leaves the map empty, not unsound.
struct Drained<'a, K, V> {
    table: MapTable<(K, V)>,
    cursor: MapCursor,
    home: &'a mut MapTable<(K, V)>,
}

impl<'a, K, V> Drained<'a, K, V> {
    #[inline]
    fn of(home: &'a mut MapTable<(K, V)>) -> Self {
        let table = std::mem::replace(home, runtime::map_table_new());
        Self {
            cursor: table.cursor(),
            table,
            home,
        }
    }

    #[inline]
    fn next(&mut self) -> Option<(K, V)> {
        let index = self.cursor.next()?;
        Some(self.table.move_out(index))
    }

    #[inline]
    fn len(&self) -> usize {
        self.cursor.left() as usize
    }
}

impl<K, V> Drop for Drained<'_, K, V> {
    fn drop(&mut self) {
        while let Some(index) = self.cursor.next() {
            drop(self.table.move_out(index));
        }
        self.table.clear_no_drop();
        *self.home = std::mem::replace(&mut self.table, runtime::map_table_new());
    }
}

macro_rules! iterator {
    ($(#[$doc:meta])* $name:ident<$($lt:lifetime,)? K, V>, $inner:ty, $item:ty, |$e:pat_param| $out:expr) => {
        $(#[$doc])*
        pub struct $name<$($lt,)? K, V> {
            inner: $inner,
        }

        impl<$($lt,)? K, V> Iterator for $name<$($lt,)? K, V> {
            type Item = $item;

            #[inline]
            fn next(&mut self) -> Option<$item> {
                self.inner.next().map(|$e| $out)
            }

            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let n = self.inner.len();
                (n, Some(n))
            }
        }

        impl<$($lt,)? K, V> ExactSizeIterator for $name<$($lt,)? K, V> {
            #[inline]
            fn len(&self) -> usize {
                self.inner.len()
            }
        }

        impl<$($lt,)? K, V> FusedIterator for $name<$($lt,)? K, V> {}
    };
}

iterator!(
    /// The entries of a map, borrowed.
    Iter<'a, K, V>, Walk<'a, K, V>, (&'a K, &'a V), |(k, v)| (k, v)
);
iterator!(
    /// The entries of a map, the values changeable.
    IterMut<'a, K, V>, WalkMut<'a, K, V>, (&'a K, &'a mut V), |(k, v)| (&*k, v)
);
iterator!(
    /// The keys of a map, borrowed.
    Keys<'a, K, V>, Walk<'a, K, V>, &'a K, |(k, _)| k
);
iterator!(
    /// The values of a map, borrowed.
    Values<'a, K, V>, Walk<'a, K, V>, &'a V, |(_, v)| v
);
iterator!(
    /// The values of a map, changeable.
    ValuesMut<'a, K, V>, WalkMut<'a, K, V>, &'a mut V, |(_, v)| v
);
iterator!(
    /// The entries of a map, the map consumed.
    IntoIter<K, V>, Owned<K, V>, (K, V), |e| e
);
iterator!(
    /// The keys of a map, the map consumed.
    IntoKeys<K, V>, Owned<K, V>, K, |(k, _)| k
);
iterator!(
    /// The values of a map, the map consumed.
    IntoValues<K, V>, Owned<K, V>, V, |(_, v)| v
);
iterator!(
    /// The entries taken out of a map, which is left empty.
    Drain<'a, K, V>, Drained<'a, K, V>, (K, V), |e| e
);

impl<K, V> Clone for Iter<'_, K, V> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<K, V> Clone for Keys<'_, K, V> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

impl<K, V> Clone for Values<'_, K, V> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

/// A map of views is rebased as `std`'s and hashbrown's are (`tether`), key by
/// key and value by value.
impl<'a, K, V, S> crate::tether::Rebase<'a> for HashMap<K, V, S>
where
    K: crate::tether::Rebase<'a>,
    K::At: Eq + Hash,
    V: crate::tether::Rebase<'a>,
    S: BuildHasher + Default,
{
    type At = HashMap<K::At, V::At, S>;
    fn rebase<const N: usize>(self, keeps: &crate::tether::Keeps<'a, N>) -> Self::At {
        self.into_iter()
            .map(|(key, value)| (key.rebase(keeps), value.rebase(keeps)))
            .collect()
    }
}

/// **A map's entry, of either kind of map** — what a pausing `or_insert_with`
/// and `and_modify` need of one (the loop the compiler writes for each,
/// ADR-233 D2): the value where the key is there, and a place to
/// put one where it is not.
pub trait Slot<'a>: Sized {
    /// What the map holds.
    type Value: 'a;
    /// The value where the key is there, or the entry back where it is not.
    fn there(self) -> Result<&'a mut Self::Value, Self>;
    /// The value where the key is there, to change in place.
    fn there_mut(&mut self) -> Option<&mut Self::Value>;
    /// Put a value where the key is not there.
    fn put(self, value: Self::Value) -> &'a mut Self::Value;
}

impl<'a, K, V, S, G: Grows> Slot<'a> for Entry<'a, K, V, S, G>
where
    K: std::hash::Hash,
    S: std::hash::BuildHasher,
{
    type Value = V;
    fn there(self) -> Result<&'a mut V, Self> {
        match self {
            Self::Occupied(occupied) => Ok(occupied.into_mut()),
            vacant => Err(vacant),
        }
    }
    fn there_mut(&mut self) -> Option<&mut V> {
        match self {
            Self::Occupied(occupied) => Some(occupied.get_mut()),
            Self::Vacant(_) => None,
        }
    }
    fn put(self, value: V) -> &'a mut V {
        self.or_insert(value)
    }
}

impl<'a, K: Ord, V> Slot<'a> for std::collections::btree_map::Entry<'a, K, V> {
    type Value = V;
    fn there(self) -> Result<&'a mut V, Self> {
        match self {
            Self::Occupied(occupied) => Ok(occupied.into_mut()),
            vacant => Err(vacant),
        }
    }
    fn there_mut(&mut self) -> Option<&mut V> {
        match self {
            Self::Occupied(occupied) => Some(occupied.get_mut()),
            Self::Vacant(_) => None,
        }
    }
    fn put(self, value: V) -> &'a mut V {
        self.or_insert(value)
    }
}
