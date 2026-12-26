//! **`s.find(needle; from:)`** ([ADR-320](../../../docs/specification/adr/adr-320.md)
//! D6): the byte position of the first match at or after `from`, or `None`.
//!
//! The emitter writes `s.find(…)` on text as a call here, because the
//! language below's own `str::find` has another shape - one argument and a
//! `usize` - and an inherent method wins over anything a library adds.

/// **What a text is searched for** (#877): a text, or one `char`, as the
/// language below's own `contains` and `split` take either. A one-byte text
/// is searched as the `char` it is, which is `memchr`; the language below
/// builds a two-way searcher for any `&str`, one byte or not (#617).
pub trait TextNeedle {
    /// The byte position of the first match in `text`.
    fn first_in(&self, text: &str) -> Option<usize>;
    /// The byte position of the last match in `text`.
    fn last_in(&self, text: &str) -> Option<usize>;
    /// `text` with the first `count` matches replaced by `to`.
    fn replaced_in(&self, text: &str, to: &str, count: usize) -> String;
    /// The first `count` matches in `text` replaced by `to`, in `text`'s
    /// own buffer (ADR-text-representation-v2 D34).
    fn replaced_in_place(&self, text: &mut crate::block::Text, to: &str, count: usize);
    /// How many bytes a match of the needle covers.
    fn byte_len(&self) -> usize;
}

impl TextNeedle for str {
    #[inline]
    fn byte_len(&self) -> usize {
        self.len()
    }
    // **A one-byte needle is `memchr`'s search**, as `Bytes::find` is
    // (ADR-320 D6, #743): an ASCII byte of valid UTF-8 is a whole scalar, so
    // where it stands is a boundary; the crate's search costs a third of
    // `str::find(char)`'s on a short row.
    #[inline]
    fn first_in(&self, text: &str) -> Option<usize> {
        match one_byte(self) {
            Some(byte) => first_byte(byte as u8, text.as_bytes()),
            None => text.find(self),
        }
    }
    #[inline]
    fn last_in(&self, text: &str) -> Option<usize> {
        match one_byte(self) {
            Some(byte) => memchr::memrchr(byte as u8, text.as_bytes()),
            None => text.rfind(self),
        }
    }
    #[inline]
    fn replaced_in(&self, text: &str, to: &str, count: usize) -> String {
        match one_byte(self) {
            Some(byte) => text.replacen(byte, to, count),
            None => text.replacen(self, to, count),
        }
    }
    #[inline]
    fn replaced_in_place(&self, text: &mut crate::block::Text, to: &str, count: usize) {
        match one_byte(self) {
            Some(byte) => task_block::text::replacen_in(text, byte, to, count),
            None => task_block::text::replacen_in(text, self, to, count),
        }
    }
}

impl TextNeedle for String {
    #[inline]
    fn byte_len(&self) -> usize {
        self.len()
    }
    #[inline]
    fn first_in(&self, text: &str) -> Option<usize> {
        self.as_str().first_in(text)
    }
    #[inline]
    fn last_in(&self, text: &str) -> Option<usize> {
        self.as_str().last_in(text)
    }
    #[inline]
    fn replaced_in(&self, text: &str, to: &str, count: usize) -> String {
        self.as_str().replaced_in(text, to, count)
    }
    #[inline]
    fn replaced_in_place(&self, text: &mut crate::block::Text, to: &str, count: usize) {
        self.as_str().replaced_in_place(text, to, count);
    }
}

/// A block's text is searched for as a `String` is (#490).
impl TextNeedle for crate::block::Text {
    #[inline]
    fn byte_len(&self) -> usize {
        self.as_str().len()
    }
    #[inline]
    fn first_in(&self, text: &str) -> Option<usize> {
        self.as_str().first_in(text)
    }
    #[inline]
    fn last_in(&self, text: &str) -> Option<usize> {
        self.as_str().last_in(text)
    }
    #[inline]
    fn replaced_in(&self, text: &str, to: &str, count: usize) -> String {
        self.as_str().replaced_in(text, to, count)
    }
    #[inline]
    fn replaced_in_place(&self, text: &mut crate::block::Text, to: &str, count: usize) {
        self.as_str().replaced_in_place(text, to, count);
    }
}

