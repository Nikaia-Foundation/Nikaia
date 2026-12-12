//! What a parse fails with
//! ([ADR-grammar-actions-v1](../../../docs/specification/adr/adr-grammar-actions-v1.md) D4).
//!
//! A `dsl` entry rule's ledger entry used to write `throws = ["?"]` — *something
//! this compiler cannot name* — because a parse fails with a **rendered
//! string** and a string is not a type. It was the last `"?"` in the tree, and
//! seven of the corpus' eight `main`s carried it into their own set.
//!
//! [`ParseError`] is that name. It carries what the backend already produced,
//! so a program that prints the error prints exactly what it printed before;
//! what changes is that the set it travels in has **two named members** instead
//! of one name and one absence, and a program can tell *the file was not there*
//! from *the file was not the shape the grammar says*.

/// A parse that did not accept its input.
///
/// **It carries the message and nothing else**, which is
/// [ADR-grammar-actions-v1](../../../docs/specification/adr/adr-grammar-actions-v1.md) D5 and the smaller of
/// the two answers that were on the table. The backend's own error has an
/// offset, a list of expectations and the rule stack; what it renders out of
/// them is a headline, the line with a caret under it, and what else was
/// possible there — a whole diagnostic, and the thing a program already prints.
/// Fields a program could *read* are a second question, and nobody has asked
/// it: a handler today prints the message or falls back to a default.
///
/// The shape is `Overtaken`'s ([`crate::lock::Overtaken`]): a `std` error type
/// keyed in the ledger with no module in front, because a program never writes
/// a path to it — it arrives in a `catch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    said: String,
}

impl ParseError {
    /// The error the grammar backend rendered, as the type a program names.
    ///
    /// Called by the lowering and by nothing a program writes, which is why it
    /// takes the rendered text rather than the backend's error: the generated
    /// file is where the two meet, and `nikaia-std` does not depend on the
    /// grammar backend's error type for one constructor.
    pub fn of(said: String) -> Self {
        ParseError { said }
    }
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.said)
    }
}

impl std::error::Error for ParseError {}

/// **What a grammar's text copy is entered with**: text, or a mapping
/// ([ADR-016](../../../docs/specification/adr/adr-016.md) D5).
///
/// A mapping is bytes, and a grammar run over it checks the text it reads: its
/// text is asked for once, through the check the mapping keeps (so a program
/// that also called `m.text()` pays for one check, not two), and a byte that is
/// not UTF-8 is a parse error at its position, said as the backend says it
/// where a byte grammar makes text.
pub trait Source {
    /// The text, or the parse error a byte that is not UTF-8 is.
    fn text(&self) -> Result<&str, ParseError>;
}

impl Source for str {
    fn text(&self) -> Result<&str, ParseError> {
        Ok(self)
    }
}

impl Source for String {
    fn text(&self) -> Result<&str, ParseError> {
        Ok(self)
    }
}

/// **The text a program holds** (`block::Text`, the lowering's `String`):
/// a loop over a `Vec[String]` hands each element by reference, and the
/// entry is given `&Text`; it is read as the `str` it derefs to.
impl Source for crate::block::Text {
    fn text(&self) -> Result<&str, ParseError> {
        Ok(self)
    }
}

impl<T: Source + ?Sized> Source for &T {
    fn text(&self) -> Result<&str, ParseError> {
        (**self).text()
    }
}

/// **Bytes entering a grammar marked `@text`** (ADR-grammar-input-v1 D14):
/// checked as UTF-8 once, whole, by the check `String` construction uses, and
/// text from then on; the first byte that is not UTF-8 is the parse error.
impl Source for [u8] {
    fn text(&self) -> Result<&str, ParseError> {
        checked_text::CheckedText::check(self)
            .map(checked_text::CheckedText::into_str)
            .map_err(|at| not_text(self, at))
    }
}

impl Source for crate::bytes::Bytes {
    fn text(&self) -> Result<&str, ParseError> {
        Source::text(&**self)
    }
}

