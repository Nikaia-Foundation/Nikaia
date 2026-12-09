//! **A map: `std`'s own type over `hashbrown`'s table**
//! ([ADR-grammar-lowering-v1](../../../docs/specification/adr/adr-grammar-lowering-v1.md) D5).
//!
//! Every Nikaia map, keyed or trusted, is this one type. It is `hashbrown`'s
//! `HashTable` with the hash and the equality chosen here per key type, and
//! otherwise the same calls in the same order `hashbrown`'s `HashMap` makes, so
//! a map holds its entries where that map held them.
//!
//! **Text keys** (`&str`, `String`, `str` and the other types `text-key`
//! names) are read a word at a time through their pointer: the equality
//! compares the two keys' first and last words (or halves, or bytes, for a
//! key under 8 bytes) and never calls `memcmp`, which Rust's `str` `==`
//! always does; with the fast hasher the hash is the one [`FxHasher`] gives
//! the text, worked out inline for a key of up to 16 bytes. Which key type it
//! is, is known when compiling: `text-key` answers from two type ids, and the
//! optimiser keeps one branch. Every other key, and every key under the keyed
//! hasher, is hashed and compared by its own `Hash` and `Eq`.
//!
//! Keys are not copied into the slot: a view handed in is the view handed
//! back by `keys()` and `drain`.
//!
//! [`FxHasher`]: crate::hash::FxHasher

use std::borrow::Borrow;
use std::fmt;
use std::hash::{BuildHasher, Hash};
use std::iter::FusedIterator;

use hashbrown::hash_table::{self, HashTable};

use crate::block::Place;
use crate::hash::{Fast, Keyed};
use crate::runtime;

/// A table from keys to values, with the hasher `S`.
///
/// **Its table is placed by a [`Place`]** (ADR-327 D4, #490): outside every
/// block, with `std`'s global allocator, unless it is made with
/// [`HashMap::with_hasher_in`] and [`Place::Block`]. A table in the running
/// task's block grows only through `try_reserve`, and a refusal ends the task
/// ([`crate::block::full`]); a table outside grows as `hashbrown`'s does, by
/// the same calls, so it holds its entries where it held them before.
pub struct HashMap<K, V, S = Keyed> {
    table: HashTable<(K, V), Place>,
    hash_builder: S,
}

// ---------------------------------------------------------------------------
// The hash and the equality
// ---------------------------------------------------------------------------

/// The hash of a key: under the fast hasher, a key whose bytes the map reads
/// itself (`key_bytes`) is hashed from them alone, `runtime::hash_bytes`,
/// with no hasher round after it and no length or closing byte before it
/// (#3541); every other key, and every key under another hasher, by
/// `hash_one`. A lookup hashes its key the same way only where the stored
/// type is read too (`known`), so a stored type the map does not know keeps
/// `hash_one` on both sides.
#[inline(always)]
fn hash_of<Q: Hash + ?Sized, S: BuildHasher>(hash_builder: &S, key: &Q) -> u64 {
    if text_key::same::<S, Fast>()
        && let Some(bytes) = key_bytes(key)
    {
        return runtime::hash_bytes(bytes);
    }
    hash_builder.hash_one(key)
}

/// A key's bytes where its type is text (`text_key::bytes`, `block::Text`,
/// a `tether::Held`) or a run of bytes (`text_key::slice_bytes`); `None` for
/// every other type. Which, and whether any, is a constant once inlined.
#[inline(always)]
fn key_bytes<Q: ?Sized>(key: &Q) -> Option<&[u8]> {
    if let Some(bytes) = text_key::bytes(key) {
        return Some(bytes);
    }
    if let Some(bytes) = text_key::slice_bytes(key) {
        return Some(bytes);
    }
    if let Some(bytes) = crate::block::Text::bytes_of(key) {
        return Some(bytes);
    }
    crate::tether::held_text(key).map(str::as_bytes)
}

