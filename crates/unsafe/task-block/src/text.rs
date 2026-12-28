//! **`String`'s ground** (ADR-327 D4, #490 step 1 of the switch): valid UTF-8
//! in a `Vec` of bytes, placed by its handle, growing only through
//! `try_reserve` as a [`List`] grows. What only reads is the `str`'s ([`Deref`]).
//!
//! **Toward Rust it crosses as it is** where it lives outside the running
//! task's block (D8): `String::from(text)` hands over the same memory, as
//! `Text::from(string)` takes it; only text in the block is copied out.

use crate::list::{Grow, empty_at, grow_in_place, with_room_at};
use crate::placed::PlacedVec;
use crate::{Address, List, Place, Where};
use std::borrow::Borrow;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::mem::{ManuallyDrop, MaybeUninit};
use std::ops::{Add, AddAssign, Deref, DerefMut, RangeBounds};

/// **Text whose growth may be refused**: valid UTF-8 in a `Vec` of bytes,
/// grown as a [`List`] grows. Every byte in it came from a `str`, so it is
/// handed out as one without being checked again, as `String` does.
///
/// **As large as the `Vec`** (#490), as a [`List`] is: text sits inside the
/// compiler's syntax tree, whose size the nesting depth on the default stack
/// pays for.
pub struct Text {
    bytes: PlacedVec<u8>,
}

const _: () = assert!(size_of::<Text>() == size_of::<PlacedVec<u8>>());
// Three words of the target: 24 bytes on a 64-bit one, 12 on wasm32.
const _: () = assert!(size_of::<Text>() == 3 * size_of::<usize>());

impl Text {
    /// **The text form of text is the text** (ADR-text-representation-v2 D8): a copy, a
    /// block's own, where `ToString` would answer Rust's `String`.
    #[inline]
    #[allow(clippy::inherent_to_string_shadow_display)]
    pub fn to_string(&self) -> Text {
        self.clone()
    }

    /// A new, empty text placed at `place`.
    #[inline]
    pub fn new_in(place: impl Place) -> Text {
        Text {
            bytes: empty_at(place.at()),
        }
    }

    /// A new, empty text outside every block (D9).
    #[inline]
    pub const fn new() -> Text {
        Text {
            bytes: PlacedVec::new_in(Address),
        }
    }

    /// A new text with room for `room` bytes, placed at `place`.
    #[inline]
    pub fn with_capacity_in(room: usize, place: impl Place) -> Text {
        Text {
            bytes: with_room_at(room, place),
        }
    }

    /// A new text with room for `room` bytes, outside every block.
    #[inline]
    pub fn with_capacity(room: usize) -> Text {
        Text::with_capacity_in(room, crate::place::Outside)
    }

    /// `s`, copied into a new text placed at `place`.
    #[inline]
    pub fn from_str_in(s: &str, place: impl Place) -> Text {
        let mut text = Text::with_capacity_in(s.len(), place);
        // An empty `s` (the literal `""`) copies nothing; the test folds away
        // where `s` is a constant, as the call did when it was inlined.
        if !s.is_empty() {
            text.push_str(s);
        }
        text
    }

    /// Where the text lives, as its address answers (D19).
    #[inline]
    pub fn place(&self) -> Where {
        Where::of(self.bytes.as_ptr(), self.bytes.capacity())
    }

