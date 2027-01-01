// A position in a text, `text::Pos`, and the cuts at one
// ([ADR-text-positions-v3](../../../docs/specification/adr/adr-text-positions-v3.md) D1, D3).
//
// Included into `text` (see `lib.rs`), so the items below are `text::Pos` and
// `text::TextPositions`.

/// **A boundary in one text** (ADR-text-positions-v3 D1): between two scalars, or at either
/// end. Below the language it is a byte offset, a machine word; no number
/// becomes one, and it takes no arithmetic. Two positions of one text compare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Pos(usize);

impl Pos {
    /// The position at byte `at` of a text, which the caller has found on a
    /// scalar's start or at an end: only `std` makes one.
    #[inline]
    pub(crate) fn at(at: usize) -> Pos {
        Pos(at)
    }

    /// The start of every text, the default of an option `from: text::Pos =
    /// s.start()` that was left out at a method call (#673): the lowering
    /// writes it, never a program.
    #[doc(hidden)]
    pub const START: Pos = Pos(0);

    /// Its byte offset, for a cut at proven positions (ADR-text-positions-v3
    /// D8): the lowering hands it to `proven::text_cut`, never a program.
    #[doc(hidden)]
    #[inline]
    pub fn byte(self) -> usize {
        self.0
    }

    /// `p.bytes()` (ADR-text-positions-v3 D11): the bytes from the start of
    /// its text up to it, the offset it already is.
    #[inline]
    pub fn bytes(self) -> i64 {
        self.0 as i64
    }
}

/// `p.scalars()` (ADR-text-positions-v3 D11), handed the text the compiler
/// found `p` belongs to (D5): the scalars before `p`, one pass over them.
#[inline]
pub fn scalars_before(text: &str, p: Pos) -> i64 {
    text[..p.0].chars().count() as i64
}

/// **The two ends of `between` at proven positions** (ADR-text-positions-v3
/// D3, D8): their bytes, `q` before `p` stops the program as `between` does.
#[doc(hidden)]
#[inline]
#[track_caller]
pub fn between_bytes(p: Pos, q: Pos) -> (usize, usize) {
    if q.0 < p.0 {
        between_backwards(p.0, q.0)
    }
    (p.0, q.0)
}

/// `s.start()`, `s.end()` and the cuts `before`, `after` and `between`
/// (ADR-text-positions-v3 D1, D3): each cut a view of the text.
pub trait TextPositions {
    /// The position before the first scalar.
    fn start(&self) -> Pos;
    /// The position after the last scalar.
    fn end(&self) -> Pos;
    /// The text up to `p`.
    fn before(&self, p: Pos) -> &str;
    /// The text from `p` on.
    fn after(&self, p: Pos) -> &str;
    /// The text from `p` up to `q`; `q` before `p` stops the program.
    fn between(&self, p: Pos, q: Pos) -> &str;
}

impl TextPositions for str {
    #[inline]
    fn start(&self) -> Pos {
        Pos(0)
    }

    #[inline]
    fn end(&self) -> Pos {
        Pos(self.len())
    }

    // A cut at a position the compiler did not follow to this text (a
    // cursor's, ADR-text-positions-v3 D6) keeps Rust's check of both ends; one
    // it followed lowers to `proven::text_cut` instead (D8, #2523).
    #[inline]
    fn before(&self, p: Pos) -> &str {
        &self[..p.0]
    }

    #[inline]
    fn after(&self, p: Pos) -> &str {
        &self[p.0..]
    }

    #[inline]
    fn between(&self, p: Pos, q: Pos) -> &str {
        if q.0 < p.0 {
            between_backwards(p.0, q.0)
        }
        &self[p.0..q.0]
    }
}

/// **The first match of `needle` at or after `from`** (ADR-text-positions-v3 D2), a
/// `text::Match` of `text`: its `end` is where a scanner goes on. `from` is a
/// position of `text`; until the compiler tracks that (D5), Rust's cut checks
/// it.
#[inline]
pub fn find<'s, N: crate::search::TextNeedle + ?Sized>(text: &'s str, needle: &N, from: Pos) -> Option<Match<'s>> {
    let at = from.0 + needle.first_in(&text[from.0..])?;
    Some(Match::of(text, at..at + needle.byte_len()))
}

/// **The first match of `needle`** (ADR-text-positions-v3 D2): `find` from the start.
#[inline]
pub fn find_first<'s, N: crate::search::TextNeedle + ?Sized>(text: &'s str, needle: &N) -> Option<Match<'s>> {
    let at = needle.first_in(text)?;
    Some(Match::of(text, at..at + needle.byte_len()))
}

/// **The last match of `needle`** (ADR-text-positions-v3 D2), a `text::Match` of `text`.
#[inline]
pub fn rfind<'s, N: crate::search::TextNeedle + ?Sized>(text: &'s str, needle: &N) -> Option<Match<'s>> {
    let at = needle.last_in(text)?;
    Some(Match::of(text, at..at + needle.byte_len()))
}

/// **`text` cut in two at `at`** (ADR-text-positions-v3 D3): `before(at)` and `after(at)`
/// at once, each a view of `text`.
#[inline]
pub fn split_at(text: &str, at: Pos) -> (&str, &str) {
    text.split_at(at.0)
}

// **A position moves only in a unit it names** (ADR-text-positions-v3 D4): `p.forward(scalars:
// n)` and the rest lower to these, handed the text the compiler found `p`
// belongs to (D5). Each gives `None` past either end, `bytes:` also inside a
// scalar, and a negative count. The cut at `p` keeps Rust's check of the
// boundary, which never fails: a move is accepted only at a position the
// compiler followed to `text` (D5, D9), so the ledger says `panics = false`.

