//! **Text that is a view or text of its own, per value**
//! ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D14).
//!
//! What a `String` field or result is below when both kinds of text flow into
//! it: a view is borrowed where it is put in, and text of its own is owned
//! where it is put in, so neither line pays for the other's kind. Read, it is
//! text either way - it derefs to `str`, prints, compares and hashes as its
//! text - and `to_owned` hands back a `String`, which is what a program's
//! `.clone()` of text asks for.

use std::borrow::Cow;

/// A view of text, or text of its own.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EitherText<'a>(Cow<'a, str>);

impl<'a> EitherText<'a> {
    /// The text, as a view of it.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// A copy: text of its own, whichever this is.
    #[allow(
        clippy::inherent_to_string_shadow_display,
        clippy::wrong_self_convention
    )]
    pub fn to_owned(&self) -> String {
        String::from(&*self.0)
    }

    /// The same, under the name a reader from another language types.
    #[allow(clippy::inherent_to_string_shadow_display)]
    pub fn to_string(&self) -> String {
        self.to_owned()
    }

    /// Whether this is a view - for `--tethers` and for tests.
    pub fn is_view(&self) -> bool {
        matches!(self.0, Cow::Borrowed(_))
    }
}

impl std::ops::Deref for EitherText<'_> {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

/// A key looked up as the `str` it holds (#3773), without `Cow`'s `deref`
/// call at opt-level 0.
impl crate::index::AsText for EitherText<'_> {
    #[inline(always)]
    fn as_text(&self) -> &str {
        match &self.0 {
            Cow::Borrowed(text) => text,
            Cow::Owned(text) => text.as_str(),
        }
    }
}

impl AsRef<str> for EitherText<'_> {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// **Wherever a `String` goes, this goes** (#1286): a sink that takes the
/// bytes (`fs::write`, `net::Connection::write`) or a path (`fs::exists`,
/// through `Path::new`) takes it as it takes a `String`, so a declared
/// `String` both kinds of text flow into is accepted by every call that
/// accepts the other two tiers.
impl AsRef<[u8]> for EitherText<'_> {
    fn as_ref(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl AsRef<std::ffi::OsStr> for EitherText<'_> {
    fn as_ref(&self) -> &std::ffi::OsStr {
        std::ffi::OsStr::new(&*self.0)
    }
}

impl AsRef<std::path::Path> for EitherText<'_> {
    fn as_ref(&self) -> &std::path::Path {
        std::path::Path::new(&*self.0)
    }
}

impl std::borrow::Borrow<str> for EitherText<'_> {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl<'a> From<&'a str> for EitherText<'a> {
    fn from(view: &'a str) -> Self {
        EitherText(Cow::Borrowed(view))
    }
}

impl<'a> From<&'a String> for EitherText<'a> {
    fn from(view: &'a String) -> Self {
        EitherText(Cow::Borrowed(view))
    }
}

impl From<String> for EitherText<'_> {
    fn from(own: String) -> Self {
        EitherText(Cow::Owned(own))
    }
}

impl<'a> From<&'a EitherText<'_>> for EitherText<'a> {
    fn from(other: &'a EitherText<'_>) -> Self {
        EitherText(Cow::Borrowed(other))
    }
}

/// **What goes into a position both kinds of text flow into**
/// ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D5): a view is
/// borrowed and text of its own moved in, and a value that may be absent stays
/// one - `Option<&str>` becomes `Option<EitherText>` - so one call is right for
/// a `String` position and for a `String?` one alike. The nullable wrap the
/// emitter writes around a value (`Some(…)`, `.into()`) goes around this.
pub trait IntoEither {
    /// `EitherText`, or `Option` of it.
    type Either;
    /// The value as it goes in: borrowed, moved, or absent.
    fn into_either(self) -> Self::Either;
}

impl<'a> IntoEither for &'a str {
    type Either = EitherText<'a>;
    fn into_either(self) -> EitherText<'a> {
        EitherText::from(self)
    }
}

impl<'b> IntoEither for &&'b str {
    type Either = EitherText<'b>;
    fn into_either(self) -> EitherText<'b> {
        EitherText::from(*self)
    }
}

impl<'a> IntoEither for &'a String {
    type Either = EitherText<'a>;
    fn into_either(self) -> EitherText<'a> {
        EitherText::from(self)
    }
}

impl IntoEither for String {
    type Either = EitherText<'static>;
    fn into_either(self) -> EitherText<'static> {
        EitherText::from(self)
    }
}

/// **A block's text goes in as `String`'s does** (ADR-327 D4, #490): lent,
/// or moved in as a `String` (the same memory where it is outside, D8).
impl<'a> IntoEither for &'a crate::block::Text {
    type Either = EitherText<'a>;
    fn into_either(self) -> EitherText<'a> {
        EitherText::from(self.as_str())
    }
}

