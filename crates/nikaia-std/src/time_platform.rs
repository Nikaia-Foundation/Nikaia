//! A span of time, and the one call that waits out one.
//!
//! [ADR-150](../../../docs/specification/adr/adr-150.md): the type is
//! `std::time::Duration`, it is written `5.seconds()`, and the language learns
//! nothing — no keyword, no suffix literal, no type in the grammar. What is
//! here is a re-export, one extension trait, and `sleep`.

/// **A span of time** ([ADR-150](../../../docs/specification/adr/adr-150.md)
/// D1), which is the language below's own.
///
/// It is re-exported rather than wrapped, because a wrapper would be a second
/// type with the same meaning and nothing to say that the first one does not.
pub use std::time::Duration;

/// **A reading of the monotonic clock** ([ADR-368](../../../docs/specification/adr/adr-368.md)
/// D1), the language below's own, re-exported as `Duration` is.
///
/// It never goes back, says nothing about the calendar, and means something
/// only within the run that read it.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
pub use std::time::Instant;

/// **A reading of the monotonic clock on `wasm32-unknown`** (#4291): the
/// language below's panics there, so it is `time.nika`'s `HostInstant`, over
/// the host's `performance.now()` (`host-clock`).
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use lowered::HostInstant as Instant;

/// **The clocks, written in Nikaia** (`time.nika`, ADR-steps-v1 D7): the
/// trait `time::Clock` and the real clock `time::Real`, lowered to `time.rs`
/// and included here. The lints allowed are the lowering's: `!(a < b)` of an
/// `Ord` type, and `HostInstant`'s `impl Eq` method `eq`.
#[allow(
    unsafe_code,
    clippy::new_without_default,
    clippy::neg_cmp_op_on_partial_ord,
    clippy::should_implement_trait
)]
#[cfg_attr(
    not(all(target_arch = "wasm32", target_os = "unknown")),
    allow(dead_code) // `host_since_epoch` reads the wall clock only on `wasm32-unknown`
)]
mod lowered {
    #[allow(unused_imports)]
    use crate::abort::panic;
    #[allow(unused_imports)]
    use crate::time::{DurationExt, DurationIn};
    #[allow(unused_imports)]
    use std::cmp::Ordering;
    include!("time.rs");
}
pub use lowered::{Clock, HostInstant, Real};

/// `time::utc_text(since)`: its Nikaia half, `runtime/time_spans.nika` (#3609).
pub use crate::runtime::utc_text;

/// **The span since this run's first reading of it** (ADR-steps-v1 D7): the
/// origin of `time::Real`, read on the monotonic clock.
pub fn since_start() -> Duration {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}

/// **`time::now()`** ([ADR-368](../../../docs/specification/adr/adr-368.md)
/// D1): the monotonic clock, read. `i.elapsed()` is the language below's own
/// method; `b.since(a)` is [`InstantSince`].
pub fn now() -> Instant {
    Instant::now()
}

/// **`time::since_epoch()`** (#922, [ADR-368](../../../docs/specification/adr/adr-368.md)):
/// the wall clock, read as the span since the Unix epoch, zero before it. It
/// is what a file's time is stamped in, so only it compares with
/// `fs::Metadata::modified`; it can go back, so a span within a run is
/// measured with [`now`], never with it.
pub fn since_epoch() -> Duration {
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    return std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    return lowered::host_since_epoch();
}

/// **The host's monotonic clock in milliseconds** (#4291,
/// ADR-platform-layer-v1): the platform call under `HostInstant::now`. On
/// `wasm32-unknown` the import `env.nikaia_monotonic`, `performance.now()`;
/// elsewhere the span since this run's first reading of it.
pub fn host_monotonic() -> f64 {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    return host_clock::monotonic();
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    {
        static ORIGIN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        ORIGIN
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_secs_f64()
            * 1000.0
    }
}

/// **The host's wall clock in milliseconds since the Unix epoch** (#4291,
/// ADR-platform-layer-v1): the platform call under `time::since_epoch` on
/// `wasm32-unknown`, the import `env.nikaia_wall`, `Date.now()`; elsewhere
/// the language below's wall clock.
pub fn host_wall() -> f64 {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    return host_clock::wall();
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    return std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
        * 1000.0;
}