impl Source for crate::fs::Pages {
    fn text(&self) -> Result<&str, ParseError> {
        self.checked().map_err(|at| not_text(self, at))
    }
}

impl Source for crate::fs::Mapped {
    fn text(&self) -> Result<&str, ParseError> {
        Source::text(&**self)
    }
}

/// The backend's own error for a byte that is not UTF-8 at `at`, rendered
/// against the bytes: its line, its column and the byte.
fn not_text(bytes: &[u8], at: usize) -> ParseError {
    use winnow::stream::Stream;
    let mut stream = winnow_grammar::ParseBytes::<()> {
        state: winnow_grammar::ParseContext::<()>::default(),
        input: winnow::stream::LocatingSlice::new(bytes),
    };
    stream.next_slice(at);
    let byte = bytes.get(at).copied().unwrap_or(0);
    let error =
        <winnow_grammar::ParseError as winnow_grammar::Diagnostics>::invalid_utf8(&stream, byte);
    ParseError::of(error.render(bytes))
}

/// **What the whitespace a parser last skipped held** (#557,
/// [ADR-grammar-syntax-v1](../../../docs/specification/adr/adr-grammar-syntax-v1.md) D17): every entry
/// hands it to the parser as its state, and a grammar that writes `same_line`
/// declares it (`state`), records each `WS` run in it and asks it. A grammar
/// that does not write `same_line` declares no state and never touches it.
/// The record is Nikaia, `runtime/line_breaks.nika`.
pub use crate::runtime::LineBreaks;

/// **`G::rule(text)`, lowered**: the entry rule run over the whole of `source`,
/// and its failure rendered against it.
///
/// A function rather than the block the lowering used to write, so that the
/// call is an expression like any other: in a `match` or behind a `catch` the
/// block was a scrutinee with statements in it, which `clippy` refuses
/// (`blocks_in_conditions`). The input is read once and named here, because it
/// is needed twice - to parse, and to say *where* a failure was: an offset
/// becomes a line and a column only against the text.
pub fn parse<'a, S, O>(
    source: &'a S,
    mut rule: impl winnow::Parser<
        winnow_grammar::ParseInput<'a, LineBreaks>,
        O,
        winnow_grammar::ParseError,
    >,
) -> Result<O, ParseError>
where
    S: Source + ?Sized,
{
    let source = source.text()?;
    let mut stream = winnow_grammar::ParseInput::<LineBreaks> {
        state: winnow_grammar::ParseContext::with_state(crate::runtime::line_breaks()),
        input: winnow::stream::LocatingSlice::new(source),
    };
    rule.parse_next(&mut stream)
        .map_err(|error| ParseError::of(error.render(source)))
}

/// [`parse`] interning into the caller's table
/// ([ADR-grammar-input-v1](../../../docs/specification/adr/adr-grammar-input-v1.md) D10, D12):
/// `G::rule(text; words: table)`, so every symbol the parse yields reads its
/// text from `words` after the call.
pub fn parse_in<'a, S, O>(
    source: &'a S,
    words: &winnow_grammar::InternerContext,
    mut rule: impl winnow::Parser<
        winnow_grammar::ParseInput<'a, LineBreaks>,
        O,
        winnow_grammar::ParseError,
    >,
) -> Result<O, ParseError>
where
    S: Source + ?Sized,
{
    let source = source.text()?;
    let mut stream = winnow_grammar::ParseInput::<LineBreaks> {
        state: winnow_grammar::ParseContext::with_state_and_interner(
            crate::runtime::line_breaks(),
            words.clone(),
        ),
        input: winnow::stream::LocatingSlice::new(source),
    };
    rule.parse_next(&mut stream)
        .map_err(|error| ParseError::of(error.render(source)))
}

