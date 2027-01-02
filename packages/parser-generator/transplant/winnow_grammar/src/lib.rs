//! The names of `winnow-grammar` the transplanted tests write, over the
//! runtime in Nikaia. Nothing here decides how a parser runs.
pub use nikaia_std::parser_runtime::*;
pub use paste;
pub use winnow;

pub type ParseInput<'a, S = ()> = ParseInputOf<'a, ParseContext<S>>;
pub type ParseBytes<'a, S = ()> = ParseBytesOf<'a, ParseContext<S>>;

/// `ParseContext::<S>::default()`, which `transplant.sh` rewrites to this call.
pub fn context<S: Default + Clone + std::fmt::Debug>() -> ParseContext<S> {
    ParseContext::new(S::default())
}

/// `Reading::new`, which a Nikaia function cannot be in a constant.
pub const fn reading(block: i64, max_frame: i64) -> Reading {
    Reading { block, max_frame, buffers: 4, read_on: true }
}

/// A Rust reader where the runtime reads from its own `Source`.
///
/// An interrupted read is asked again here: in Nikaia the platform call does
/// that (`io::Stream`), so the runtime never hears of one.
pub struct ByRead<R>(pub R);

impl<R: std::io::Read> Source for ByRead<R> {
    fn read(&mut self, into: &mut [u8]) -> Result<i64, Box<dyn std::error::Error>> {
        loop {
            match std::io::Read::read(&mut self.0, into) {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                read => return Ok(read? as i64),
            }
        }
    }

    fn waits() -> bool {
        false
    }
}

/// An awaited Rust reader where the runtime reads from its own `AsyncSource`.
pub struct ByRefill<A>(pub A);

impl<A: rt::AsyncRefill> AsyncSource for ByRefill<A> {
    async fn read(&mut self, into: &mut nikaia_std::block::List<u8>) -> Result<i64, Box<dyn std::error::Error>> {
        loop {
            match self.0.read(into).await {
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                read => return Ok(read? as i64),
            }
        }
    }
}

pub mod error {
    pub use nikaia_std::parser_runtime::*;

    pub fn external<E: Diagnostics, I: ParserInput>(input: &I, message: &str) -> E {
        E::external(input.offset(), input.rest_bytes(), message)
    }

    pub fn refusal<E: Diagnostics, I: ParserInput>(input: &I, message: &str) -> E {
        E::refusal(input.offset(), input.rest_bytes(), message)
    }
}

pub mod ascii {
    pub use nikaia_std::parser_runtime::*;
}

pub mod rt {
    pub use nikaia_std::parser_runtime::*;
    pub type InputOf<'a, C> = ParseInputOf<'a, C>;

    /// The backend's awaited reader, as the tests implement it.
    pub trait AsyncRefill {
        fn read(&mut self, buf: &mut [u8]) -> impl Future<Output = std::io::Result<usize>>;
    }

    impl<A: AsyncRefill + ?Sized> AsyncRefill for &mut A {
        fn read(&mut self, buf: &mut [u8]) -> impl Future<Output = std::io::Result<usize>> {
            (**self).read(buf)
        }
    }

    use nikaia_std::error::Thrown;

    fn narrowed<I, W, T, E>(
        input: &mut I,
        read: impl FnOnce(&mut I) -> Result<W, Thrown<ErrMode<E>>>,
    ) -> Result<T, Thrown<ErrMode<E>>>
    where
        I: ParserInput + Ctx,
        W: TryInto<T> + PartialOrd + Default,
        E: RtError,
    {
        let start = input.kept();
        let value = read(input)?;
        let reason = if value < W::default() { "small" } else { "large" };
        value.try_into().or_else(|_| {
            input.reset(&start);
            let message = format!("number too {reason} to fit in target type");
            Err(ErrMode::Backtrack(E::external(input.offset(), input.rest_bytes(), &message)).into())
        })
    }

    pub fn narrow_dec_uint<I, T, E>(input: &mut I) -> Result<T, Thrown<ErrMode<E>>>
    where
        I: ParserInput + Ctx,
        u64: TryInto<T>,
        E: RtError,
    {
        narrowed(input, |input| dec_uint::<_, u64, E>(input))
    }

    pub fn narrow_dec_int<I, T, E>(input: &mut I) -> Result<T, Thrown<ErrMode<E>>>
    where
        I: ParserInput + Ctx,
        i64: TryInto<T>,
        E: RtError,
    {
        narrowed(input, |input| dec_int::<_, i64, E>(input))
    }
}

pub mod span {
    use nikaia_std::parser_runtime as rt;
    use std::ops::Range;

    fn both(at: (i64, i64)) -> (usize, usize) {
        (at.0 as usize, at.1 as usize)
    }