impl IntoEither for crate::block::Text {
    type Either = EitherText<'static>;
    fn into_either(self) -> EitherText<'static> {
        EitherText::from(String::from(self))
    }
}

impl<'a> IntoEither for EitherText<'a> {
    type Either = EitherText<'a>;
    fn into_either(self) -> EitherText<'a> {
        self
    }
}

impl<'a> IntoEither for &'a EitherText<'_> {
    type Either = EitherText<'a>;
    fn into_either(self) -> EitherText<'a> {
        EitherText::from(self)
    }
}

impl<T: IntoEither> IntoEither for Option<T> {
    type Either = Option<T::Either>;
    fn into_either(self) -> Option<T::Either> {
        self.map(IntoEither::into_either)
    }
}

/// **The same into a `String?`**: present or absent whichever the value was,
/// so `"x"` goes in as `Some` and `lines().next()` as it is.
pub trait IntoEitherMaybe {
    /// `EitherText`.
    type Either;
    /// The value as it goes in, and whether it is there.
    fn into_either_maybe(self) -> Option<Self::Either>;
}

macro_rules! present {
    ($($t:ty),*) => {$(
        impl<'a> IntoEitherMaybe for $t {
            type Either = <$t as IntoEither>::Either;
            fn into_either_maybe(self) -> Option<Self::Either> {
                Some(self.into_either())
            }
        }
    )*};
}

present!(
    &'a str,
    &'a String,
    String,
    EitherText<'a>,
    &'a crate::block::Text,
    crate::block::Text
);

impl<'a, 'b> IntoEitherMaybe for &'a EitherText<'b> {
    type Either = EitherText<'a>;
    fn into_either_maybe(self) -> Option<EitherText<'a>> {
        Some(self.into_either())
    }
}

impl<'b> IntoEitherMaybe for &&'b str {
    type Either = EitherText<'b>;
    fn into_either_maybe(self) -> Option<EitherText<'b>> {
        Some(self.into_either())
    }
}

impl<T: IntoEither> IntoEitherMaybe for Option<T> {
    type Either = T::Either;
    fn into_either_maybe(self) -> Option<T::Either> {
        self.map(IntoEither::into_either)
    }
}

/// **Each item of an iterator handed over as it is**, for a `collect` into a
/// list whose element is text of both kinds
/// ([ADR-text-representation-v2](../../../docs/specification/adr/adr-text-representation-v2.md) D16): the list is
/// built once, with each item borrowed or moved in where it is.
pub trait EitherItems: Iterator + Sized
where
    Self::Item: IntoEither,
{
    /// The same iterator, each item as it goes in.
    fn either_items(self) -> std::iter::Map<Self, HandOver<Self::Item>> {
        self.map(IntoEither::into_either)
    }
}

/// **The same for pairs going into a map** ([ADR-collections-v4](../../../docs/specification/adr/adr-collections-v4.md)
/// D13): the key, the value or both handed over as either kind, whichever of the
/// map's two is text both kinds flow into.
#[allow(clippy::type_complexity)]
pub trait EitherPairs<K, V>: Iterator<Item = (K, V)> + Sized {
    /// Each key as it goes in.
    fn either_keys(self) -> std::iter::Map<Self, fn((K, V)) -> (K::Either, V)>
    where
        K: IntoEither,
    {
        self.map(|(k, v)| (k.into_either(), v))
    }

    /// Each value as it goes in.
    fn either_values(self) -> std::iter::Map<Self, fn((K, V)) -> (K, V::Either)>
    where
        V: IntoEither,
    {
        self.map(|(k, v)| (k, v.into_either()))
    }

    /// Both, as they go in.
    fn either_pairs(self) -> std::iter::Map<Self, fn((K, V)) -> (K::Either, V::Either)>
    where
        K: IntoEither,
        V: IntoEither,
    {
        self.map(|(k, v)| (k.into_either(), v.into_either()))
    }
}

impl<K, V, I: Iterator<Item = (K, V)>> EitherPairs<K, V> for I {}

/// What [`EitherItems`] does to each item.
pub type HandOver<T> = fn(T) -> <T as IntoEither>::Either;

impl<I: Iterator> EitherItems for I where I::Item: IntoEither {}

/// [`IntoEither`] as a function, for the emitter to write around a value.
pub fn either<T: IntoEither>(value: T) -> T::Either {
    value.into_either()
}

/// **Either kind of text, put into a keep** (ADR-tether-v1 D14, #3633): text
/// of its own moves into the keep and is viewed there, a view stays the view
/// it is, so `let t = if c { f"…" } else { s }` whose view leaves copies
/// neither arm (ADR-text-representation-v2 D7). The emitter writes it where a
/// buffer the keep takes is a choice of both kinds.
pub fn put_either<'k>(keep: &'k crate::tether::Keep, text: EitherText<'k>) -> &'k str {
    match text.0 {
        Cow::Borrowed(view) => view,
        Cow::Owned(own) => keep.put_viewed(own).as_str(),
    }
}