/// [`parse`] for a `par_fold` rule: `run` is the generated
/// `parse_<rule>_pieces` applied to `source` and to how it is cut.
///
/// **At a `user-pool` above 1 the pieces are claimed while the work runs**
/// ([ADR-372](../../../docs/specification/adr/adr-372.md) D4-D6): cut near
/// `options.piece` bytes, merged in the order `options.order` says, on a pool
/// of `options.limit`. **At `no`** (`parallel` is `false`) it is one parse
/// of the whole, and the options, already checked, do nothing (D7).
pub fn parse_pieces<'a, S, O: Send>(
    source: &'a S,
    options: crate::par::FoldOptions,
    parallel: bool,
    run: impl FnOnce(&'a str, winnow_grammar::rt::Parallelism) -> Result<O, winnow_grammar::ParseError>
    + Send,
) -> Result<O, ParseError>
where
    S: Source + ?Sized,
{
    let source = source.text()?;
    in_pieces(options, parallel, |how| run(source, how))
        .map_err(|error| ParseError::of(error.render(source)))
}

/// `run` with the cut the options and the setting ask for, on the workers
/// they name.
fn in_pieces<O: Send>(
    options: crate::par::FoldOptions,
    parallel: bool,
    run: impl FnOnce(winnow_grammar::rt::Parallelism) -> Result<O, winnow_grammar::ParseError> + Send,
) -> Result<O, winnow_grammar::ParseError> {
    if !parallel {
        return run(winnow_grammar::rt::Parallelism::Off);
    }
    // Pieces are claimed while the work runs (ADR-372 D4); `order:` says how
    // the accumulators are kept and merged (D5).
    let order = match options.order {
        crate::par::Order::Kept => winnow_grammar::rt::Order::Kept,
        crate::par::Order::Any => winnow_grammar::rt::Order::Any,
    };
    let how = winnow_grammar::rt::Parallelism::Claimed {
        piece: options.piece,
        order,
    };
    crate::par::on_workers(options.limit, move || run(how))
}

/// [`parse`] over a `Bytes` (ADR-grammar-input-v1 D1): `rule` is the entry of the grammar's
/// copy that declares `input bytes;`, and a failure is rendered against the
/// bytes.
pub fn parse_bytes<'a, O>(
    source: &'a [u8],
    mut rule: impl winnow::Parser<
        winnow_grammar::ParseBytes<'a, LineBreaks>,
        O,
        winnow_grammar::ParseError,
    >,
) -> Result<O, ParseError> {
    let mut stream = winnow_grammar::ParseBytes::<LineBreaks> {
        state: winnow_grammar::ParseContext::with_state(crate::runtime::line_breaks()),
        input: winnow::stream::LocatingSlice::new(source),
    };
    rule.parse_next(&mut stream)
        .map_err(|error| ParseError::of(error.render(source)))
}

/// [`parse_bytes`] interning into the caller's table, as [`parse_in`] does.
pub fn parse_bytes_in<'a, O>(
    source: &'a [u8],
    words: &winnow_grammar::InternerContext,
    mut rule: impl winnow::Parser<
        winnow_grammar::ParseBytes<'a, LineBreaks>,
        O,
        winnow_grammar::ParseError,
    >,
) -> Result<O, ParseError> {
    let mut stream = winnow_grammar::ParseBytes::<LineBreaks> {
        state: winnow_grammar::ParseContext::with_state_and_interner(
            crate::runtime::line_breaks(),
            words.clone(),
        ),
        input: winnow::stream::LocatingSlice::new(source),
    };
    rule.parse_next(&mut stream)
        .map_err(|error| ParseError::of(error.render(source)))
}

/// [`parse_pieces`] over a `Bytes`.
pub fn parse_bytes_pieces<'a, O: Send>(
    source: &'a [u8],
    options: crate::par::FoldOptions,
    parallel: bool,
    run: impl FnOnce(&'a [u8], winnow_grammar::rt::Parallelism) -> Result<O, winnow_grammar::ParseError>
    + Send,
) -> Result<O, ParseError> {
    in_pieces(options, parallel, |how| run(source, how))
        .map_err(|error| ParseError::of(error.render(source)))
}