/// **`b.since(a)`** ([ADR-368](../../../docs/specification/adr/adr-368.md)
/// D1): the span from `a` to `b`, **zero where `b` is earlier** - the language
/// below's `saturating_duration_since`, under the name Part III gives it.
pub trait InstantSince {
    /// The span from `earlier` to this reading, or zero where it is later.
    fn since(self, earlier: Instant) -> Duration;
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
impl InstantSince for Instant {
    fn since(self, earlier: Instant) -> Duration {
        self.saturating_duration_since(earlier)
    }
}

/// On `wasm32-unknown`, `HostInstant`'s own `span_from`, written in Nikaia.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl InstantSince for Instant {
    fn since(self, earlier: Instant) -> Duration {
        HostInstant::span_from(&self, &earlier)
    }
}

/// **`b - a` of two readings on `wasm32-unknown`** (#4291): the emitter
/// writes the language below's `-` there, as on `std::time::Instant`, which
/// saturates at zero; this hands it to `span_from`.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl std::ops::Sub for Instant {
    type Output = Duration;
    fn sub(self, earlier: Instant) -> Duration {
        HostInstant::span_from(&self, &earlier)
    }
}

/// **`5.seconds()`** ([ADR-150](../../../docs/specification/adr/adr-150.md)
/// D2), as a method on an integer.
///
/// The spelling was chosen by whoever wrote Part II 12.4, and D3 is why it is
/// not `5s`: a literal has no suffix, and a rule with an exception in it is a
/// rule a reader has to remember rather than one they can apply.
///
/// **Two implementations and not one**, because Part I 2.2 offers two integer
/// types ([ADR-285](../../../docs/specification/adr/adr-285.md)) and `5` is an
/// `i32` where nothing asks otherwise: a program that writes `count.minutes()`
/// on an `i64` and `5.seconds()` on a literal would otherwise have one of the
/// two refused in the language below's words about a file nobody wrote
/// (Part III C.1).
///
/// **A negative count is no time at all.** A duration is unsigned below, and
/// the alternative to saturating at zero is aborting on a subtraction that came
/// out the wrong way — which is not what a program asking to wait wants.
pub trait DurationExt {
    /// This many hours.
    fn hours(self) -> Duration;
    /// This many minutes.
    fn minutes(self) -> Duration;
    /// This many seconds.
    fn seconds(self) -> Duration;
    /// This many thousandths of a second.
    fn millis(self) -> Duration;
    /// This many millionths of a second.
    fn micros(self) -> Duration;
}

macro_rules! spans {
    ($($number:ty),+) => {$(
        impl DurationExt for $number {
            fn hours(self) -> Duration {
                Duration::from_secs(unsigned(self).saturating_mul(3600))
            }
            fn minutes(self) -> Duration {
                Duration::from_secs(unsigned(self).saturating_mul(60))
            }
            fn seconds(self) -> Duration {
                Duration::from_secs(unsigned(self))
            }
            fn millis(self) -> Duration {
                Duration::from_millis(unsigned(self))
            }
            fn micros(self) -> Duration {
                Duration::from_micros(unsigned(self))
            }
        }
    )+};
}

spans!(i32, i64);

/// **`timeout.in_seconds()`** ([ADR-150](../../../docs/specification/adr/adr-150.md)
/// D5): a span read back as a number, in the five units it is made in.
///
/// **Whole units, cut off**: 90 seconds is one minute, as an integer division
/// is. The answer is an `i64`, a count's type
/// ([ADR-285](../../../docs/specification/adr/adr-285.md) D1). **Past
/// `i64::MAX` it stays at `i64::MAX`**, mirroring the constructors: only a
/// span that was itself saturated (`i64::MAX.hours()`) gets there, and *for
/// ever* read back as the largest number is what a timeout computation wants
/// rather than an abort. Rust's own `as_secs` and kin are not in the ledger.
pub trait DurationIn {
    /// How many whole hours.
    fn in_hours(self) -> i64;
    /// How many whole minutes.
    fn in_minutes(self) -> i64;
    /// How many whole seconds.
    fn in_seconds(self) -> i64;
    /// How many whole thousandths of a second.
    fn in_millis(self) -> i64;
    /// How many whole millionths of a second.
    fn in_micros(self) -> i64;
    /// How many whole billionths of a second
    /// ([ADR-368](../../../docs/specification/adr/adr-368.md) D2), the reading
    /// a measurement wants.
    fn in_nanos(self) -> i64;
}