impl TextNeedle for char {
    #[inline]
    fn byte_len(&self) -> usize {
        self.len_utf8()
    }
    #[inline]
    fn first_in(&self, text: &str) -> Option<usize> {
        if self.is_ascii() {
            return first_byte(*self as u8, text.as_bytes());
        }
        text.find(*self)
    }
    #[inline]
    fn last_in(&self, text: &str) -> Option<usize> {
        if self.is_ascii() {
            return memchr::memrchr(*self as u8, text.as_bytes());
        }
        text.rfind(*self)
    }
    #[inline]
    fn replaced_in(&self, text: &str, to: &str, count: usize) -> String {
        text.replacen(*self, to, count)
    }
    #[inline]
    fn replaced_in_place(&self, text: &mut crate::block::Text, to: &str, count: usize) {
        task_block::text::replacen_in(text, *self, to, count);
    }
}

impl<T: TextNeedle + ?Sized> TextNeedle for &T {
    #[inline]
    fn byte_len(&self) -> usize {
        (**self).byte_len()
    }
    #[inline]
    fn first_in(&self, text: &str) -> Option<usize> {
        (**self).first_in(text)
    }
    #[inline]
    fn last_in(&self, text: &str) -> Option<usize> {
        (**self).last_in(text)
    }
    #[inline]
    fn replaced_in(&self, text: &str, to: &str, count: usize) -> String {
        (**self).replaced_in(text, to, count)
    }
    #[inline]
    fn replaced_in_place(&self, text: &mut crate::block::Text, to: &str, count: usize) {
        (**self).replaced_in_place(text, to, count);
    }
}

/// The first match of `needle` in `text` at or after the byte `from`.
///
/// `from` may be any byte position: UTF-8 is self-synchronising, so a match
/// of a valid needle always starts on a scalar, and a search begun inside one
/// finds the next match. A `from` before the start searches from the start; one
/// past the end finds nothing.
#[inline]
pub fn find<N: TextNeedle + ?Sized>(text: &str, needle: &N, from: i64) -> Option<i64> {
    let mut start = usize::try_from(from.max(0)).ok()?;
    if start > text.len() {
        return None;
    }
    while !text.is_char_boundary(start) {
        start += 1;
    }
    let at = needle.first_in(&text[start..])?;
    i64::try_from(start + at).ok()
}

/// **Where `byte` first stands in `hay`** (#3358): `memchr`'s answer, with
/// the first 16 bytes compared inline. The crate is built for long
/// haystacks: each call pays its run-time choice of searcher and a prologue
/// before the first compare, about 55 instructions a row of 1BRC's
/// `naive.nika`, whose `;` stands within 16 bytes of a line of 15 on average.
/// So a haystack of 8 bytes or more has its head read as two words, the
/// second at 8 or, in one shorter than 16, ending at its end (the two
/// overlap, and a hit in the first decides first); only the rest past 16
/// bytes, and a haystack below 8, go to `memchr`. The words are safe Rust,
/// so this crate stays free of `unsafe` (ADR-218).
#[inline]
fn first_byte(byte: u8, hay: &[u8]) -> Option<usize> {
    let len = hay.len();
    if len < 8 {
        return memchr::memchr(byte, hay);
    }
    let splat = u64::from_ne_bytes([byte; 8]);
    let first = word_at(hay, 0);
    if let Some(at) = first_in_word(first, splat) {
        return Some(at);
    }
    let second_at = (len - 8).min(8);
    if let Some(at) = first_in_word(word_at(hay, second_at), splat) {
        return Some(second_at + at);
    }
    if len <= 16 {
        return None;
    }
    memchr::memchr(byte, &hay[16..]).map(|at| at + 16)
}