    /// How many bytes it has room for.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.bytes.capacity()
    }

    /// **Give back the room the text does not use** (ADR-text-representation-v2 D32,
    /// #1589): usually a `realloc` in place.
    #[inline]
    pub fn shrink_to_fit(&mut self) {
        self.bytes.shrink_to_fit();
    }

    /// Room for `more` bytes, or the task ends (D6).
    #[inline]
    pub fn reserve(&mut self, more: usize) {
        self.bytes.grow(more);
    }

    /// Append `s`, with one copy.
    #[inline]
    pub fn push_str(&mut self, s: &str) {
        self.bytes.extend_copied(s.as_bytes());
    }

    /// Append one character.
    ///
    /// **Small enough to inline at every call site** (#1864): only an ASCII
    /// character with room left is written here; a wider one, or a full
    /// `Vec`, goes out of line through [`Text::push_slow`]. With the
    /// encoding and the growth inlined, the body kept six callee-saved
    /// registers and was called out of line from fasta's loops.
    #[inline(always)]
    pub fn push(&mut self, c: char) {
        let len = self.bytes.len();
        if c.is_ascii() && len < self.bytes.capacity() {
            // SAFETY: `len < capacity`, so the byte at `len` is allocated,
            // and an ASCII byte keeps the text UTF-8.
            unsafe {
                self.bytes.as_mut_ptr().add(len).write(c as u8);
                self.bytes.set_len(len + 1);
            }
        } else {
            let capacity = self.bytes.capacity();
            let (ptr, len, capacity) = Self::push_slow(self.bytes.as_mut_ptr(), len, capacity, c);
            // SAFETY: `push_slow` returned the buffer of the bytes whose
            // parts it took, grown where it had to, with `c` written after
            // `len`: written over the old parts without dropping them, it has
            // one owner again. Where `push_slow` does not return (a refused
            // growth, or an abort), the place still holds the old parts.
            unsafe {
                std::ptr::write(
                    &mut self.bytes,
                    PlacedVec::from_raw_parts_in(ptr, len, capacity, Address),
                );
            }
        }
    }

    /// **Append `s`, its room made at the place the build tells** (D19),
    /// or the task ends (D6).
    #[inline]
    #[track_caller]
    pub fn push_str_in(&mut self, s: &str, place: impl Place) {
        if self.bytes.capacity() - self.bytes.len() < s.len() {
            crate::list::grow_in_place_at(&mut self.bytes, place, s.len());
        }
        self.bytes.extend_copied(s.as_bytes());
    }

    /// **Append one character, grown at the place the build tells** (D19):
    /// an ASCII one with room left is written here, as [`Text::push`] does.
    #[inline(always)]
    #[track_caller]
    pub fn push_in(&mut self, c: char, place: impl Place) {
        let len = self.bytes.len();
        if c.is_ascii() && len < self.bytes.capacity() {
            // SAFETY: as in `push`.
            unsafe {
                self.bytes.as_mut_ptr().add(len).write(c as u8);
                self.bytes.set_len(len + 1);
            }
        } else {
            self.push_str_in(c.encode_utf8(&mut [0; 4]), place);
        }
    }

    /// **Formatted text written in, grown at the place the build tells**
    /// (D19), as `write_fmt` through [`fmt::Write`] does.
    #[inline]
    #[track_caller]
    pub fn write_fmt_in(&mut self, args: fmt::Arguments<'_>, place: impl Place) {
        struct Into<'t, P>(&'t mut Text, P);
        impl<P: Place> fmt::Write for Into<'_, P> {
            #[inline]
            fn write_str(&mut self, s: &str) -> fmt::Result {
                self.0.push_str_in(s, self.1);
                Ok(())
            }
        }
        // Writing into a text does not fail: only a `Display` that fails
        // could, and `format!` ignores it as `write_fmt` here does.
        let _ = fmt::Write::write_fmt(&mut Into(self, place), args);
    }

    /// `push`'s other paths: a character wider than a byte, or no room left.
    /// Writes `c` after the first `len` bytes, and hands back the buffer's
    /// pointer, its new length and its capacity, which `push` writes back.
    ///
    /// **The new length comes back too** (#3706): where `push` added
    /// `c.len_utf8()` itself, LLVM shared that addition with the fast path's
    /// `len + 1` at a caller's loop (`mov $1` and a jump per character, 1.8
    /// million instructions of yaml's events bench on `scalars`).
    ///
    /// **It takes the bytes as their parts** (#3172), as `grown` does: out
    /// of line with the text by `&mut`, it let the text's address escape, so
    /// the calling function kept the text's length in memory for all its
    /// appends. The `Vec` rebuilt here is never dropped (`ManuallyDrop`), so
    /// the caller's place stays the parts' one owner; the one way out by
    /// unwinding is `grown`'s refusal, which changes nothing, and after a
    /// growth nothing can unwind: the encoding fits its buffer, and the copy
    /// has its room.
    #[cold]
    #[inline(never)]
    fn push_slow(ptr: *mut u8, len: usize, capacity: usize, c: char) -> (*mut u8, usize, usize) {
        // SAFETY: the parts of a live `Vec`, which `push` read from it.
        let mut bytes =
            ManuallyDrop::new(unsafe { PlacedVec::from_raw_parts_in(ptr, len, capacity, Address) });
        let mut buf = [0; 4];
        let encoded = c.encode_utf8(&mut buf).as_bytes();
        if capacity - len < encoded.len() {
            grow_in_place(&mut bytes, encoded.len());
        }
        // SAFETY: there is room for `encoded` after `len`, and a stack buffer
        // does not overlap the `Vec`'s; whole UTF-8 keeps the text UTF-8.
        unsafe {
            std::ptr::copy_nonoverlapping(
                encoded.as_ptr(),
                bytes.as_mut_ptr().add(len),
                encoded.len(),
            );
        }
        (bytes.as_mut_ptr(), len + encoded.len(), bytes.capacity())
    }

    /// The text, unchecked: it only ever grew by whole `str`s.
    #[inline]
    pub fn as_str(&self) -> &str {
        // SAFETY: every append is a whole `str`, and every change keeps it one.
        unsafe { std::str::from_utf8_unchecked(&self.bytes) }
    }

    /// The text, to change as a `str` changes, which keeps it UTF-8.
    #[inline]
    pub fn as_mut_str(&mut self) -> &mut str {
        // SAFETY: as `as_str`; a `&mut str` can only be changed into UTF-8.
        unsafe { std::str::from_utf8_unchecked_mut(&mut self.bytes) }
    }

    /// Its bytes.
    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// **The bytes of `x` where `T` is `Text`**, `None` for every other type
    /// (`text_key::same`, a constant once inlined): how a map that holds keys
    /// of any type reads a text key's bytes to hash them itself (`nikaia-std`'s
    /// `map.rs`). They are the bytes `Text`'s `Hash` and `==` read, as its
    /// `str`'s.
    #[inline(always)]
    pub fn bytes_of<T: ?Sized>(x: &T) -> Option<&[u8]> {
        if text_key::same::<T, Text>() {
            // SAFETY: `T`'s id is `Text`'s, and `Text` has no lifetime that
            // the id could have left out, so `T` is `Text`: sized, and a thin
            // cast keeps the address. The bytes are borrowed for the borrow of
            // `x`.
            return Some(unsafe { &*(x as *const T as *const Text) }.as_bytes());
        }
        None
    }

    /// Its bytes, as the list they are.
    #[inline]
    pub fn into_bytes(self) -> List<u8> {
        List::of(self.bytes)
    }

    /// `bytes` as text where they are UTF-8, in their place.
    #[inline]
    pub fn from_utf8(bytes: List<u8>) -> Result<Text, std::str::Utf8Error> {
        Text::try_from_utf8(bytes).map_err(|(_, e)| e)
    }

    /// [`Text::from_utf8`], the bytes handed back with the failure, so that
    /// whoever reports it can point into them.
    #[inline]
    pub fn try_from_utf8(bytes: List<u8>) -> Result<Text, (List<u8>, std::str::Utf8Error)> {
        match std::str::from_utf8(&bytes) {
            Ok(_) => Ok(Text {
                bytes: bytes.into_items(),
            }),
            Err(e) => Err((bytes, e)),
        }
    }

    /// `bytes` as text, each run that is not UTF-8 written as U+FFFD,
    /// outside every block (D9), as `String::from_utf8_lossy` reads it.
    pub fn from_utf8_lossy(bytes: &[u8]) -> Text {
        match std::string::String::from_utf8_lossy(bytes) {
            std::borrow::Cow::Borrowed(text) => Text::from(text),
            // Taken over as it is (D8): the replaced text is `std`'s already.
            std::borrow::Cow::Owned(text) => Text::from(text),
        }
    }

    /// Drop every byte, keeping the room.
    #[inline]
    pub fn clear(&mut self) {
        self.bytes.clear();
    }

    /// Keep the first `len` bytes; `len` is on a character's boundary.
    #[inline]
    pub fn truncate(&mut self, len: usize) {
        if len < self.len() {
            assert!(
                self.is_char_boundary(len),
                "new_len does not lie on a char boundary"
            );
            self.bytes.truncate(len);
        }
    }

    /// The last character, taken out.
    #[inline]
    pub fn pop(&mut self) -> Option<char> {
        let c = self.chars().next_back()?;
        self.bytes.truncate(self.len() - c.len_utf8());
        Some(c)
    }

    /// Take out the character at byte `at`.
    #[inline]
    pub fn remove(&mut self, at: usize) -> char {
        let Some(c) = self[at..].chars().next() else {
            panic!("cannot remove a char from the end of a string")
        };
        self.bytes.drain(at..at + c.len_utf8());
        c
    }

    /// Put `c` at byte `at`, a character's boundary.
    #[inline]
    pub fn insert(&mut self, at: usize, c: char) {
        self.insert_str(at, c.encode_utf8(&mut [0; 4]));
    }

    /// Put `s` at byte `at`, a character's boundary.
    #[inline]
    pub fn insert_str(&mut self, at: usize, s: &str) {
        assert!(
            self.is_char_boundary(at),
            "assertion failed: self.is_char_boundary(idx)"
        );
        self.bytes.extend_copied(s.as_bytes());
        // The new bytes are at the end: turned to `at`, the rest after them.
        self.bytes[at..].rotate_right(s.len());
    }

    /// Keep the characters `keep` says yes to.
    #[inline]
    pub fn retain(&mut self, mut keep: impl FnMut(char) -> bool) {
        let mut kept = Text::with_capacity_in(self.len(), self.place());
        for c in self.chars() {
            if keep(c) {
                kept.push(c);
            }
        }
        *self = kept;
    }

    /// Take out the bytes of `range` (on characters' boundaries) as text
    /// outside.
    #[inline]
    pub fn drain<R: RangeBounds<usize>>(&mut self, range: R) -> Text {
        let (start, end) = bounds(range, self.len());
        let taken = Text::from_str_in(&self[start..end], crate::place::Outside);
        self.bytes.drain(start..end);
        taken
    }

    /// **Keep only the bytes `start..end`** (on characters' boundaries), in
    /// this buffer: one move of the kept part to the front, and nothing
    /// copied out, as [`Text::drain`] does (ADR-text-representation-v2 D32, #1589).
    #[inline]
    pub fn keep_only(&mut self, start: usize, end: usize) {
        assert!(
            start <= end && self.is_char_boundary(start) && self.is_char_boundary(end),
            "assertion failed: a cut on characters' boundaries"
        );
        self.bytes.truncate(end);
        self.bytes.drain(..start);
    }

    /// The text from byte `at` on, as new text in the same place.
    #[inline]
    pub fn split_off(&mut self, at: usize) -> Text {
        assert!(
            self.is_char_boundary(at),
            "assertion failed: self.is_char_boundary(at)"
        );
        Text {
            bytes: self.bytes.split_off_placed(at),
        }
    }

    /// A copy built at `place` (`Clone` builds outside, as the map's does).
    #[inline]
    pub fn clone_in(&self, place: impl Place) -> Text {
        Text::from_str_in(self, place)
    }

    /// Whether its memory is the global allocator's ([`List::is_outside`]).
    #[inline]
    pub fn is_outside(&self) -> bool {
        self.bytes.is_outside()
    }

    /// ASCII letters made lower case where they are, which keeps the UTF-8
    /// valid.
    #[inline]
    pub fn make_ascii_lowercase(&mut self) {
        self.bytes.make_ascii_lowercase();
    }
}