impl DurationIn for Duration {
    fn in_hours(self) -> i64 {
        counted(u128::from(self.as_secs() / 3600))
    }
    fn in_minutes(self) -> i64 {
        counted(u128::from(self.as_secs() / 60))
    }
    fn in_seconds(self) -> i64 {
        counted(u128::from(self.as_secs()))
    }
    fn in_millis(self) -> i64 {
        counted(self.as_millis())
    }
    fn in_micros(self) -> i64 {
        counted(self.as_micros())
    }
    fn in_nanos(self) -> i64 {
        counted(self.as_nanos())
    }
}

/// A count read back out of a span: past `i64::MAX` it stays there.
fn counted(count: u128) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

/// A count as the language below's durations take it: negative is none.
fn unsigned(count: impl Into<i64>) -> u64 {
    u64::try_from(count.into()).unwrap_or(0)
}

/// **A span's arithmetic stops the program on the line that wrote it**
/// (#2144). `5.seconds() - 7.seconds()` stops the program as plain `-` on
/// integers does ([ADR-402](../../../docs/specification/adr/adr-402.md) D1),
/// but the language below's `Duration::sub` panics inside its own file,
/// where [ADR-300](../../../docs/specification/adr/adr-300.md)'s table has no
/// Nikaia line. The compiler writes each `+`, `-`, `*` and `/` with a span
/// (and their `+=` forms) as a call to these instead, `#[track_caller]`, so
/// the abort names the caller's place, as [`crate::num::to_i32`] does.
pub trait SpanPlus<R> {
    /// What the sum is.
    type Output;
    /// The sum, or an abort where it leaves the type.
    fn plus(self, other: R) -> Self::Output;
}

/// `-` on a span or an instant (#2144), as [`SpanPlus`].
pub trait SpanMinus<R> {
    /// What the difference is.
    type Output;
    /// The difference, or an abort where it leaves the type.
    fn minus(self, other: R) -> Self::Output;
}

/// `*` on a span (#2144), as [`SpanPlus`].
pub trait SpanTimes<R> {
    /// What the product is.
    type Output;
    /// The product, or an abort where it leaves the type.
    fn times(self, other: R) -> Self::Output;
}

/// `/` on a span (#2144), as [`SpanPlus`].
pub trait SpanOver<R> {
    /// What the quotient is.
    type Output;
    /// The quotient, or an abort where the divisor is zero.
    fn over(self, other: R) -> Self::Output;
}

impl SpanPlus<Duration> for Duration {
    type Output = Duration;
    #[track_caller]
    fn plus(self, other: Duration) -> Duration {
        match self.checked_add(other) {
            Some(sum) => sum,
            None => panic!("a span is too long: {self:?} plus {other:?}"),
        }
    }
}

impl SpanMinus<Duration> for Duration {
    type Output = Duration;
    #[track_caller]
    fn minus(self, other: Duration) -> Duration {
        match self.checked_sub(other) {
            Some(difference) => difference,
            None => panic!("a span cannot be negative: {self:?} minus {other:?}"),
        }
    }
}

impl SpanTimes<u32> for Duration {
    type Output = Duration;
    #[track_caller]
    fn times(self, other: u32) -> Duration {
        match self.checked_mul(other) {
            Some(product) => product,
            None => panic!("a span is too long: {self:?} times {other}"),
        }
    }
}

impl SpanTimes<Duration> for u32 {
    type Output = Duration;
    #[track_caller]
    fn times(self, other: Duration) -> Duration {
        other.times(self)
    }
}