/// `p.forward(scalars: n)`: `n` scalars on.
#[inline]
pub fn forward_scalars(text: &str, p: Pos, n: i64) -> Option<Pos> {
    let n = usize::try_from(n).ok()?;
    let mut at = p.0;
    let mut scalars = text[p.0..].chars();
    for _ in 0..n {
        at += scalars.next()?.len_utf8();
    }
    Some(Pos(at))
}

/// `p.back(scalars: n)`: `n` scalars back.
#[inline]
pub fn back_scalars(text: &str, p: Pos, n: i64) -> Option<Pos> {
    let n = usize::try_from(n).ok()?;
    let head = &text[..p.0];
    let mut at = head.len();
    let mut scalars = head.chars();
    for _ in 0..n {
        at -= scalars.next_back()?.len_utf8();
    }
    Some(Pos(at))
}

/// `p.forward(graphemes: n)`: `n` graphemes on.
#[inline]
pub fn forward_graphemes(text: &str, p: Pos, n: i64) -> Option<Pos> {
    let n = usize::try_from(n).ok()?;
    let rest = &text[p.0..];
    let mut at = p.0;
    let mut graphemes = unicode_segmentation::UnicodeSegmentation::graphemes(rest, true);
    for _ in 0..n {
        at += graphemes.next()?.len();
    }
    Some(Pos(at))
}

/// `p.back(graphemes: n)`: `n` graphemes back.
#[inline]
pub fn back_graphemes(text: &str, p: Pos, n: i64) -> Option<Pos> {
    let n = usize::try_from(n).ok()?;
    let head = &text[..p.0];
    let mut at = head.len();
    let mut graphemes = unicode_segmentation::UnicodeSegmentation::graphemes(head, true);
    for _ in 0..n {
        at -= graphemes.next_back()?.len();
    }
    Some(Pos(at))
}

/// `p.forward(bytes: n)`: `n` bytes on, an addition and a test of one byte.
#[inline]
pub fn forward_bytes(text: &str, p: Pos, n: i64) -> Option<Pos> {
    let at = p.0.checked_add(usize::try_from(n).ok()?)?;
    text.is_char_boundary(at).then_some(Pos(at))
}

/// `p.back(bytes: n)`: `n` bytes back.
#[inline]
pub fn back_bytes(text: &str, p: Pos, n: i64) -> Option<Pos> {
    let at = p.0.checked_sub(usize::try_from(n).ok()?)?;
    (p.0 <= text.len() && text.is_char_boundary(at)).then_some(Pos(at))
}

#[cold]
#[inline(never)]
#[track_caller]
fn between_backwards(start: usize, end: usize) -> ! {
    panic!("`between` was handed an end (byte {end}) before its start (byte {start})")
}

/// **A text and a position in it** (ADR-text-positions-v3 D6): what a scanner that keeps its
/// place holds, since a position is no field. `text::Cursor(t)` stands at
/// `t.start()`.
///
/// Held as the text and what is left of it, not as a number: a scanner asks
/// for the rest at every step, and a rest that is already cut is not checked
/// for a scalar's start again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor<'s> {
    text: &'s str,
    /// The end of `text` from the cursor on.
    rest: &'s str,
}

/// `text::Cursor(t)`: a cursor at the start of `t`.
#[allow(non_snake_case)]
#[inline]
pub fn Cursor(text: &str) -> Cursor<'_> {
    Cursor { text, rest: text }
}

impl<'s> Cursor<'s> {
    /// The position the cursor stands at.
    #[inline]
    pub fn at(&self) -> Pos {
        Pos(self.text.len() - self.rest.len())
    }

    /// Stands at `p`, a position of the same text.
    #[inline]
    pub fn go(&mut self, p: Pos) {
        // Until the compiler tracks which text a position belongs to (D5),
        // a position off this text's boundaries stops the program here.
        match self.text.get(p.0..) {
            Some(rest) => self.rest = rest,
            None => go_off_the_text(p.0, self.text.len()),
        }
    }

    /// The next `bytes` bytes, the cursor moved past them; `None`, the cursor where
    /// it was, where `bytes` is negative, past the end or inside a scalar.
    #[inline]
    pub fn take(&mut self, bytes: i64) -> Option<&'s str> {
        let (piece, rest) = self.rest.split_at_checked(usize::try_from(bytes).ok()?)?;
        self.rest = rest;
        Some(piece)
    }

    /// The text from the cursor to the next `needle`, the cursor moved past
    /// it; `None`, the cursor where it was, where no `needle` follows.
    #[inline]
    pub fn until<N: crate::search::TextNeedle>(&mut self, needle: N) -> Option<&'s str> {
        let found = needle.first_in(self.rest)?;
        let (piece, from_needle) = self.rest.split_at(found);
        self.rest = &from_needle[needle.byte_len()..];
        Some(piece)
    }

    /// The text from the cursor on.
    #[inline]
    pub fn rest(&self) -> &'s str {
        self.rest
    }

    /// The whole text.
    #[inline]
    pub fn text(&self) -> &'s str {
        self.text
    }
}

#[cold]
#[inline(never)]
#[track_caller]
fn go_off_the_text(at: usize, len: usize) -> ! {
    panic!("byte position {at} is no position of the cursor's text, which has {len} bytes")
}