/// `range`'s start and end in a text of `len` bytes.
fn bounds<R: RangeBounds<usize>>(range: R, len: usize) -> (usize, usize) {
    use std::ops::Bound;
    let start = match range.start_bound() {
        Bound::Included(&n) => n,
        Bound::Excluded(&n) => n + 1,
        Bound::Unbounded => 0,
    };
    let end = match range.end_bound() {
        Bound::Included(&n) => n + 1,
        Bound::Excluded(&n) => n,
        Bound::Unbounded => len,
    };
    (start, end)
}

impl Default for Text {
    #[inline]
    fn default() -> Text {
        Text::new()
    }
}

impl Deref for Text {
    type Target = str;

    #[inline]
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl DerefMut for Text {
    #[inline]
    fn deref_mut(&mut self) -> &mut str {
        self.as_mut_str()
    }
}

impl Borrow<str> for Text {
    #[inline]
    fn borrow(&self) -> &str {
        self
    }
}

impl AsRef<str> for Text {
    #[inline]
    fn as_ref(&self) -> &str {
        self
    }
}

/// A text names a file as a `String` does (`Path::new(&text)`).
impl AsRef<std::ffi::OsStr> for Text {
    #[inline]
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.as_str().as_ref()
    }
}

impl AsRef<std::path::Path> for Text {
    #[inline]
    fn as_ref(&self) -> &std::path::Path {
        self.as_str().as_ref()
    }
}