impl SpanOver<u32> for Duration {
    type Output = Duration;
    #[track_caller]
    fn over(self, other: u32) -> Duration {
        match self.checked_div(other) {
            Some(quotient) => quotient,
            None => panic!("a span cannot be divided by zero: {self:?} over 0"),
        }
    }
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
impl SpanPlus<Duration> for Instant {
    type Output = Instant;
    #[track_caller]
    fn plus(self, other: Duration) -> Instant {
        match self.checked_add(other) {
            Some(later) => later,
            None => panic!("an instant is past the clock's end: {other:?} after it"),
        }
    }
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
impl SpanMinus<Duration> for Instant {
    type Output = Instant;
    #[track_caller]
    fn minus(self, other: Duration) -> Instant {
        match self.checked_sub(other) {
            Some(earlier) => earlier,
            None => panic!("an instant is before the clock's start: {other:?} before it"),
        }
    }
}

/// On `wasm32-unknown`, `HostInstant`'s own `plus`, written in Nikaia.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl SpanPlus<Duration> for Instant {
    type Output = Instant;
    fn plus(self, other: Duration) -> Instant {
        HostInstant::plus(&self, other)
    }
}

/// On `wasm32-unknown`, `HostInstant`'s own `minus`, written in Nikaia.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl SpanMinus<Duration> for Instant {
    type Output = Instant;
    fn minus(self, other: Duration) -> Instant {
        HostInstant::minus(&self, other)
    }
}

/// `a += b` on a span or an instant (#2144): [`SpanPlus`] into the place.
#[track_caller]
pub fn plus_into<A: SpanPlus<B, Output = A> + Copy, B>(place: &mut A, other: B) {
    *place = (*place).plus(other);
}

/// `a -= b` on a span or an instant (#2144): [`SpanMinus`] into the place.
#[track_caller]
pub fn minus_into<A: SpanMinus<B, Output = A> + Copy, B>(place: &mut A, other: B) {
    *place = (*place).minus(other);
}

/// `a *= n` on a span (#2144): [`SpanTimes`] into the place.
#[track_caller]
pub fn times_into<A: SpanTimes<B, Output = A> + Copy, B>(place: &mut A, other: B) {
    *place = (*place).times(other);
}

/// `a /= n` on a span (#2144): [`SpanOver`] into the place.
#[track_caller]
pub fn over_into<A: SpanOver<B, Output = A> + Copy, B>(place: &mut A, other: B) {
    *place = (*place).over(other);
}

/// **Wait out a span** — Part II 12.4's own call, and a suspension point.
///
/// The thread is given up rather than held: what this arranges is to be polled
/// again at a time rather than at a completion, and the executor's park takes
/// the nearest such time as its bound
/// ([`crate::rt::timer`]). So a program that sleeps
/// runs its other tasks while it does, which is the whole difference between
/// this and `std::thread::sleep`.
pub async fn sleep(span: Duration) {
    if span.is_zero() {
        return;
    }
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    return HostSleeping {
        until: host_monotonic() + span.as_secs_f64() * 1000.0,
    }
    .await;
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    Sleeping {
        until: std::time::Instant::now() + span,
    }
    .await
}

/// **Wait until an instant**, as [`sleep`] waits out a span: the deadline of
/// `async(within: d)` ([`crate::task::Deadline`]) counts from the form's
/// start, not from the wait.
pub(crate) async fn sleep_until(until: std::time::Instant) {
    if until <= std::time::Instant::now() {
        return;
    }
    Sleeping { until }.await
}

/// The future behind [`sleep`].
///
/// **It stores no waker**, for the reason `rt::io`'s own futures store none:
/// the executor is the only thing on this thread that parks, and what wakes
/// this one is the clock rather than anybody's call. What it does instead is
/// tell the executor when to look again. A task that runs in place reads that
/// time back after its poll and keeps it as its deadline (#3251), so a wake of
/// the main line polls it only once the time has come.
struct Sleeping {
    until: std::time::Instant,
}

impl std::future::Future for Sleeping {
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        _context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<()> {
        if std::time::Instant::now() >= self.until {
            return std::task::Poll::Ready(());
        }
        crate::rt::timer::wake_at(self.until);
        std::task::Poll::Pending
    }
}

/// [`Sleeping`] on `wasm32-unknown` (#4292): the target has no `Instant`, so
/// the deadline is a reading of the host's monotonic clock in milliseconds,
/// and `rt::hosted` asks the host for a timer to it (`env.nikaia_timer`).
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
struct HostSleeping {
    until: f64,
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl std::future::Future for HostSleeping {
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        _context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<()> {
        if host_monotonic() >= self.until {
            return std::task::Poll::Ready(());
        }
        crate::rt::timer::wake_at_host(self.until);
        std::task::Poll::Pending
    }
}