/// Whether `key_bytes` reads keys of type `K`: a constant once inlined.
#[inline(always)]
fn known<K>() -> bool {
    text_key::is_text::<K>()
        || text_key::is_slice::<K>()
        || text_key::same::<K, crate::block::Text>()
        || text_key::same::<K, crate::tether::Held<std::sync::Arc<crate::tether::Keep>>>()
        || text_key::same::<K, crate::tether::Held<std::rc::Rc<crate::tether::Keep>>>()
        || text_key::same::<K, crate::tether::Held<crate::tether::Turn>>()
}

/// **Binds `$hash` to `$key`'s hash and `$eq` to "this stored entry's key
/// equals `$key`"** and evaluates `$body` with them. A text or byte-run key's
/// length class
/// and words come from one call into `runtime::text_words`, before the
/// search, and serve both (#3346): the hash under the fast hasher, where the
/// stored type is read too (`known`), is mixed from them
/// (`runtime::short_mix`, the value `hash_of` gives a stored key), and each
/// stored key is compared with them (`runtime::same_text`), so a lookup
/// branches on the length once and reads the key once. Each class gets a
/// search of its own, with the class a constant in its closure; one closure
/// deciding it per stored key made `HashTable::find` too big for LLVM to
/// inline, and a fold paid a call per row. Every other key is hashed by
/// `hash_one` and compared by its own `==`.
macro_rules! with_key {
    ($hash_builder:expr, $key:expr, |$hash:ident, $eq:ident| $body:expr) => {{
        let query = $key;
        let hash_builder = $hash_builder;
        match key_bytes(query) {
            None => {
                // A stored key the map reads hashes by its bytes (`hash_of`),
                // so a query it cannot read could not find it.
                debug_assert!(!(text_key::same::<S, Fast>() && known::<K>()));
                let $hash = hash_builder.hash_one(query);
                let $eq = |(k, _): &(K, V)| query == k.borrow();
                $body
            }
            Some(q) => {
                let fast = text_key::same::<S, Fast>() && known::<K>();
                let n = q.len() as i64;
                let (class, first, last) = runtime::text_words(q);
                match class {
                    runtime::TEXT_WORDS => {
                        let $hash =
                            short_hash(fast, n, first, last, || hash_builder.hash_one(query));
                        let $eq = |(k, _): &(K, V)| {
                            runtime::same_text(
                                runtime::TEXT_WORDS,
                                stored(k.borrow()),
                                n,
                                first,
                                last,
                            )
                        };
                        $body
                    }
                    runtime::TEXT_HALVES => {
                        let $hash =
                            short_hash(fast, n, first, last, || hash_builder.hash_one(query));
                        let $eq = |(k, _): &(K, V)| {
                            runtime::same_text(
                                runtime::TEXT_HALVES,
                                stored(k.borrow()),
                                n,
                                first,
                                last,
                            )
                        };
                        $body
                    }
                    runtime::TEXT_BYTES => {
                        let $hash =
                            short_hash(fast, n, first, last, || hash_builder.hash_one(query));
                        let $eq = |(k, _): &(K, V)| {
                            runtime::same_text(
                                runtime::TEXT_BYTES,
                                stored(k.borrow()),
                                n,
                                first,
                                last,
                            )
                        };
                        $body
                    }
                    runtime::TEXT_EMPTY => {
                        let $hash =
                            short_hash(fast, n, first, last, || hash_builder.hash_one(query));
                        let $eq = |(k, _): &(K, V)| stored(k.borrow()).is_empty();
                        $body
                    }
                    _ => {
                        let $hash = if fast {
                            runtime::hash_long(q)
                        } else {
                            hash_builder.hash_one(query)
                        };
                        let $eq = |(k, _): &(K, V)| runtime::same_long(q, stored(k.borrow()));
                        $body
                    }
                }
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

/// A stored key's bytes, where the query's type is text or a run of bytes
/// and so is it: `K` borrows as the query's type.
#[inline(always)]
fn stored<Q: ?Sized>(key: &Q) -> &[u8] {
    key_bytes(key).unwrap_or_default()
}

// ---------------------------------------------------------------------------
// The map
// ---------------------------------------------------------------------------

/// **Room for `more` entries in a table in a block, or the task ends**
/// (ADR-327 D6): the block refuses, and the task ends here, outside the
/// allocator. A table outside is left to `hashbrown`'s own growth, so this
/// costs it one compare of its place.
#[inline(always)]
fn room<K, V>(table: &mut HashTable<(K, V), Place>, more: usize, hasher: impl Fn(&(K, V)) -> u64) {
    if *table.allocator() == Place::Block
        && table.capacity() - table.len() < more
        && table.try_reserve(more, hasher).is_err()
    {
        crate::block::full()
    }
}

impl<K, V, S> HashMap<K, V, S> {
    /// An empty map with the hasher given.
    #[inline]
    pub const fn with_hasher(hash_builder: S) -> Self {
        Self::with_hasher_in(hash_builder, Place::Outside)
    }

    /// An empty map with the hasher given, its table placed at `place`.
    #[inline]
    pub const fn with_hasher_in(hash_builder: S, place: Place) -> Self {
        Self {
            table: HashTable::new_in(place),
            hash_builder,
        }
    }

    /// An empty map with room for `capacity` entries.
    #[inline]
    pub fn with_capacity_and_hasher(capacity: usize, hash_builder: S) -> Self {
        Self {
            table: HashTable::with_capacity_in(capacity, Place::Outside),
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
        self.table.capacity()
    }

    /// The number of entries.
    #[inline]
    pub fn len(&self) -> usize {
        self.table.len()
    }

    /// Whether there are none.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.table.is_empty()
    }

    /// **The bytes its table holds outside every block** (ADR-327 D9): the
    /// whole allocation, slots and control bytes, as `hashbrown` made it; none
    /// where the table is in the running task's block. A table placed in a
    /// block with no entry to ask about is taken to be there, where
    /// [`Place::Block`] puts it while a task runs.
    pub fn outside_size(&self) -> usize {
        let place = *self.table.allocator();
        let in_block = place == Place::Block
            && self
                .table
                .iter()
                .next()
                .is_none_or(|entry| place.holds(std::ptr::from_ref(entry).cast_mut().cast()));
        if in_block {
            0
        } else {
            self.table.allocation_size()
        }
    }

    /// Every entry, in the table's order.
    #[inline]
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            inner: self.table.iter(),
        }
    }

    /// Every entry, its value changeable.
    #[inline]
    pub fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut {
            inner: self.table.iter_mut(),
        }
    }

    /// Every key.
    #[inline]
    pub fn keys(&self) -> Keys<'_, K, V> {
        Keys {
            inner: self.table.iter(),
        }
    }

    /// Every value.
    #[inline]
    pub fn values(&self) -> Values<'_, K, V> {
        Values {
            inner: self.table.iter(),
        }
    }

    /// Every value, changeable.
    #[inline]
    pub fn values_mut(&mut self) -> ValuesMut<'_, K, V> {
        ValuesMut {
            inner: self.table.iter_mut(),
        }
    }

    /// The keys, the map consumed.
    #[inline]
    pub fn into_keys(self) -> IntoKeys<K, V> {
        IntoKeys {
            inner: self.table.into_iter(),
        }
    }

    /// The values, the map consumed.
    #[inline]
    pub fn into_values(self) -> IntoValues<K, V> {
        IntoValues {
            inner: self.table.into_iter(),
        }
    }

    /// Every entry taken out; the map is left empty.
    #[inline]
    pub fn drain(&mut self) -> Drain<'_, K, V> {
        Drain {
            inner: self.table.drain(),
        }
    }

    /// Keeps the entries `f` says yes to.
    #[inline]
    pub fn retain<F: FnMut(&K, &mut V) -> bool>(&mut self, mut f: F) {
        self.table.retain(|(k, v)| f(k, v));
    }

    /// Removes every entry, keeping the room.
    #[inline]
    pub fn clear(&mut self) {
        self.table.clear();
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
        let hash_builder = &self.hash_builder;
        room(&mut self.table, additional, |(k, _)| {
            hash_of(hash_builder, k)
        });
        self.table
            .reserve(additional, |(k, _)| hash_of(hash_builder, k));
    }

    /// As little room as the entries need. A table in a block keeps its room:
    /// `hashbrown` cannot shrink fallibly, and the block counts what the
    /// task holds either way (ADR-327 D10).
    #[inline]
    pub fn shrink_to_fit(&mut self) {
        if *self.table.allocator() == Place::Block {
            return;
        }
        let hash_builder = &self.hash_builder;
        self.table.shrink_to_fit(|(k, _)| hash_of(hash_builder, k));
    }

    /// The place `key` names, filled or not.
    ///
    /// **Always inlined**: a fold's step is this call and little else
    /// (ADR-grammar-lowering-v1 D4), and returned through memory the place costs more than
    /// the search.
    #[inline(always)]
    pub fn entry(&mut self, key: K) -> Entry<'_, K, V, S> {
        let hash_builder = &self.hash_builder;
        let table = &mut self.table;
        with_key!(
            hash_builder,
            &key,
            |hash, eq| match table.find_entry(hash, eq) {
                Ok(elem) => Entry::Occupied(OccupiedEntry { elem }),
                Err(absent) => Entry::Vacant(VacantEntry {
                    hash,
                    key,
                    table: absent.into_table(),
                    hash_builder
                }),
            }
        )
    }

    #[inline]
    fn find<Q>(&self, key: &Q) -> Option<&(K, V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if self.table.is_empty() {
            return None;
        }
        with_key!(&self.hash_builder, key, |hash, eq| self
            .table
            .find(hash, eq))
    }

    #[inline]
    fn find_mut<Q>(&mut self, key: &Q) -> Option<&mut (K, V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        if self.table.is_empty() {
            return None;
        }
        let table = &mut self.table;
        with_key!(&self.hash_builder, key, |hash, eq| table.find_mut(hash, eq))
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

    /// Puts `value` at `key`, handing back the value that was there.
    #[inline]
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let hash_builder = &self.hash_builder;
        let table = &mut self.table;
        room(table, 1, |(k, _)| hash_of(hash_builder, k));
        let place =
            with_key!(hash_builder, &key, |hash, eq| match table
                .entry(hash, eq, |(k, _)| hash_of(hash_builder, k))
            {
                hash_table::Entry::Occupied(found) => Ok(found),
                hash_table::Entry::Vacant(empty) => Err(empty),
            });
        match place {
            Ok(mut found) => Some(std::mem::replace(&mut found.get_mut().1, value)),
            Err(empty) => {
                empty.insert((key, value));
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
        if self.table.is_empty() {
            return None;
        }
        let table = &mut self.table;
        with_key!(&self.hash_builder, key, |hash, eq| table
            .find_entry(hash, eq)
            .ok()
            .map(|found| found.remove().0))
    }
}

impl<K, V, S: Default> Default for HashMap<K, V, S> {
    #[inline]
    fn default() -> Self {
        Self::with_hasher(S::default())
    }
}

/// **A copy of a map in a block is built outside** (ADR-327 D9: where the
/// compiler cannot tell where a value goes, it is outside): `hashbrown`
/// copies a table without asking whether it may, and outside it may.
impl<K: Clone, V: Clone, S: Clone> Clone for HashMap<K, V, S> {
    fn clone(&self) -> Self {
        if *self.table.allocator() == Place::Block {
            let mut table = HashTable::new_in(Place::Outside);
            table.clone_from(&self.table);
            return Self {
                table,
                hash_builder: self.hash_builder.clone(),
            };
        }
        Self {
            table: self.table.clone(),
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
        // As `hashbrown` reserves: the whole hint into an empty map, half of
        // it otherwise, since keys may already be there.
        let iter = iter.into_iter();
        let reserve = if self.is_empty() {
            iter.size_hint().0
        } else {
            iter.size_hint().0.div_ceil(2)
        };
        self.reserve(reserve);
        iter.for_each(move |(k, v)| {
            self.insert(k, v);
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
            inner: self.table.into_iter(),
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
pub enum Entry<'a, K, V, S> {
    /// The key is there.
    Occupied(OccupiedEntry<'a, K, V>),
    /// It is not.
    Vacant(VacantEntry<'a, K, V, S>),
}

/// A place that holds an entry.
pub struct OccupiedEntry<'a, K, V> {
    elem: hash_table::OccupiedEntry<'a, (K, V), Place>,
}

/// A place a key names that holds nothing yet.
pub struct VacantEntry<'a, K, V, S> {
    hash: u64,
    key: K,
    table: &'a mut HashTable<(K, V), Place>,
    hash_builder: &'a S,
}

impl<'a, K: Hash, V, S: BuildHasher> Entry<'a, K, V, S> {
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

impl<'a, K, V> OccupiedEntry<'a, K, V> {
    /// The key as stored.
    #[inline]
    pub fn key(&self) -> &K {
        &self.elem.get().0
    }

    /// The value.
    #[inline]
    pub fn get(&self) -> &V {
        &self.elem.get().1
    }

    /// The value, changeable.
    #[inline]
    pub fn get_mut(&mut self) -> &mut V {
        &mut self.elem.get_mut().1
    }

    /// The value, changeable for as long as the map is borrowed.
    #[inline]
    pub fn into_mut(self) -> &'a mut V {
        &mut self.elem.into_mut().1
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
        self.elem.remove().0
    }
}

impl<'a, K: Hash, V, S: BuildHasher> VacantEntry<'a, K, V, S> {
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
    #[inline]
    pub fn insert(self, value: V) -> &'a mut V {
        self.insert_entry(value).into_mut()
    }

    /// Puts `value` there, handing back the filled place.
    #[inline]
    pub fn insert_entry(self, value: V) -> OccupiedEntry<'a, K, V> {
        let hash_builder = self.hash_builder;
        room(self.table, 1, |(k, _)| hash_of(hash_builder, k));
        let elem = self
            .table
            .insert_unique(self.hash, (self.key, value), |(k, _)| {
                hash_of(hash_builder, k)
            });
        OccupiedEntry { elem }
    }
}

impl<K: fmt::Debug, V: fmt::Debug, S> fmt::Debug for Entry<'_, K, V, S> {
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

impl<K: fmt::Debug, V, S> fmt::Debug for VacantEntry<'_, K, V, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("VacantEntry").field(&self.key).finish()
    }
}

// ---------------------------------------------------------------------------
// The iterators
// ---------------------------------------------------------------------------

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
                self.inner.size_hint()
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
    Iter<'a, K, V>, hash_table::Iter<'a, (K, V)>, (&'a K, &'a V), |(k, v)| (k, v)
);
iterator!(
    /// The entries of a map, the values changeable.
    IterMut<'a, K, V>, hash_table::IterMut<'a, (K, V)>, (&'a K, &'a mut V), |(k, v)| (&*k, v)
);
iterator!(
    /// The keys of a map, borrowed.
    Keys<'a, K, V>, hash_table::Iter<'a, (K, V)>, &'a K, |(k, _)| k
);
iterator!(
    /// The values of a map, borrowed.
    Values<'a, K, V>, hash_table::Iter<'a, (K, V)>, &'a V, |(_, v)| v
);
iterator!(
    /// The values of a map, changeable.
    ValuesMut<'a, K, V>, hash_table::IterMut<'a, (K, V)>, &'a mut V, |(_, v)| v
);
iterator!(
    /// The entries of a map, the map consumed.
    IntoIter<K, V>, hash_table::IntoIter<(K, V), Place>, (K, V), |e| e
);
iterator!(
    /// The keys of a map, the map consumed.
    IntoKeys<K, V>, hash_table::IntoIter<(K, V), Place>, K, |(k, _)| k
);
iterator!(
    /// The values of a map, the map consumed.
    IntoValues<K, V>, hash_table::IntoIter<(K, V), Place>, V, |(_, v)| v
);
iterator!(
    /// The entries taken out of a map, which is left empty.
    Drain<'a, K, V>, hash_table::Drain<'a, (K, V), Place>, (K, V), |e| e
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

impl<'a, K, V, S> Slot<'a> for Entry<'a, K, V, S>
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