impl AsRef<[u8]> for Text {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// **A block's text is a buffer views are cut from**, as a `String` is: a
/// keep holds it and finds its views in it again by address (#490).
#[cfg(feature = "tether")]
impl tether::Viewed for Text {
    #[inline]
    fn bytes(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// **Owned text has no view to carry**: carried into a keep's handles as it
/// is, as `String` is (#490).
#[cfg(feature = "tether")]
impl<'a> tether::Rebase<'a> for Text {
    type At = Text;
    #[inline]
    fn rebase<const N: usize>(self, _keeps: &tether::Keeps<'a, N>) -> Text {
        self
    }
}

/// **A clone is built outside** (D9), as the map's is; [`Text::clone_in`]
/// places it.
impl Clone for Text {
    #[inline]
    fn clone(&self) -> Text {
        self.clone_in(crate::place::Outside)
    }
}

impl Hash for Text {
    /// As the `str`'s, so text hashes as `String` does and a map keyed by
    /// text keeps its order.
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl PartialEq for Text {
    #[inline]
    fn eq(&self, other: &Text) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Text {}

impl PartialOrd for Text {
    #[inline]
    fn partial_cmp(&self, other: &Text) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Text {
    #[inline]
    fn cmp(&self, other: &Text) -> std::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

/// Text compared with the other forms of text, both ways round.
macro_rules! compared {
    ($($other:ty),*) => {$(
        impl PartialEq<$other> for Text {
            #[inline]
            fn eq(&self, other: &$other) -> bool {
                self.as_str() == &other[..]
            }
        }

        impl PartialEq<Text> for $other {
            #[inline]
            fn eq(&self, other: &Text) -> bool {
                &self[..] == other.as_str()
            }
        }
    )*};
}

compared!(str, &str, String);

impl fmt::Write for Text {
    #[inline]
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.push_str(s);
        Ok(())
    }

    #[inline]
    fn write_char(&mut self, c: char) -> fmt::Result {
        self.push(c);
        Ok(())
    }
}

impl fmt::Display for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}

impl fmt::Debug for Text {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl From<&str> for Text {
    #[inline]
    fn from(s: &str) -> Text {
        Text::from_str_in(s, crate::place::Outside)
    }
}

impl From<&String> for Text {
    #[inline]
    fn from(s: &String) -> Text {
        Text::from_str_in(s, crate::place::Outside)
    }
}

/// A copy of a text, outside every block, as `String::from(&String)` is
/// (#490: `names.first().map(String::from)`).
impl From<&Text> for Text {
    #[inline]
    fn from(s: &Text) -> Text {
        Text::from_str_in(s.as_str(), crate::place::Outside)
    }
}

impl From<char> for Text {
    #[inline]
    fn from(c: char) -> Text {
        let mut text = Text::new();
        text.push(c);
        text
    }
}

/// **A Rust `String` is taken over as it is** (D8), outside every block.
impl From<String> for Text {
    #[inline]
    fn from(s: String) -> Text {
        Text {
            bytes: List::from(s.into_bytes()).into_items(),
        }
    }
}

/// **Toward Rust text crosses as it is** (D8) where its memory is the
/// global allocator's ([`From<List<T>>`](List) for `Vec<T>`).
impl From<Text> for String {
    #[inline]
    fn from(text: Text) -> String {
        let bytes: Vec<u8> = List::of(text.bytes).into();
        // SAFETY: the bytes are the text's, UTF-8.
        unsafe { String::from_utf8_unchecked(bytes) }
    }
}

/// **A path made of text** takes the text's memory as Rust's `String` does
/// (D8): `PathBuf::from(text)`.
impl From<Text> for std::path::PathBuf {
    #[inline]
    fn from(text: Text) -> std::path::PathBuf {
        std::path::PathBuf::from(String::from(text))
    }
}

/// A copy toward Rust's `String`, for an API that wants one.
impl From<&Text> for String {
    #[inline]
    fn from(text: &Text) -> String {
        String::from(text.as_str())
    }
}

/// An operating system's text, as `OsString::from(String)` makes one (D8).
impl From<Text> for std::ffi::OsString {
    #[inline]
    fn from(text: Text) -> std::ffi::OsString {
        std::ffi::OsString::from(String::from(text))
    }
}

/// **An error that is text**, as `Box<dyn Error>` takes a `String`.
impl From<Text> for Box<dyn std::error::Error> {
    #[inline]
    fn from(text: Text) -> Box<dyn std::error::Error> {
        Box::from(String::from(text))
    }
}

/// An error that is text, to be sent to another thread.
impl From<Text> for Box<dyn std::error::Error + Send + Sync> {
    #[inline]
    fn from(text: Text) -> Box<dyn std::error::Error + Send + Sync> {
        Box::from(String::from(text))
    }
}

impl Extend<char> for Text {
    #[inline]
    fn extend<I: IntoIterator<Item = char>>(&mut self, chars: I) {
        let chars = chars.into_iter();
        self.reserve(chars.size_hint().0);
        for c in chars {
            self.push(c);
        }
    }
}

impl<'a> Extend<&'a char> for Text {
    #[inline]
    fn extend<I: IntoIterator<Item = &'a char>>(&mut self, chars: I) {
        self.extend(chars.into_iter().copied());
    }
}

/// Every form of text appended whole.
macro_rules! appended {
    ($([$($lt:lifetime)?] $part:ty),*) => {$(
        impl<$($lt)?> Extend<$part> for Text {
            #[inline]
            fn extend<I: IntoIterator<Item = $part>>(&mut self, parts: I) {
                for part in parts {
                    self.push_str(&part);
                }
            }
        }

        impl<$($lt)?> FromIterator<$part> for Text {
            #[inline]
            fn from_iter<I: IntoIterator<Item = $part>>(parts: I) -> Text {
                let mut text = Text::new();
                text.extend(parts);
                text
            }
        }
    )*};
}

appended!(['a] &'a str, [] String, [] Text, ['a] &'a Text, ['a] &'a String);

/// **`.collect()` builds outside** (D9).
impl FromIterator<char> for Text {
    #[inline]
    fn from_iter<I: IntoIterator<Item = char>>(chars: I) -> Text {
        let mut text = Text::new();
        text.extend(chars);
        text
    }
}

impl<'a> FromIterator<&'a char> for Text {
    #[inline]
    fn from_iter<I: IntoIterator<Item = &'a char>>(chars: I) -> Text {
        chars.into_iter().copied().collect()
    }
}

impl Add<&str> for Text {
    type Output = Text;

    #[inline]
    fn add(mut self, s: &str) -> Text {
        self.push_str(s);
        self
    }
}

impl AddAssign<&str> for Text {
    #[inline]
    fn add_assign(&mut self, s: &str) {
        self.push_str(s);
    }
}

/// **`s` in upper case, built at `place`**, as `str::to_uppercase` makes it,
/// with no `String` between.
pub fn to_uppercase(s: &str, place: impl Place) -> Text {
    let mut text = Text::with_capacity_in(s.len(), place);
    for c in s.chars() {
        if c.is_ascii() {
            text.bytes.push_or_end(c.to_ascii_uppercase() as u8);
        } else {
            text.extend(c.to_uppercase());
        }
    }
    text
}

/// **`s` in lower case, built at `place`**, as `str::to_lowercase` makes it.
/// A capital sigma's lower case depends on the letters around it (a final
/// `ς`), by Unicode properties `std` does not hand out; text with one is
/// made by `str::to_lowercase` and copied in, once.
pub fn to_lowercase(s: &str, place: impl Place) -> Text {
    if s.contains('Σ') {
        return Text::from_str_in(&s.to_lowercase(), place);
    }
    let mut text = Text::with_capacity_in(s.len(), place);
    for c in s.chars() {
        if c.is_ascii() {
            text.bytes.push_or_end(c.to_ascii_lowercase() as u8);
        } else {
            text.extend(c.to_lowercase());
        }
    }
    text
}

/// **What [`replace`] and [`replacen`] look for**: the patterns the emitter
/// writes, a text or a character (`str::Pattern` is not stable Rust).
pub trait Needle {
    /// Where it is found in `s`, and what it matched, as `match_indices`.
    fn found_in(self, s: &str) -> impl Iterator<Item = (usize, &str)>;
    /// The one ASCII byte it is, if it is one: what `str::replace` rewrites
    /// byte for byte.
    #[inline]
    fn one_byte(&self) -> Option<u8> {
        None
    }
}

impl Needle for &str {
    #[inline]
    fn found_in(self, s: &str) -> impl Iterator<Item = (usize, &str)> {
        s.match_indices(self)
    }
    #[inline]
    fn one_byte(&self) -> Option<u8> {
        match self.as_bytes() {
            [byte] => Some(*byte),
            _ => None,
        }
    }
}

impl Needle for &String {
    #[inline]
    fn found_in(self, s: &str) -> impl Iterator<Item = (usize, &str)> {
        s.match_indices(self.as_str())
    }
    #[inline]
    fn one_byte(&self) -> Option<u8> {
        self.as_str().one_byte()
    }
}

impl Needle for &Text {
    #[inline]
    fn found_in(self, s: &str) -> impl Iterator<Item = (usize, &str)> {
        s.match_indices(self.as_str())
    }
    #[inline]
    fn one_byte(&self) -> Option<u8> {
        self.as_str().one_byte()
    }
}

impl Needle for char {
    #[inline]
    fn found_in(self, s: &str) -> impl Iterator<Item = (usize, &str)> {
        s.match_indices(self)
    }
    #[inline]
    fn one_byte(&self) -> Option<u8> {
        u8::try_from(*self).ok().filter(u8::is_ascii)
    }
}

/// **`s` with every `from` replaced by `to`, built at `place`**, as
/// `str::replace` makes it.
pub fn replace(s: &str, from: impl Needle, to: &str, place: impl Place) -> Text {
    replacen(s, from, to, usize::MAX, place)
}

/// **`s` with the first `count` of `from` replaced by `to`, built at
/// `place`**, as `str::replacen` makes it.
pub fn replacen(s: &str, from: impl Needle, to: &str, count: usize, place: impl Place) -> Text {
    let mut text = Text::with_capacity_in(s.len(), place);
    let mut last = 0;
    for (at, found) in from.found_in(s).take(count) {
        text.push_str(&s[last..at]);
        text.push_str(to);
        last = at + found.len();
    }
    text.push_str(&s[last..]);
    text
}

/// **`text` with every `from` replaced by `to`, in its own buffer**
/// ([ADR-text-representation-v2](../../../../docs/specification/adr/adr-text-representation-v2.md)
/// D34): what [`replace`] makes, where the old text is not read again.
pub fn replace_in<N: Needle + Copy>(text: &mut Text, from: N, to: &str) {
    replacen_in(text, from, to, usize::MAX);
}

/// **`text` with the first `count` of `from` replaced by `to`, in its own
/// buffer** (ADR-text-representation-v2 D34): what [`replacen`] makes, with no new
/// allocation where the room suffices. A replacement not longer than the
/// match is one pass forward and then a cut; a longer one first moves the
/// text back by what it grows (room is reserved for that), and the same pass
/// then writes from the front, which never overtakes what it reads. An empty
/// needle, which matches between every two characters, is made as
/// [`replacen`] makes it.
pub fn replacen_in<N: Needle + Copy>(text: &mut Text, from: N, to: &str, count: usize) {
    // One ASCII byte for one is rewritten where it stands, as `str::replace`
    // does it, with no search (#1589): both are whole characters, so the
    // text stays UTF-8.
    if let (Some(old), [new]) = (from.one_byte(), to.as_bytes()) {
        if count == usize::MAX {
            for byte in text.bytes.iter_mut() {
                if *byte == old {
                    *byte = *new;
                }
            }
        } else {
            for byte in text
                .bytes
                .iter_mut()
                .filter(|byte| **byte == old)
                .take(count)
            {
                *byte = *new;
            }
        }
        return;
    }
    let mut found = 0;
    let mut matched = 0;
    let mut empty = false;
    for (_, it) in from.found_in(text.as_str()).take(count) {
        empty |= it.is_empty();
        found += 1;
        matched += it.len();
    }
    if empty {
        *text = replacen(text.as_str(), from, to, count, text.place());
        return;
    }
    if found == 0 {
        return;
    }
    let old = text.len();
    let new = old - matched + found * to.len();
    let shift = new.saturating_sub(old);
    if shift > 0 {
        text.reserve(shift);
    }
    let base = text.bytes.as_mut_ptr();
    if shift > 0 {
        // SAFETY: `reserve` made room for `old + shift == new` bytes; the
        // text moves back by `shift` (`copy` allows the overlap), and every
        // byte below `new` is then written, so `set_len` exposes no
        // uninitialised byte.
        unsafe {
            std::ptr::copy(base, base.add(shift), old);
            text.bytes.set_len(new);
        }
    }
    let end = shift + old;
    let mut read = shift;
    let mut write = 0;
    for _ in 0..found {
        // SAFETY: `read..end` is the old text from a character's boundary on
        // (the start or the end of a match), not yet written over: `write`
        // stays at or below `read`, since the growth so far is at most the
        // `shift` the text was moved by. The `str` ends before any write.
        let (at, len) = {
            let rest = unsafe {
                std::str::from_utf8_unchecked(std::slice::from_raw_parts(
                    base.add(read),
                    end - read,
                ))
            };
            match from.found_in(rest).next() {
                Some((at, it)) => (at, it.len()),
                None => break,
            }
        };
        // SAFETY: both ranges lie below `end`, within the buffer; `copy`
        // allows the overlap of what is kept, and `to` is not this buffer
        // (it is borrowed apart from the `&mut` text). `write + at +
        // to.len()` stays at or below `read + at + len`, so nothing unread is
        // written over.
        unsafe {
            std::ptr::copy(base.add(read), base.add(write), at);
            std::ptr::copy_nonoverlapping(to.as_ptr(), base.add(write + at), to.len());
        }
        write += at + to.len();
        read += at + len;
    }
    // SAFETY: the rest of the old text moves to `write`, at or below `read`;
    // what stands below `write + end - read == new` is whole characters.
    unsafe {
        std::ptr::copy(base.add(read), base.add(write), end - read);
        text.bytes.set_len(write + end - read);
    }
}

/// **`s`, `times` over, built at `place`**, as `str::repeat` makes it.
pub fn repeat(s: &str, times: usize, place: impl Place) -> Text {
    let Some(len) = s.len().checked_mul(times) else {
        panic!("capacity overflow")
    };
    let mut text = Text::with_capacity_in(len, place);
    for _ in 0..times {
        text.push_str(s);
    }
    text
}

/// **`parts` with `between` between each two, built at `place`**, as
/// `[S]::join` makes it.
pub fn join<S: Borrow<str>>(parts: &[S], between: &str, place: impl Place) -> Text {
    let len = parts.iter().map(|part| part.borrow().len()).sum::<usize>()
        + between.len() * parts.len().saturating_sub(1);
    let mut text = Text::with_capacity_in(len, place);
    for (n, part) in parts.iter().enumerate() {
        if n > 0 {
            text.push_str(between);
        }
        text.push_str(part.borrow());
    }
    text
}

/// **`format!`, built at `place`**: `format(place, format_args!(...))`.
/// Written on the stack first ([`Formatted`]), so the text is one allocation
/// of its exact size; past [`SHORT`] bytes it is on the heap and grows
/// (#4772).
pub fn format(place: impl Place, args: fmt::Arguments<'_>) -> Text {
    match args.as_str() {
        Some(s) => Text::from_str_in(s, place),
        None => Formatted::at(place, args).into_text(),
    }
}

/// **[`format`] into a text with room for `room` bytes from the start**
/// (#4772): one allocation where what is written fits, and `format`'s growth
/// where it does not.
#[inline]
pub fn format_sized(place: impl Place, room: usize, args: fmt::Arguments<'_>) -> Text {
    let mut text = Text::with_capacity_in(room, place);
    fmt::Write::write_fmt(&mut text, args).expect(FAILED);
    text
}

/// What a `Display` that fails stops the program with, as `std`'s `format!`.
const FAILED: &str = "a Display implementation returned an error unexpectedly";

/// How many bytes a [`Formatted`] holds on the stack.
pub const SHORT: usize = 128;

/// **Formatted text that is only read** (#4772): up to [`SHORT`] bytes in the
/// value itself, with no allocation; a longer one is a [`Text`] at `P`.
pub struct Formatted<P: Place = crate::place::Outside> {
    /// The first `len` bytes are written, by whole `str`s.
    short: [MaybeUninit<u8>; SHORT],
    len: usize,
    /// The whole text once it did not fit; `short` is not read then.
    long: Option<Text>,
    place: P,
}

impl Formatted {
    /// `args`, formatted; a longer text is outside every block.
    #[inline]
    pub fn of(args: fmt::Arguments<'_>) -> Formatted {
        Formatted::at(crate::place::Outside, args)
    }
}

impl<P: Place> Formatted<P> {
    /// `args`, formatted; a longer text is at `place`.
    #[inline]
    pub fn at(place: P, args: fmt::Arguments<'_>) -> Formatted<P> {
        let mut formatted = Formatted {
            short: [const { MaybeUninit::uninit() }; SHORT],
            len: 0,
            long: None,
            place,
        };
        fmt::Write::write_fmt(&mut formatted, args).expect(FAILED);
        formatted
    }

    /// The text as one of its own: a short one copied at its exact size.
    #[inline]
    pub fn into_text(self) -> Text {
        match self.long {
            Some(text) => text,
            None => Text::from_str_in(self.as_str(), self.place),
        }
    }

    /// The text.
    #[inline]
    pub fn as_str(&self) -> &str {
        match &self.long {
            Some(text) => text,
            // SAFETY: `write_str` wrote the first `len` bytes, each time a
            // whole `str`, and `len` never passes `SHORT`.
            None => unsafe {
                std::str::from_utf8_unchecked(std::slice::from_raw_parts(
                    self.short.as_ptr().cast::<u8>(),
                    self.len,
                ))
            },
        }
    }

    /// `s` where the stack has no room for it, or had none before.
    #[cold]
    #[inline(never)]
    fn write_long(&mut self, s: &str) {
        if let Some(text) = &mut self.long {
            text.push_str(s);
            return;
        }
        let mut text = Text::with_capacity_in((self.len + s.len()).max(2 * SHORT), self.place);
        text.push_str(self.as_str());
        text.push_str(s);
        self.long = Some(text);
    }
}

impl<P: Place> fmt::Write for Formatted<P> {
    #[inline]
    fn write_str(&mut self, s: &str) -> fmt::Result {
        if self.long.is_some() || s.len() > SHORT - self.len {
            self.write_long(s);
            return Ok(());
        }
        // SAFETY: `s` fits after the first `len` bytes, and it cannot lie in
        // `short`, which is lent `mut` here.
        unsafe {
            std::ptr::copy_nonoverlapping(
                s.as_ptr(),
                self.short.as_mut_ptr().cast::<u8>().add(self.len),
                s.len(),
            );
        }
        self.len += s.len();
        Ok(())
    }
}

impl<P: Place> Deref for Formatted<P> {
    type Target = str;

    #[inline]
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl<P: Place> AsRef<str> for Formatted<P> {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// A formatted text names a file as a [`Text`] does.
impl<P: Place> AsRef<std::ffi::OsStr> for Formatted<P> {
    #[inline]
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.as_str().as_ref()
    }
}

impl<P: Place> AsRef<std::path::Path> for Formatted<P> {
    #[inline]
    fn as_ref(&self) -> &std::path::Path {
        self.as_str().as_ref()
    }
}

impl<P: Place> AsRef<[u8]> for Formatted<P> {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_str().as_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Block, enter};
    use std::hash::BuildHasher;

    #[test]
    fn text_changes_as_a_string_does() {
        let block = Block::default();
        let _in = enter(&block);
        let mut text = Text::from_str_in("Grüße", crate::place::Block);
        let mut string = String::from("Grüße");
        text.insert_str(2, "ab");
        string.insert_str(2, "ab");
        text.insert(0, 'ü');
        string.insert(0, 'ü');
        assert_eq!(text.remove(2), string.remove(2));
        assert_eq!(text.pop(), string.pop());
        text.push('!');
        string.push('!');
        assert_eq!(text, string);
        text.retain(|c| c != 'a');
        string.retain(|c| c != 'a');
        assert_eq!(text.drain(..3), string.drain(..3).collect::<String>());
        assert_eq!(text.split_off(3), string.split_off(3));
        text.truncate(1);
        string.truncate(1);
        assert_eq!(text, string);
        assert!(!text.is_outside());
        text.make_ascii_uppercase();
        assert_eq!(text.as_str(), string.to_ascii_uppercase());
    }

    #[test]
    fn text_hashes_compares_and_prints_as_a_string() {
        let text: Text = ["ab", "c"].into_iter().collect();
        let string = String::from("abc");
        let hasher = std::collections::hash_map::RandomState::new();
        assert_eq!(hasher.hash_one(&text), hasher.hash_one(&string));
        let next = Text::from("abd");
        assert!(text == string && text == "abc" && "abc" == text && text < next);
        assert_eq!(
            format!("{text:>5}|{text:?}"),
            format!("{string:>5}|{string:?}")
        );
        assert_eq!((text.clone() + "d").as_str(), "abcd");
        assert_eq!(&text[1..], "bc");
        let chars: Text = text.chars().rev().collect();
        assert_eq!(chars, "cba");
        assert!(Text::from_utf8(List::from(vec![0xff_u8])).is_err());
    }

    #[test]
    fn toward_rust_text_outside_crosses_as_it_is() {
        let string = String::from("crosses");
        let at = string.as_ptr();
        let back = String::from(Text::from(string));
        assert_eq!((back.as_ptr(), back.as_str()), (at, "crosses"));
        let block = Block::default();
        let _in = enter(&block);
        let text = Text::from_str_in("copied out", crate::place::Block);
        assert!(!text.is_outside());
        assert_eq!(String::from(text), "copied out");
    }

    #[test]
    fn the_allocating_text_methods_make_what_strs_make() {
        let block = Block::default();
        let _in = enter(&block);
        let at = crate::place::Block;
        for s in ["", "abc", "Grüße, ὈΔΥΣΣΕΎΣ ﬁ İ", "ΣΑΣ σ Σ.", "ǅ ß ŉ"] {
            assert_eq!(to_uppercase(s, at), s.to_uppercase());
            assert_eq!(to_lowercase(s, at), s.to_lowercase());
            assert_eq!(replace(s, "Σ", "<>", at), s.replace("Σ", "<>"));
            assert_eq!(replace(s, "", "-", at), s.replace("", "-"));
            assert_eq!(replacen(s, "s", "", 1, at), s.replacen("s", "", 1));
            assert_eq!(replace(s, 'Σ', "x", at), s.replace('Σ', "x"));
            assert_eq!(replace(s, &Text::from("ü"), "u", at), s.replace("ü", "u"));
            assert_eq!(repeat(s, 3, at), s.repeat(3));
            for (needle, with, count) in [
                ("Σ", "<>", usize::MAX),
                ("Σ", "x", usize::MAX),
                ("ΣΣ", "", usize::MAX),
                ("s", "", 1),
                ("", "-", usize::MAX),
                ("ü", "ue", 1),
                ("a", "a", usize::MAX),
            ] {
                let mut text = Text::from_str_in(s, at);
                replacen_in(&mut text, needle, with, count);
                assert_eq!(text, s.replacen(needle, with, count));
            }
            let mut text = Text::from_str_in(s, at);
            replace_in(&mut text, 'Σ', "σσσ");
            assert_eq!(text, s.replace('Σ', "σσσ"));
        }
        let mut aaa = Text::with_capacity_in(16, at);
        aaa.push_str("aaaa");
        let room = aaa.as_ptr();
        replace_in(&mut aaa, "aa", "b");
        assert_eq!((aaa.as_str(), aaa.as_ptr()), ("bb", room));
        replace_in(&mut aaa, "b", "ccc");
        assert_eq!((aaa.as_str(), aaa.as_ptr()), ("cccccc", room));
        assert_eq!(join(&["a", "b", "c"], ", ", at), ["a", "b", "c"].join(", "));
        assert_eq!(join::<String>(&[], ", ", at), "");
        let n = 42;
        assert_eq!(
            format(at, format_args!("{n:>4}|{:?}", "x")),
            format!("{n:>4}|{:?}", "x")
        );
        assert_eq!(format(at, format_args!("plain")), "plain");
        assert!(!format(at, format_args!("{n}")).is_outside());
    }

    #[test]
    fn bytes_of_reads_the_bytes_of_a_text_and_of_nothing_else() {
        let block = Block::default();
        let _in = enter(&block);
        let text = Text::from_str_in("Grüße", crate::place::Block);
        assert_eq!(Text::bytes_of(&text), Some("Grüße".as_bytes()));
        assert_eq!(Text::bytes_of("Grüße"), None);
        assert_eq!(Text::bytes_of(&String::from("Grüße")), None);
    }

    #[test]
    fn a_formatted_text_is_short_on_the_stack_and_long_on_the_heap() {
        let block = Block::default();
        let _in = enter(&block);
        for n in [0, 1, SHORT - 1, SHORT, SHORT + 1, 3 * SHORT] {
            let part = "ü".repeat(n / 2) + &"x".repeat(n % 2);
            let short = Formatted::of(format_args!("{part}"));
            assert_eq!(short.as_str(), part);
            assert_eq!(short.long.is_some(), n > SHORT);
            assert_eq!(AsRef::<[u8]>::as_ref(&short), part.as_bytes());
            assert_eq!(short.into_text(), part);
            // The text passes the end of the stack in the middle of its parts.
            let both = format!("{n}-{part}-{part}");
            let text = format(crate::place::Block, format_args!("{n}-{part}-{part}"));
            assert_eq!(text, both);
            assert!(!text.is_outside());
        }
    }

    #[test]
    fn a_sized_format_asks_once() {
        let at = crate::place::Outside;
        let (name, i) = ("name12", i64::MIN);
        let before = crate::allocations();
        let text = format_sized(at, name.len() + 21, format_args!("{name}-{i}"));
        assert_eq!(text.capacity(), name.len() + 21);
        assert!(crate::allocations() - before <= 1);
        assert_eq!(text, format!("{name}-{i}"));
        // Too little room still holds the text.
        assert_eq!(format_sized(at, 1, format_args!("{name}-{i}")), text);
        assert_eq!(format_sized(at, 0, format_args!("{}", "")), "");
    }
}