/// **The bytes a grammar's `span(p)` covered** (Part II 10.8,
/// [ADR-grammar-syntax-v1](../../../docs/specification/adr/adr-grammar-syntax-v1.md) D16): two byte
/// offsets into the input, as `std::text` offers it. `here` is its `start`
/// where nothing was covered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    /// The first byte `p` covered.
    pub start: u32,
    /// The byte after the last one `p` covered.
    pub end: u32,
}

impl Span {
    /// The range the backend hands back (`p @ at`), as offsets of a `u32`: an
    /// input past 4 GiB has a position no `u32` holds, and stops the program
    /// as an overflow does.
    #[doc(hidden)]
    pub fn of(range: std::ops::Range<usize>) -> Span {
        let offset = |at: usize| {
            u32::try_from(at)
                .expect("a grammar's position fits a `u32` (ADR-grammar-syntax-v1 D16)")
        };
        Span {
            start: offset(range.start),
            end: offset(range.end),
        }
    }
}

/// **The text a bound `text(p)` covered, where `p` binds names** (Part II 10,
/// #1013): the backend's `(p) @ at` keeps what `p` binds, and the action reads
/// the covered range from the input here - a view of it, one pass, no second
/// parse. A span bound with `@` counts from the stream's start, the input of
/// a `@stream` step from its window's (#1443): the window's `origin` is taken
/// off first (0 outside a stream).
#[doc(hidden)]
pub fn covered<'a, C: winnow_grammar::Ctx>(
    input: &winnow_grammar::ParseInputOf<'a, C>,
    at: std::ops::Range<usize>,
) -> &'a str {
    let mut whole = input.input;
    whole.reset_to_start();
    let all: &'a str = *whole;
    let origin = winnow_grammar::Ctx::cx(&input.state).origin;
    &all[at.start - origin..at.end - origin]
}

/// **`here` over text, a `text::Pos` of the input** (ADR-text-positions-v3 D7): the
/// backend's position, which stands between two tokens and so on a scalar's
/// start, less the window's `origin`, as in [`covered`].
#[doc(hidden)]
#[inline]
pub fn position<C: winnow_grammar::Ctx>(
    input: &winnow_grammar::ParseInputOf<'_, C>,
    at: usize,
) -> crate::text::Pos {
    crate::text::Pos::at(at - winnow_grammar::Ctx::cx(&input.state).origin)
}

/// **`p.bytes()` in an action, of a position of the input**
/// (ADR-text-positions-v3 D7, D11): the bytes of the input before `p`, from
/// the input's start, so the window's `origin` [`position`] took off is put
/// back (0 outside a stream). The origin is the action's `_state.origin`,
/// read through the context the backend lends every action, since an
/// emitting action holds `input.state` for its `emit`s.
#[doc(hidden)]
#[inline]
pub fn position_bytes(origin: usize, p: crate::text::Pos) -> i64 {
    (p.byte() + origin) as i64
}

/// **`p.scalars()` in an action, of a position of the input**
/// (ADR-text-positions-v3 D7, D11): the scalars of the input before `p`, one
/// pass over them; the input is the text [`position`] counts from.
#[doc(hidden)]
#[inline]
pub fn position_scalars<C: winnow_grammar::Ctx>(
    input: &winnow_grammar::ParseInputOf<'_, C>,
    p: crate::text::Pos,
) -> i64 {
    let mut whole = input.input;
    whole.reset_to_start();
    crate::text::scalars_before(*whole, p)
}

/// **`span(p)` over text, a `text::Match` of the input** (ADR-text-positions-v3 D7): the
/// range `p` covered, its ends positions of the input, its `text()` the
/// covered text.
#[doc(hidden)]
#[inline]
pub fn matched<'a, C: winnow_grammar::Ctx>(
    input: &winnow_grammar::ParseInputOf<'a, C>,
    at: std::ops::Range<usize>,
) -> crate::text::Match<'a> {
    let mut whole = input.input;
    whole.reset_to_start();
    let all: &'a str = *whole;
    let origin = winnow_grammar::Ctx::cx(&input.state).origin;
    crate::text::Match::of(all, at.start - origin..at.end - origin)
}