    pub fn line_column(source: &str, offset: usize) -> (usize, usize) {
        both(rt::line_column(source, offset as i64))
    }

    pub fn caret(source: &str, offset: usize, width: usize) -> String {
        format!("{}", rt::caret(source, offset as i64, width as i64))
    }

    pub trait SpanExt {
        fn text<'a>(&self, source: &'a str) -> &'a str;
        fn line_columns(&self, source: &str) -> ((usize, usize), (usize, usize));
        fn caret(&self, source: &str) -> String;
    }

    impl SpanExt for Range<usize> {
        fn text<'a>(&self, source: &'a str) -> &'a str {
            rt::span_text(source, self.start as i64, self.end as i64)
        }
        fn line_columns(&self, source: &str) -> ((usize, usize), (usize, usize)) {
            let (start, end) =
                rt::span_line_columns(source, self.start as i64, self.end as i64);
            (both(start), both(end))
        }
        fn caret(&self, source: &str) -> String {
            format!("{}", rt::span_caret(source, self.start as i64, self.end as i64))
        }
    }
}

mod test_result;

pub mod testing {
    pub use crate::test_result::*;
    use crate::{ParseContext, ParseError, ParseInput};
    use std::fmt::Debug;
    use winnow::Parser;

    fn tested<'a, P, O, S>(
        parser: &mut P,
        state: ParseContext<S>,
        input: &'a str,
    ) -> TestResult<O, String, ParseContext<S>>
    where
        P: Parser<ParseInput<'a, S>, O, ParseError>,
        S: Clone + Debug,
        O: Debug,
    {
        let mut stream = ParseInput::new(input, state);
        let result = parser
            .parse_next(&mut stream)
            .map_err(|e| format!("{}", e.render(input.as_ref())));
        TestResult::new(result).with_source(input).with_state(stream.state)
    }

    pub trait WinnowTestExt<'a, O> {
        fn parse_test(&mut self, input: &'a str) -> TestResult<O, String, ParseContext<()>>;
    }

    impl<'a, P: Parser<ParseInput<'a, ()>, O, ParseError>, O: Debug> WinnowTestExt<'a, O> for P {
        fn parse_test(&mut self, input: &'a str) -> TestResult<O, String, ParseContext<()>> {
            tested(self, crate::context(), input)
        }
    }

    pub trait WinnowTestExtWith<'a, O, S> {
        fn parse_test_in(
            &mut self,
            state: S,
            input: &'a str,
        ) -> TestResult<O, String, ParseContext<S>>;
    }

    impl<'a, P, O: Debug, S: Clone + Debug> WinnowTestExtWith<'a, O, S> for P
    where
        P: Parser<ParseInput<'a, S>, O, ParseError>,
    {
        fn parse_test_in(
            &mut self,
            state: S,
            input: &'a str,
        ) -> TestResult<O, String, ParseContext<S>> {
            tested(self, ParseContext::new(state), input)
        }
    }
}

/// The name a transplanted file imports; every grammar in it is expanded.
#[macro_export]
macro_rules! grammar {
    ($($any:tt)*) => {
        compile_error!("a grammar transplant.sh has not expanded");
    };
}

/// The crate's `test_case!`, over the module `cased` its grammar expanded to.
#[macro_export]
macro_rules! test_case {
    ($name:ident, { $($cased:tt)* }, [ $($cases:tt)* ] $(,)?) => {
        $crate::test_case!($name, rule: parse_main, { $($cased)* }, [ $($cases)* ]);
    };
    ($name:ident, rule: $parse:ident, { $($cased:tt)* }, [ $(($input:expr, $($check:tt)*)),* $(,)? ] $(,)?) => {
        #[allow(non_snake_case)]
        mod $name {
            #[allow(unused_imports)]
            use $crate::{testing::WinnowTestExt, ParseContext};

            $($cased)*

            #[test]
            fn run() {
                $(
                    $crate::case_checked!(cased::$parse().parse_test($input), $($check)*);
                )*
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! case_checked {
    ($result:expr, val $expect:expr) => {
        $result.assert_success_is($expect)
    };
    ($result:expr, err $message:expr) => {
        $result.assert_failure_contains($message)
    };
    ($result:expr, check $closure:expr) => {
        $result.assert_success_with($closure)
    };
}

/// A state that holds the declared one; what the hand-written parsers of the
/// tests ask for. The generator itself takes the declared state as it is.
pub trait StateOf<T> {
    fn state(&mut self) -> &mut T;
}

impl<T> StateOf<T> for T {
    fn state(&mut self) -> &mut T {
        self
    }
}

pub trait InternerOf<I> {
    fn interner(&mut self) -> &mut I;
}

impl<I> InternerOf<I> for I {
    fn interner(&mut self) -> &mut I {
        self
    }
}