/// The 8 bytes of `hay` from `at`, little-endian, so that the first byte is
/// the lowest. The caller keeps `at + 8` within `hay`.
#[inline(always)]
fn word_at(hay: &[u8], at: usize) -> u64 {
    let bytes: &[u8; 8] = hay[at..]
        .first_chunk()
        .expect("the caller keeps 8 bytes from `at`");
    u64::from_le_bytes(*bytes)
}

/// The first byte of `word` (lowest first) equal to the byte `splat` holds
/// eight times. A byte of `word ^ splat` is zero where they are equal; the
/// subtraction borrows into the byte above a zero byte only, so the lowest
/// flagged byte is the first zero exactly.
#[inline(always)]
fn first_in_word(word: u64, splat: u64) -> Option<usize> {
    const LOW: u64 = u64::from_ne_bytes([0x01; 8]);
    const HIGH: u64 = u64::from_ne_bytes([0x80; 8]);
    let x = word ^ splat;
    let zero = x.wrapping_sub(LOW) & !x & HIGH;
    (zero != 0).then(|| (zero.trailing_zeros() / 8) as usize)
}

/// The `char` a one-byte needle is. A byte of valid UTF-8 that is a whole
/// scalar is ASCII, so the two match the same places.
#[inline]
fn one_byte(needle: &str) -> Option<char> {
    match needle.as_bytes() {
        [byte] => Some(char::from(*byte)),
        _ => None,
    }
}

/// `text` cut in two at the byte position `at` (#616): what stands before it
/// and what from it on. A position before the start, past the end or off a
/// scalar's start stops the program, as the language below's `split_at` does.
/// The stop names the program's line, not this one (ADR-300 D10), so it is
/// `#[track_caller]`.
#[inline]
#[track_caller]
pub fn split_at(text: &str, at: i64) -> (&str, &str) {
    let Ok(at) = usize::try_from(at) else {
        panic!("byte index {at} is before the start of the text")
    };
    text.split_at(at)
}

/// The byte position of the last match of `needle` in `text`.
#[inline]
pub fn rfind<N: TextNeedle + ?Sized>(text: &str, needle: &N) -> Option<i64> {
    i64::try_from(needle.last_in(text)?).ok()
}

/// `text` with the first `count` matches of `from` replaced by `to`; a `count`
/// of 0 or less replaces nothing.
#[inline]
pub fn replacen<N: TextNeedle + ?Sized>(
    text: &str,
    from: &N,
    to: &str,
    count: i64,
) -> crate::block::Text {
    crate::block::Text::from(from.replaced_in(text, to, usize::try_from(count).unwrap_or(0)))
}

/// **`text = text.replace(from, to)` works in the text's buffer**
/// ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md)
/// D34): the emitter writes this call where the old text is not read again.
/// Rust because the bytes are written in place (approved for #1589).
#[inline]
pub fn replace_in<N: TextNeedle + ?Sized>(text: &mut crate::block::Text, from: &N, to: &str) {
    from.replaced_in_place(text, to, usize::MAX);
}

/// `replace_in` of the first `count` matches; a `count` of 0 or less
/// replaces nothing, as [`replacen`].
#[inline]
pub fn replacen_in<N: TextNeedle + ?Sized>(
    text: &mut crate::block::Text,
    from: &N,
    to: &str,
    count: i64,
) {
    from.replaced_in_place(text, to, usize::try_from(count).unwrap_or(0));
}

/// **A `replace` on the text another `replace` made works in that text's
/// buffer** (ADR-text-representation-v2 D34): the link after the first of a chain, or
/// a `let`'s text at its last use (a view is copied).
#[inline]
pub fn replaced<G: crate::index::GivenText, N: TextNeedle + ?Sized>(
    text: G,
    from: &N,
    to: &str,
) -> crate::block::Text {
    let mut text = text.given_whole();
    replace_in(&mut text, from, to);
    text
}

/// `replaced` of the first `count` matches.
#[inline]
pub fn replacedn<G: crate::index::GivenText, N: TextNeedle + ?Sized>(
    text: G,
    from: &N,
    to: &str,
    count: i64,
) -> crate::block::Text {
    let mut text = text.given_whole();
    replacen_in(&mut text, from, to, count);
    text
}