/// [`covered`] over a `Bytes`: the covered bytes checked as UTF-8 where they
/// become text, failing as the backend's `text(p)` does (ADR-grammar-input-v1 D2).
#[doc(hidden)]
pub fn covered_bytes<'a, C, E>(
    input: &mut winnow_grammar::ParseBytesOf<'a, C>,
    at: std::ops::Range<usize>,
) -> Result<&'a str, winnow_grammar::winnow::error::ErrMode<E>>
where
    C: winnow_grammar::Ctx,
    E: winnow_grammar::error::Diagnostics,
{
    use winnow_grammar::winnow::stream::Stream;
    let mut whole = input.input;
    whole.reset_to_start();
    let all: &'a [u8] = *whole;
    let origin = winnow_grammar::Ctx::cx(&input.state).origin;
    let at = at.start - origin..at.end - origin;
    match std::str::from_utf8(&all[at.clone()]) {
        Ok(text) => Ok(text),
        Err(bad) => {
            input.input = whole;
            let _ = input.next_slice(at.start);
            let start = input.checkpoint();
            Err(winnow_grammar::rt::bytes::invalid_utf8(
                input,
                &start,
                bad.valid_up_to(),
            ))
        }
    }
}

/// [`covered`] of a bound `bytes(p)` over a `Bytes`, where `p` binds names
/// (#2409): the covered bytes as they are, unchecked (ADR-grammar-input-v1 D4).
#[doc(hidden)]
pub fn covered_raw<'a, C: winnow_grammar::Ctx>(
    input: &winnow_grammar::ParseBytesOf<'a, C>,
    at: std::ops::Range<usize>,
) -> &'a [u8] {
    let mut whole = input.input;
    whole.reset_to_start();
    let all: &'a [u8] = *whole;
    let origin = winnow_grammar::Ctx::cx(&input.state).origin;
    &all[at.start - origin..at.end - origin]
}

/// **Where a member's key stands among the fields `members[S]` builds**
/// (ADR-grammar-typed-read-v2 D3): its index, or the number of fields for a key that
/// names none. The value rule is chosen by it.
pub fn member_index<K: AsRef<[u8]> + ?Sized>(key: &K, names: &[&str]) -> usize {
    let key = key.as_ref();
    names
        .iter()
        .position(|name| name.as_bytes() == key)
        .unwrap_or(names.len())
}

/// The failure of a `members[S]` that names the field: given twice,
/// missing, or `null` into a field that takes none (ADR-grammar-typed-read-v2 D5).
pub fn member_error(field: &str, what: &str) -> Box<dyn std::error::Error> {
    format!("the field `{field}` {what}").into()
}

/// The failure of a `members[S]` at a key that names no field and that no
/// `unknown:` rule skips (ADR-grammar-typed-read-v2 D5).
pub fn member_unknown<K: AsRef<[u8]> + ?Sized>(key: &K) -> Box<dyn std::error::Error> {
    format!(
        "the member `{}` names no field",
        String::from_utf8_lossy(key.as_ref())
    )
    .into()
}

/// **A value a member's rule read, as its field holds it**: the same type,
/// or text the input lends as the `String` the field owns.
pub trait IntoMember<T> {
    fn into_member(self) -> T;
}

impl<T> IntoMember<T> for T {
    fn into_member(self) -> T {
        self
    }
}

impl IntoMember<String> for &str {
    fn into_member(self) -> String {
        self.to_owned()
    }
}

impl IntoMember<Option<String>> for Option<&str> {
    fn into_member(self) -> Option<String> {
        self.map(str::to_owned)
    }
}

/// The same into a block's text, which a grammar's `String` field is on the
/// block types (#490).
impl IntoMember<crate::block::Text> for &str {
    fn into_member(self) -> crate::block::Text {
        crate::block::Text::from(self)
    }
}

impl IntoMember<Option<crate::block::Text>> for Option<&str> {
    fn into_member(self) -> Option<crate::block::Text> {
        self.map(crate::block::Text::from)
    }
}
