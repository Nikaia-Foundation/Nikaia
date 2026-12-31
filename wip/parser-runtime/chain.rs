// A chain of eight `throws` functions that succeed, as the lowering writes them.
use nikaia_std::error::{throwing, Thrown};
use std::future::Future;
use std::hint::black_box;

#[derive(Debug, Clone)]
pub struct Bad<const N: usize>(pub [i64; N]);

/// An error whose large part is absent, inline and behind a box.
#[derive(Debug, Clone)]
pub struct Bare<const N: usize>(pub Option<[i64; N]>);
#[derive(Debug, Clone)]
pub struct Bareb<const N: usize>(pub Option<Box<[i64; N]>>);
impl<const N: usize> Made for Bare<N> { #[inline] fn made(_n: i64) -> Self { Bare(None) } }
impl<const N: usize> Made for Bareb<N> { #[inline] fn made(_n: i64) -> Self { Bareb(None) } }
#[derive(Debug, Clone)]
pub struct Full<const N: usize>(pub Option<[i64; N]>);
#[derive(Debug, Clone)]
pub struct Fullb<const N: usize>(pub Option<Box<[i64; N]>>);
impl<const N: usize> Made for Full<N> { #[inline] fn made(n: i64) -> Self { Full(Some([n; N])) } }
impl<const N: usize> Made for Fullb<N> { #[inline] fn made(n: i64) -> Self { Fullb(Some(Box::new([n; N]))) } }
use nikaia_std::block::Boxed;
#[derive(Debug)]
pub struct Barec<const N: usize>(pub Boxed<Option<[i64; N]>, true>);
#[derive(Debug)]
pub struct Fullc<const N: usize>(pub Boxed<Option<[i64; N]>, true>);
impl<const N: usize> Made for Barec<N> { #[inline] fn made(_n: i64) -> Self { Barec(Boxed::new_or_constant(None)) } }
impl<const N: usize> Made for Fullc<N> { #[inline] fn made(n: i64) -> Self { Fullc(Boxed::new_or_constant(Some([n; N]))) } }
trait Made: Sized { fn made(n: i64) -> Self; }
impl<const N: usize> Made for Bad<N> { #[inline] fn made(n: i64) -> Self { Bad([n; N]) } }
impl<const N: usize> Made for Box<Bad<N>> { #[inline] fn made(n: i64) -> Self { Box::new(Bad([n; N])) } }

macro_rules! chain { ($m:ident, $T:ty, $make:expr, $add:expr) => { mod $m { use super::*;
    #[inline(never)] pub fn f0<E: Made>(n: i64) -> Result<$T, Thrown<E>> {
        if n < 0 { return Err(throwing(E::made(n), &"leaf")); }
        Ok($make(n)) }
    step!(f1, f0, $T, $add); step!(f2, f1, $T, $add); step!(f3, f2, $T, $add); step!(f4, f3, $T, $add);
    step!(f5, f4, $T, $add); step!(f6, f5, $T, $add); step!(f7, f6, $T, $add);
} } }
macro_rules! step { ($f:ident, $g:ident, $T:ty, $add:expr) => {
    #[inline(never)] pub fn $f<E: Made>(n: i64) -> Result<$T, Thrown<E>> { let x = $g::<E>(n)?; Ok($add(x)) } } }
chain!(num, i64, |n: i64| n % 7, |x: i64| x ^ 1);
chain!(trio, [i64; 3], |n: i64| [n, n ^ 5, n % 7], |x: [i64; 3]| [x[0] ^ 1, x[1], x[2]]);
chain!(unit, (), |n: i64| { black_box(n); }, |x: ()| x);

// The same as `async fn`, and through a code parameter, as `sync(f)` functions are lowered.
macro_rules! astep { ($f:ident, $g:ident) => {
    pub async fn $f<E: Made>(n: i64) -> Result<i64, Thrown<E>> { let x = $g::<E>(n).await?; Ok(x ^ 1) } } }
mod anum { use super::*;
    pub async fn f0<E: Made>(n: i64) -> Result<i64, Thrown<E>> {
        if n < 0 { return Err(throwing(E::made(n), &"leaf")); }
        Ok(n % 7) }
    astep!(f1, f0); astep!(f2, f1); astep!(f3, f2); astep!(f4, f3); astep!(f5, f4); astep!(f6, f5); astep!(f7, f6);
}
macro_rules! hstep { ($f:ident, $g:ident) => {
    pub async fn $f<E: Made>(n: i64, body: &mut impl AsyncFnMut(i64) -> Result<i64, Thrown<E>>) -> Result<i64, Thrown<E>> {
        let x = $g::<E>(n, &mut async |n| { let y = body(n).await?; Ok(y ^ 1) }).await?; Ok(x ^ 1) } } }
mod held { use super::*;
    pub async fn f0<E: Made>(n: i64, body: &mut impl AsyncFnMut(i64) -> Result<i64, Thrown<E>>) -> Result<i64, Thrown<E>> { body(n).await }
    hstep!(f1, f0); hstep!(f2, f1); hstep!(f3, f2);
}
// A walk's step: the answer is put into another enum, and that one is handed on.
enum Fail<E> { Backtrack(Option<E>), Cut(Option<E>), Stop }
enum Tried<E> { Taken, Over, Failed(Fail<E>) }
#[inline(never)] fn step<E: Made>(n: i64) -> Result<bool, Thrown<Fail<E>>> {
    if n < 0 { return Err(throwing(if n < -5 { Fail::Cut(Some(E::made(n))) } else if n < -9 { Fail::Stop } else { Fail::Backtrack(Some(E::made(n))) }, &"step")); }
    Ok(n % 7 != 0) }
#[inline(never)] fn tried<E: Made>(n: i64) -> Tried<E> {
    match step::<E>(n) { Ok(true) => Tried::Taken, Ok(false) => Tried::Over, Err(e) => Tried::Failed(e.split().0) } }
#[inline(never)] fn wrap<E: Made>(n: i64) -> Tried<E> {
    match tried::<E>(n) { Tried::Taken => Tried::Taken, Tried::Over => Tried::Over, Tried::Failed(Fail::Stop) => Tried::Over, x => x } }
fn once<T>(f: impl std::future::Future<Output = T>) -> T {
    let mut f = std::pin::pin!(f);
    match f.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(x) => x, _ => panic!() } }

fn run<E: Made>(kind: &str, rounds: i64, failing: i64) -> i64 {
    let mut s = 0i64;
    for i in 0..rounds {
        let n = if failing > 0 && i % failing == 0 { -1 } else { i };
        s = s.wrapping_add(match kind {
            "num" => num::f7::<E>(black_box(n)).unwrap_or(1),
            "async" => once(anum::f7::<E>(black_box(n))).unwrap_or(1),
            "held" => once(held::f3::<E>(black_box(n), &mut async |n| num::f0::<E>(n))).unwrap_or(1),
            "wrap" => match wrap::<E>(black_box(n)) { Tried::Taken => 1, Tried::Over => 2, Tried::Failed(f) => { black_box(&f); 3 } },
            "trio" => trio::f7::<E>(black_box(n)).map(|x| x[0] + x[2]).unwrap_or(1),
            _ => unit::f7::<E>(black_box(n)).map(|_| 2).unwrap_or(1),
        });
    }
    s
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (rounds, failing) = (a[4].parse().unwrap(), a[5].parse().unwrap());
    macro_rules! at { ($($n:literal)*) => { match (a[3].as_str(), a[2].parse::<usize>().unwrap()) {
        $(("value", $n) => run::<Bad<{$n / 8}>>(&a[1], rounds, failing), ("nullv", $n) => run::<Bare<{$n / 8}>>(&a[1], rounds, failing), ("nullb", $n) => run::<Bareb<{$n / 8}>>(&a[1], rounds, failing), ("setv", $n) => run::<Full<{$n / 8}>>(&a[1], rounds, failing), ("setb", $n) => run::<Fullb<{$n / 8}>>(&a[1], rounds, failing), ("nullc", $n) => run::<Barec<{$n / 8}>>(&a[1], rounds, failing), ("setc", $n) => run::<Fullc<{$n / 8}>>(&a[1], rounds, failing), ("boxed", $n) => run::<Box<Bad<{$n / 8}>>>(&a[1], rounds, failing),)*
        _ => panic!() } } }
    println!("{}", at!(8 16 24 32 48 64 96 128 256));
}