/// [`IntoEitherMaybe`] as a function: the arm of a choice that goes into a
/// `String?` on its own, `Some` for text and as it is for an option.
pub fn either_maybe<T: IntoEitherMaybe>(value: T) -> Option<T::Either> {
    value.into_either_maybe()
}

/// **Held as its kind says** (ADR-tether-v1): a view is found again in the
/// keep that holds its buffer, as a `&str` is, and text of its own is carried
/// in as it is. A struct with such a field, read in a loop and used after it,
/// is held through this.
impl<'a> crate::tether::Rebase<'a> for EitherText<'_> {
    type At = EitherText<'a>;
    fn rebase<const N: usize>(self, keeps: &crate::tether::Keeps<'a, N>) -> EitherText<'a> {
        match self.0 {
            Cow::Borrowed(view) => EitherText(Cow::Borrowed(view.rebase(keeps))),
            Cow::Owned(own) => EitherText(Cow::Owned(own)),
        }
    }
    fn rebase_near<const N: usize>(
        self,
        keeps: &crate::tether::Keeps<'a, N>,
        at: crate::tether::Place,
    ) -> EitherText<'a> {
        match self.0 {
            Cow::Borrowed(view) => EitherText(Cow::Borrowed(view.rebase_near(keeps, at))),
            Cow::Owned(own) => EitherText(Cow::Owned(own)),
        }
    }
    #[track_caller]
    fn rebase_at<const N: usize>(
        self,
        keeps: &crate::tether::Keeps<'a, N>,
        at: crate::tether::At,
    ) -> EitherText<'a> {
        match self.0 {
            Cow::Borrowed(view) => EitherText(Cow::Borrowed(view.rebase_at(keeps, at))),
            Cow::Owned(own) => EitherText(Cow::Owned(own)),
        }
    }
}

impl PartialEq<str> for EitherText<'_> {
    fn eq(&self, other: &str) -> bool {
        *self.0 == *other
    }
}

impl PartialEq<&str> for EitherText<'_> {
    fn eq(&self, other: &&str) -> bool {
        *self.0 == **other
    }
}

impl PartialEq<String> for EitherText<'_> {
    fn eq(&self, other: &String) -> bool {
        *self.0 == **other
    }
}

impl PartialEq<EitherText<'_>> for &str {
    fn eq(&self, other: &EitherText<'_>) -> bool {
        **self == *other.0
    }
}

/// An item of a list of both kinds compared with a view, each behind the
/// reference a walk lends (`&str == &EitherText`).
impl PartialEq<EitherText<'_>> for str {
    fn eq(&self, other: &EitherText<'_>) -> bool {
        *self == *other.0
    }
}

impl PartialEq<EitherText<'_>> for crate::block::Text {
    fn eq(&self, other: &EitherText<'_>) -> bool {
        **self == *other.0
    }
}

impl PartialEq<crate::block::Text> for EitherText<'_> {
    fn eq(&self, other: &crate::block::Text) -> bool {
        *self.0 == **other
    }
}

impl PartialEq<EitherText<'_>> for String {
    fn eq(&self, other: &EitherText<'_>) -> bool {
        **self == *other.0
    }
}

/// Text of both kinds made a block's text (#490, #3163), directly per kind:
/// owned text hands its memory over (`Text::from(String)`, D8), a view is
/// copied once (`Text::from(&str)`), with no `String` between
/// (ADR-text-representation-v2 D14: nothing is copied the program did not ask
/// for).
impl From<EitherText<'_>> for crate::block::Text {
    fn from(text: EitherText<'_>) -> crate::block::Text {
        match text.0 {
            Cow::Borrowed(view) => crate::block::Text::from(view),
            Cow::Owned(own) => crate::block::Text::from(own),
        }
    }
}

/// Text of its own from either: an owned answer moves, a view is copied
/// (`text = either_fn()` into a `String` variable, #911).
impl From<EitherText<'_>> for String {
    fn from(text: EitherText<'_>) -> String {
        text.0.into_owned()
    }
}

/// A path of its own from either: an owned answer moves in, a view is copied
/// (`let p: fs::Path = x` where `x` holds both kinds, #1106).
impl From<EitherText<'_>> for std::path::PathBuf {
    fn from(text: EitherText<'_>) -> std::path::PathBuf {
        std::path::PathBuf::from(text.0.into_owned())
    }
}

impl std::fmt::Display for EitherText<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl std::fmt::Debug for EitherText<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&*self.0, f)
    }
}
