use std::io::Read;
use winnow::error::ErrMode;
use winnow::stream::{Location, Stream as _};
use winnow_grammar_rt::rt::{self, stream::{self, Fail, Pass, Stream, Kind}, InputOf, Slice, Reading, Buf, Drops};
use winnow_grammar_rt::{Ctx, Diagnose, ParseContext, ParseError};

struct Given { bytes: Vec<u8>, at: usize, most: usize, fails: usize }
impl Read for Given {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        if self.at >= self.fails { return Err(std::io::Error::other("gone")); }
        let n = into.len().min(self.most).min(self.bytes.len() - self.at);
        into[..n].copy_from_slice(&self.bytes[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}
fn missing<B: Slice, C: Ctx>(input: &mut InputOf<B, C>, what: &str) -> ParseError {
    if input.state.cx_mut().diagnosing { ParseError::from_stream(input).add_expected(what) } else { missing0() }
}
fn missing0() -> ParseError { ParseError::undiagnosed() }
fn rest<B: Slice, C: Ctx>(input: &InputOf<B, C>) -> Vec<u8> { use winnow::stream::AsBStr; input.as_bstr().to_vec() }
fn word<B: Slice, C: Ctx>(input: &mut InputOf<B, C>, what: &str) -> Result<(), ErrMode<ParseError>> {
    if !rest(input).starts_with(what.as_bytes()) { return Err(ErrMode::Backtrack(missing(input, what))); }
    let _ = input.next_slice(what.len());
    Ok(())
}
fn failed(e: ErrMode<ParseError>) -> Fail {
    match e { ErrMode::Backtrack(e) => Fail::Backtrack(Some(e)), ErrMode::Cut(e) => Fail::Cut(Some(e)), _ => unreachable!() }
}
fn step_word<B: Slice, C: Ctx>(input: &mut InputOf<B, C>, what: &str) -> Result<(), Fail> {
    stream::edge_reach(what.len(), |i: &mut InputOf<B, C>| word(i, what)).parse_next(input).map_err(failed)
}
use winnow::Parser;
fn item<B: Slice, C: Ctx>(input: &mut InputOf<B, C>, pass: &Pass, what: &str) -> Result<bool, Fail> {
    let r = rest(input);
    if r.starts_with(b";") { return Ok(false); }
    if r.starts_with(b"!") { return Err(Fail::Cut(Some(missing(input, "x")))); }
    if r.starts_with(b".") { let _ = input.next_slice(1); return Err(Fail::Stop); }
    step_word(input, what)?;
    let _ = input.current_token_start();
    Ok(stream::commit(input, pass) || !pass.last())
}
fn shown(e: &ParseError) -> String {
    let at = match &e.excerpt { Some(x) => format!("{}:{}", x.line, x.column), None => "-".into() };
    format!("{} at {} [{}] also [{}] {} found {} in [{}] utf8 {}", e.offset, at, e.expected.join(" "), e.also.join(" "),
        e.message.as_deref().unwrap_or("-"), e.found.as_deref().unwrap_or("-"), e.rule_stack.join(" "),
        e.invalid_utf8.map(|b| b as i64).unwrap_or(-1))
}
fn parsed<K: Kind + 'static, const P: bool>(bytes: &[u8], what: &'static str, most: usize, fails: usize, block: usize, max: usize, d: Diagnose) -> String {
    let mut cx = ParseContext::with_state(0usize);
    cx.diagnose = d;
    let mut r = Reading::default(); r.block = block; r.max_frame = max;
    let given = Given { bytes: bytes.to_vec(), at: 0, most, fails };
    let mut n = 0;
    let out = (|| -> Result<(), ParseError> {
        let mut s = Stream::<K, _, usize, true, false, Buf<Drops>, P>::new(given, &mut cx, r, what.len().max(3));
        while s.items(&["list"], &mut n, |i, p, _, _| item(i, p, what), || stream::replayer(move |i, p, _| item(i, p, what)))? {}
        s.chunk(&["end"], |i, _, _| step_word(i, ";"), || stream::replayer(move |i, _, _| step_word(i, ";")))?;
        s.end_of_input()
    })();
    let got = match out { Ok(()) => "ok".to_string(), Err(e) => shown(&e) };
    format!("{n} {got}")
}
fn main() {
    let ab = "ab"; let ae = "aé";
    let cases: Vec<(&str, Vec<u8>, bool, &'static str, usize, usize)> = vec![
        ("plain", b"abababab;".to_vec(), false, ab, usize::MAX, 100),
        ("wrong", b"abab\nxy".to_vec(), false, ab, usize::MAX, 100),
        ("half", b"ababax;".to_vec(), false, ab, usize::MAX, 100),
        ("cut", b"abab!;".to_vec(), false, ab, usize::MAX, 100),
        ("stop", b"ab.;".to_vec(), false, ab, usize::MAX, 100),
        ("open", b"abab".to_vec(), false, ab, usize::MAX, 100),
        ("more", b"ab;x y".to_vec(), false, ab, usize::MAX, 100),
        ("gone", b"ababab;".to_vec(), false, ab, 3, 100),
        ("text", "aéaé;".into(), true, ae, usize::MAX, 100),
        ("bad", b"a\xc3\xa9a\xc3\xa9\xffa;".to_vec(), true, ae, usize::MAX, 100),
        ("badin", b"a\xc3\xa9a\xc3x;".to_vec(), true, ae, usize::MAX, 100),
        ("cutchar", b"a\xc3\xa9a\xc3".to_vec(), true, ae, usize::MAX, 100),
        ("empty", b"".to_vec(), true, ae, usize::MAX, 100),
        ("far", b"abababab;".to_vec(), false, ab, usize::MAX, 0),
    ];
    for (name, b, text, what, fails, max) in &cases {
        for d in [Diagnose::Off, Diagnose::Eager, Diagnose::Replay, Diagnose::ReplayInPlace] {
            for most in [1usize, 3, 64] {
                for (pl, f) in [(false, if *text { parsed::<stream::Text, false> } else { parsed::<stream::Bytes, false> } as fn(&[u8], &'static str, usize, usize, usize, usize, Diagnose) -> String),
                    (true, if *text { parsed::<stream::Text, true> } else { parsed::<stream::Bytes, true> })] {
                    for block in [1usize, 8] {
                        println!("{name}/{d:?}/{most}/{block}/{pl}\t{}", f(b, what, most, *fails, block, *max, d));
                    }
                }
            }
        }
    }
}
