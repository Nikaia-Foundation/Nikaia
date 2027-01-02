//! The few names of `winnow` the transplanted tests write, over the runtime in
//! Nikaia: a parser is a function of the input, and the input is the
//! runtime's.
use nikaia_std::parser_runtime::{Ctx, ParseBytesOf, ParseInputOf, ParserInput};

pub trait Parser<I, O, E> {
    fn parse_next(&mut self, input: &mut I) -> Result<O, E>;
}

impl<I, O, E, F: FnMut(&mut I) -> Result<O, E>> Parser<I, O, E> for F {
    fn parse_next(&mut self, input: &mut I) -> Result<O, E> {
        self(input)
    }
}

pub mod prelude {
    pub use crate::Parser;
}

pub mod error {
    use nikaia_std::error::Thrown;
    pub use nikaia_std::parser_runtime::{EmptyError, ErrMode};

    /// What an action hands to `Err`, which `before.sed` writes.
    pub fn backtrack<E>(error: E) -> Thrown<ErrMode<E>> {
        ErrMode::Backtrack(error).into()
    }

    pub fn cut<E>(error: E) -> Thrown<ErrMode<E>> {
        ErrMode::Cut(error).into()
    }
}

pub mod combinator {
    use nikaia_std::parser_runtime::ParseError;

    /// Nothing, everywhere.
    pub fn empty<I>(_: &mut I) -> Result<(), ParseError> {
        Ok(())
    }
}

pub mod token {
    use nikaia_std::parser_runtime::{Ctx, ParseError, ParseInputOf, ParserInput};
    use std::ops::RangeFrom;

    /// One byte, whatever it is.
    pub fn any<I: ParserInput + Ctx, E>(input: &mut I) -> Result<u8, ParseError> {
        let Some(byte) = input.rest_bytes().first().copied() else {
            return Err(ParseError::from_input(input));
        };
        input.advance(1);
        Ok(byte)
    }

    /// The characters `wanted` takes, at least as many as `least` says.
    pub fn take_while<'a, C: Ctx>(
        least: RangeFrom<usize>,
        wanted: impl Fn(char) -> bool,
    ) -> impl FnMut(&mut ParseInputOf<'a, C>) -> Result<&'a str, ParseError> {
        move |input| {
            let rest = input.rest();
            let taken = &rest[..rest.find(|c| !wanted(c)).unwrap_or(rest.len())];
            if taken.chars().count() < least.start {
                return Err(ParseError::from_input(input));
            }
            Ok(input.take(taken.len() as i64))
        }
    }

    /// The characters up to `stop`, at least as many as `least` says.
    pub fn take_till<'a, C: Ctx>(
        least: RangeFrom<usize>,
        stop: char,
    ) -> impl FnMut(&mut ParseInputOf<'a, C>) -> Result<&'a str, ParseError> {
        move |input| {
            let rest = input.rest();
            let taken = &rest[..rest.find(stop).unwrap_or(rest.len())];
            if taken.chars().count() < least.start {
                return Err(ParseError::from_input(input));
            }
            Ok(input.take(taken.len() as i64))
        }
    }
}

pub mod stream {
    use super::*;

    /// What a test wraps its text or its bytes in.
    pub struct LocatingSlice<S>(pub S);

    impl<S> LocatingSlice<S> {
        pub fn new(source: S) -> Self {
            LocatingSlice(source)
        }
    }

    /// A text or bytes, with the runtime's input over each.
    pub trait Source {
        type Input<C>;
        fn with<C>(self, state: C) -> Self::Input<C>;
    }

    impl<'a> Source for &'a str {
        type Input<C> = ParseInputOf<'a, C>;
        fn with<C>(self, state: C) -> ParseInputOf<'a, C> {
            ParseInputOf::new(self, state)
        }
    }

    impl<'a> Source for &'a String {
        type Input<C> = ParseInputOf<'a, C>;
        fn with<C>(self, state: C) -> ParseInputOf<'a, C> {
            ParseInputOf::new(self, state)
        }
    }

    impl<'a> Source for &'a [u8] {
        type Input<C> = ParseBytesOf<'a, C>;
        fn with<C>(self, state: C) -> ParseBytesOf<'a, C> {
            ParseBytesOf::new(self, state)
        }
    }

    impl<'a, const N: usize> Source for &'a [u8; N] {
        type Input<C> = ParseBytesOf<'a, C>;
        fn with<C>(self, state: C) -> ParseBytesOf<'a, C> {
            ParseBytesOf::new(self, state)
        }
    }

    impl<'a> Source for &'a Vec<u8> {
        type Input<C> = ParseBytesOf<'a, C>;
        fn with<C>(self, state: C) -> ParseBytesOf<'a, C> {
            ParseBytesOf::new(self, state)
        }
    }

    /// `Stateful { input: X, state: Y }`, which `transplant.sh` rewrites to
    /// this call.
    pub fn input<S: Source, C>(source: LocatingSlice<S>, state: C) -> S::Input<C> {
        source.0.with(state)
    }

    /// Imported beside `input`, which stands for it.
    pub struct Stateful;

    /// A character as it is.
    pub trait AsChar {
        fn as_char(self) -> char;
    }

    impl AsChar for char {
        fn as_char(self) -> char {
            self
        }
    }

    pub trait Stream {
        type Slice;
        fn eof_offset(&self) -> usize;
        fn next_slice(&mut self, count: usize) -> Self::Slice;
    }

    impl<'a, C: Ctx> Stream for ParseInputOf<'a, C> {
        type Slice = &'a str;
        fn next_slice(&mut self, count: usize) -> &'a str {
            self.take(count as i64)
        }
        fn eof_offset(&self) -> usize {
            self.rest_bytes().len()
        }
    }

    impl<'a, C: Ctx> Stream for ParseBytesOf<'a, C> {
        type Slice = &'a [u8];
        fn next_slice(&mut self, count: usize) -> &'a [u8] {
            self.take(count as i64)
        }
        fn eof_offset(&self) -> usize {
            self.rest_bytes().len()
        }
    }

    pub trait Location {
        fn current_token_start(&self) -> usize;
    }

    impl<I: ParserInput> Location for I {
        fn current_token_start(&self) -> usize {
            self.offset() as usize
        }
    }
}
