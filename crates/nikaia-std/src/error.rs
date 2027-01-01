//! Kap 7.1: what an error carries besides its message.
//!
//! An error raised by `throw` arrives here on its way into the failure channel.
//! What this module adds is the part the author did not write and should not
//! have to: where it was raised, what joined it on the way, and — only where a
//! program asked for it — a stack trace.
//!
//! **Why the trace is not simply always there.** Capturing one costs about
//! 28 300 instructions per error - roughly sixteen times what the rest of the
//! program does - for a value almost nothing reads. So it is off unless
//! `NIKAIA_TRACE` asks for it. The measurement behind that number, and the
//! reasoning that made it the deciding one, are ADR-023 §3.2.
//!
//! **`NIKAIA_TRACE` is the only switch.** `Backtrace::capture()` consults
//! `RUST_BACKTRACE`/`RUST_LIB_BACKTRACE` and is `Disabled` unless one of them
//! is set, so a program told to trace would silently not have traced. This
//! module uses `force_capture` behind its own flag: one variable decides, and
//! it is the one the message names.

use std::backtrace::{Backtrace, BacktraceStatus};
use std::error::Error;
use std::fmt;
use std::sync::atomic::{AtomicU8, Ordering};

use ref_or_box::{Either, RefOrBox};

// One joined failure under the one it joined (ADR-292 D8), in Nikaia.
use crate::runtime::error::{indented, long_head, trace_note};

/// Whether this process captures a trace when an error is raised: not read yet,
/// or what [`tracing`] read. One byte, so that the site of a `throw` tests it
/// with one comparison.
static TRACING: AtomicU8 = AtomicU8::new(TRACING_UNREAD);
const TRACING_UNREAD: u8 = 0;
const TRACING_OFF: u8 = 1;
const TRACING_ON: u8 = 2;

/// Whether this process captures a trace when an error is raised.
///
/// Read from the environment once. A program that never asks pays one
/// comparison per error, and nothing for the capture itself.
fn tracing() -> bool {
    match TRACING.load(Ordering::Relaxed) {
        TRACING_OFF => return false,
        TRACING_ON => return true,
        _ => {}
    }
    let on = std::env::var("NIKAIA_TRACE").is_ok_and(|v| v != "0" && !v.is_empty());
    let read = if on { TRACING_ON } else { TRACING_OFF };
    TRACING.store(read, Ordering::Relaxed);
    on
}

/// Where a `throw` was, as the compiler wrote it: **a reference to the text**
/// rather than the text's own two words, so that it fits in one word beside a
/// tag ([ADR-280](../../../docs/specification/adr/adr-280.md) D24). The emitter
/// writes `&"load"`, which the language below promotes to a `'static` like any
/// constant, so it still costs nothing at run time.
pub type Origin = &'static &'static str;

/// Everything an error carries besides itself, **in one word**
/// ([ADR-280](../../../docs/specification/adr/adr-280.md) D24).
///
/// * **Odd**: the site and nothing else - the address of the [`Origin`] with
///   its lowest bit set. That is what nearly every error is: nothing joined it,
///   and nobody asked for a trace.
/// * **Even**: the address of a [`Cold`] box holding the site, the trace and
///   the failures that joined. It is allocated only where `NIKAIA_TRACE` asked
///   for a trace or something joined, which are the two special cases, so only
///   they pay for it.
///
/// Both are addresses of something at least two bytes aligned, so the low bit
/// is free; and neither is zero, so a `Result` or an `Option` around an
/// envelope finds its niche **here**, whatever the author's error type looks
/// like (D2).
struct Tail<S> {
    word: RefOrBox<&'static str, Cold<S>>,
}

/// The part of the envelope only the special cases need
/// ([ADR-280](../../../docs/specification/adr/adr-280.md) D24).
struct Cold<S> {
    origin: &'static str,
    trace: Option<Backtrace>,
    /// **The failures that joined this one**
    /// ([ADR-292](../../../docs/specification/adr/adr-292.md) D8), in the
    /// order they joined.
    ///
    /// What fills it is an `overlap` whose later branches failed too (D2), or
    /// a cleanup that failed while an error was already leaving: the block
    /// waits for every branch, so when it ends every outcome is known and the
    /// list is a **fact** rather than a race.
    secondary: Vec<S>,
    /// **The failures of another type that joined it**, in the order they
    /// joined: a sum channel's later failure of a member other than the
    /// first one's has no place in `secondary`, which holds the first one's
    /// own type, and is kept here in the box rather than dropped.
    others: Vec<Box<dyn JoinedLater>>,
    /// **Where it crossed a task's boundary** (ADR-async-v7 D23): one pair per
    /// crossing, the innermost first.
    crossings: Vec<Crossing>,
}

/// **One crossing of a task's boundary** (ADR-async-v7 D23, Part I 7.1): where
/// the task was started (the `async` form), and where its failure arrived
/// (the wait point, the `join` of a handle, or the group's end), both as text
/// the compiler wrote; and, where `NIKAIA_TRACE` asked for one, the trace of
/// the code that waited, captured where the failure arrived.
struct Crossing {
    started: &'static str,
    arrived: Option<&'static str>,
    trace: Option<Backtrace>,
}

impl<S> Tail<S> {
    /// The site alone, in the word itself. No allocation.
    #[inline]
    fn site(origin: Origin) -> Tail<S> {
        Tail {
            word: RefOrBox::from_ref(origin),
        }
    }

    /// The cold part, boxed, with the box's address as the word.
    fn cold(cold: Cold<S>) -> Tail<S> {
        Tail {
            word: RefOrBox::from_box(Box::new(cold)),
        }
    }

    /// What a `throw` attaches: the site, and a trace where this process was
    /// asked for one.
    ///
    /// The site alone is an address with a bit set, so it is built where the
    /// `throw` stands; everything else is out of line (ADR-failure-return-1 D1).
    #[inline]
    fn raised(origin: Origin) -> Tail<S> {
        match TRACING.load(Ordering::Relaxed) {
            TRACING_OFF => Tail::site(origin),
            _ => Tail::raised_asked(origin),
        }
    }

    /// [`Tail::raised`] where the environment was not read yet, or asked for a
    /// trace.
    #[cold]
    #[inline(never)]
    fn raised_asked(origin: Origin) -> Tail<S> {
        match tracing() {
            // `force_capture`, not `capture`: `capture` additionally requires
            // `RUST_BACKTRACE`, so `NIKAIA_TRACE=1` alone would capture nothing.
            true => Tail::traced(origin, Backtrace::force_capture()),
            false => Tail::site(origin),
        }
    }

    fn traced(origin: Origin, trace: Backtrace) -> Tail<S> {
        Tail::cold(Cold {
            origin,
            trace: Some(trace),
            secondary: Vec::new(),
            others: Vec::new(),
            crossings: Vec::new(),
        })
    }

    fn is_site_only(&self) -> bool {
        self.as_cold().is_none()
    }

    fn as_cold(&self) -> Option<&Cold<S>> {
        match self.word.get() {
            Either::Ref(_) => None,
            Either::Boxed(cold) => Some(cold),
        }
    }

    fn origin(&self) -> &'static str {
        match self.word.get() {
            Either::Ref(origin) => origin,
            Either::Boxed(cold) => cold.origin,
        }
    }

    fn trace(&self) -> Option<&Backtrace> {
        self.as_cold().and_then(|cold| cold.trace.as_ref())
    }

    fn secondary(&self) -> &[S] {
        self.as_cold().map_or(&[], |cold| &cold.secondary)
    }

    fn others(&self) -> &[Box<dyn JoinedLater>] {
        self.as_cold().map_or(&[], |cold| &cold.others)
    }

    /// The same site, trace and list, each joined failure converted: what a
    /// hop from one channel to another keeps (ADR-280 D28). Always the cold
    /// form, which is one allocation on a path that allocates a box anyway.
    fn map_into<T>(mut self, convert: impl FnMut(S) -> T) -> Tail<T> {
        let origin = self.origin();
        let (trace, secondary, others, crossings) = match self.word.boxed_mut() {
            Some(cold) => (
                cold.trace.take(),
                std::mem::take(&mut cold.secondary),
                std::mem::take(&mut cold.others),
                std::mem::take(&mut cold.crossings),
            ),
            None => (None, Vec::new(), Vec::new(), Vec::new()),
        };
        Tail::cold(Cold {
            origin,
            trace,
            secondary: secondary.into_iter().map(convert).collect(),
            others,
            crossings,
        })
    }

    fn crossings(&self) -> &[Crossing] {
        self.as_cold().map_or(&[], |cold| &cold.crossings)
    }

    /// **The failure leaves the task it was raised in, or passed through**
    /// (ADR-async-v7 D23): a crossing started at `site`, whose arrival is not
    /// known yet. On the failure's path alone, so the box it needs is paid
    /// only there.
    fn start(&mut self, site: Origin) {
        self.cold_mut().crossings.push(Crossing {
            started: site,
            arrived: None,
            trace: None,
        });
    }

    /// **The failure arrived where a task was waited for** (D23): every
    /// crossing of it not arrived yet arrived at `site`, with the waiting
    /// code's trace where this process was asked for one.
    fn arrive(&mut self, site: Origin) {
        if let Some(cold) = self.word.boxed_mut() {
            for crossing in cold.crossings.iter_mut().filter(|c| c.arrived.is_none()) {
                crossing.arrived = Some(site);
                if tracing() {
                    crossing.trace = Some(Backtrace::force_capture());
                }
            }
        }
    }

    /// The failures that joined this one, to mark where they arrived.
    fn secondary_mut(&mut self) -> &mut [S] {
        match self.word.boxed_mut() {
            Some(cold) => &mut cold.secondary,
            None => &mut [],
        }
    }

    fn others_mut(&mut self) -> &mut [Box<dyn JoinedLater>] {
        match self.word.boxed_mut() {
            Some(cold) => &mut cold.others,
            None => &mut [],
        }
    }

    /// The cold part, made on the spot if this is the first thing to need it
    /// - which is what joining does.
    fn cold_mut(&mut self) -> &mut Cold<S> {
        if self.is_site_only() {
            *self = Tail::cold(Cold {
                origin: self.origin(),
                trace: None,
                secondary: Vec::new(),
                others: Vec::new(),
                crossings: Vec::new(),
            });
        }
        match self.word.boxed_mut() {
            Some(cold) => cold,
            None => unreachable!("the tail was given its cold part just above"),
        }
    }
}

/// An error on its way out of the function that raised it.
///
/// It is the author's error plus what the language attaches: the site, and a
/// trace where one was asked for. `Display` is the author's message and nothing
/// else, because that is what a `{error}` hole prints and what may be shown to
/// a stranger (Kap 7.1, ADR-http-v1).
///
/// **Three words**: the author's error behind its box, and the `Tail` - the
/// site, and a pointer to the trace and what joined only where there is one
/// ([ADR-280](../../../docs/specification/adr/adr-280.md) D26).
pub struct Raised {
    inner: Box<dyn Error>,
    tail: Tail<Box<dyn Error>>,
}

impl Raised {
    /// The error that was raised, under its envelope: what a caller that
    /// knows the type (the emitter's host, `EmitRefused`) looks for.
    pub fn inner(&self) -> &(dyn Error + 'static) {
        &*self.inner
    }

    /// The error that was raised, without its envelope.
    pub(crate) fn into_inner(self) -> Box<dyn Error> {
        self.inner
    }

    /// Everything, for an operator: the message, where it was raised, and the
    /// trace if this process captured one.
    ///
    /// This is what `error.full()` reaches. It is deliberately not what
    /// `{error}` prints - the short form is the one you get without thinking,
    /// and it is the one that is safe in front of a stranger.
    pub fn full(&self) -> crate::block::Text {
        crate::block::Text::from(self.long(true, false))
    }

    /// The long form, with the note about a missing trace said once - at the
    /// top, as [`Thrown`] says it - and not under every failure that joined.
    /// `escape`d where it is printed uncaught (ADR-398 D3).
    fn long(&self, note_trace: bool, escape: bool) -> String {
        // An envelope put on in the box to hold a list has no site of its own,
        // and says so as a library's error does (ADR-280 D3).
        let mut out = String::from(long_head(&shown(&self.inner, escape), self.tail.origin()));
        crossed_lines(&mut out, self.tail.crossings());
        let mut source = self.inner.source();
        while let Some(cause) = source {
            out.push_str(&format!("\n  caused by {}", shown(cause, escape)));
            source = cause.source();
        }
        trace_part(
            &mut out,
            self.tail.trace(),
            self.tail.crossings(),
            note_trace,
        );
        for later in self.tail.secondary() {
            let long = match later.downcast_ref::<Raised>() {
                Some(raised) => raised.long(false, escape),
                None if escape => crate::text::escape_control(&String::from(later.full()))
                    .as_str()
                    .to_owned(),
                None => String::from(later.full()),
            };
            out.push_str(&indented(&long));
        }
        for later in self.tail.others() {
            out.push_str(&indented(&later.long_form_in(escape)));
        }
        out
    }

    /// Where the `throw` was, as the compiler wrote it.
    pub fn origin(&self) -> &'static str {
        self.tail.origin()
    }
}

impl fmt::Display for Raised {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

/// The same for the boxed channel, and for the same reason.
impl fmt::Debug for Raised {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.long(true, true))
    }
}

/// **A text of the error's, as the long form shows it**: escaped where the
/// form is printed uncaught (ADR-398 D3), since by then nothing says where the
/// text came from; the lines around it are the runtime's own.
fn shown(text: &dyn fmt::Display, escape: bool) -> String {
    match escape {
        true => crate::text::escape_control(&text.to_string())
            .as_str()
            .to_owned(),
        false => text.to_string(),
    }
}

impl Error for Raised {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.inner.source()
    }
}

/// What `throw` lowers to: put the value in the failure channel, with the site
/// it came from.
#[cold]
#[inline(never)]
pub fn raise<E>(error: E, origin: Origin) -> Box<dyn Error>
where
    E: Error + 'static,
{
    Box::new(Raised {
        inner: Box::new(error),
        tail: Tail::raised(origin),
    })
}

/// The same envelope, over an error type the compiler could **name**
/// ([ADR-280](../../../docs/specification/adr/adr-280.md) D9).
///
/// Where a function's inferred error set is one type this program declares, the
/// failure channel is that type rather than a box, and this is what travels in
/// it: the author's value, plus the site [ADR-023](../../../docs/specification/adr/adr-023.md)
/// D6 says an error knows.
///
/// **A type of its own rather than a generic [`Raised`]**, and the reason is
/// the language below: `Box<dyn Error>` does not implement `Error`, so one type
/// cannot be bounded to cover both the box and a named error without the two
/// impls overlapping. Two envelopes, each honest about what it holds, is the
/// shape that compiles — and the box keeps its own `full()` with the cause
/// chain, which the named case does not need because an author's `enum` has no
/// cause below it.
///
/// **One word more than the error itself**, and a `Result` around it no larger
/// than that: the site, the trace and what joined are one `Tail`, whose word
/// is never zero ([ADR-280](../../../docs/specification/adr/adr-280.md) D24, D25).
pub struct Thrown<E> {
    inner: E,
    /// What joined it is **of this channel's own type**
    /// ([ADR-292](../../../docs/specification/adr/adr-292.md) D8), which is
    /// what makes the list possible at all: a joining block hands every branch
    /// the same channel ([ADR-292](../../../docs/specification/adr/adr-292.md)
    /// D2), so the failures that meet here are the same kind of thing as the
    /// one they meet. Each keeps its own envelope, so each keeps the site
    /// [ADR-023](../../../docs/specification/adr/adr-023.md) D6 gives it — and
    /// a secondary with secondaries of its own is D3's tree.
    tail: Tail<Thrown<E>>,
}

impl<E> Thrown<E> {
    /// The error the program actually threw, and everything the language put
    /// around it, as two values.
    ///
    /// What a `catch` binds is the error: `match error { ConfigError::NotFound(p)
    /// => … }` is about the author's `enum` and not about the envelope (D2). But
    /// the envelope is not thrown away — `error.full()` needs it and so does
    /// `throw error` (D3) — so it comes back beside the error rather than
    /// around it, and the handler holds both.
    /// The author's error, read in place.
    pub fn held(&self) -> &E {
        &self.inner
    }

    #[inline]
    pub fn split(self) -> (E, Site<E>) {
        (self.inner, Site { tail: self.tail })
    }

    /// Where the `throw` was, as the compiler wrote it.
    pub fn origin(&self) -> &'static str {
        self.tail.origin()
    }
}

impl<E: fmt::Display> Thrown<E> {
    /// Everything, for an operator — [`Raised::full`]'s answer for a named
    /// error.
    ///
    /// **With what joined it, indented under it**
    /// ([ADR-292](../../../docs/specification/adr/adr-292.md) D8). An outage
    /// that took two of three loads down reads as two failures, the second
    /// under the first, rather than as one with the rest gone.
    pub fn full(&self) -> crate::block::Text {
        crate::block::Text::from(self.long(true, false))
    }

    /// The long form, told whether to say anything about the trace, and
    /// whether to escape the error's texts (ADR-398 D3).
    ///
    /// **A secondary says nothing about it**: the note is about how this
    /// *process* was started, so repeating it under every joined failure says
    /// the same thing three times and buries the failures.
    fn long(&self, note_trace: bool, escape: bool) -> String {
        let tail = &self.tail;
        let mut out = full_form_with(
            &self.inner,
            tail.origin(),
            tail.trace(),
            tail.crossings(),
            note_trace,
            escape,
        );
        for later in tail.secondary() {
            out.push_str(&indented(&later.long(false, escape)));
        }
        for later in tail.others() {
            out.push_str(&indented(&later.long_form_in(escape)));
        }
        out
    }
}

/// What the language put around a thrown error: where it was raised, and the
/// trace if this process captured one
/// ([ADR-280](../../../docs/specification/adr/adr-280.md) D10).
///
/// It exists because a handler is handed the **error** and still has to be able
/// to answer both of the questions the envelope answers. Carrying it beside the
/// error is what lets `match error { … }` be the plain match the source wrote.
///
/// What joined the error is kept here too
/// ([ADR-292](../../../docs/specification/adr/adr-292.md) D8), for the same
/// reason the site is: both of the things the envelope holds have to stay
/// reachable from where it was opened. **One word**, the envelope's own
/// ([ADR-280](../../../docs/specification/adr/adr-280.md) D24).
pub struct Site<E> {
    tail: Tail<Thrown<E>>,
}

impl<E> Site<E> {
    /// `error.full()` in a handler a named channel reached: the message, the
    /// site, and the trace if there is one.
    ///
    /// The same string [`Thrown::full`] builds, from the two halves the handler
    /// holds rather than from one value - **the failures that joined it
    /// included** ([ADR-280](../../../docs/specification/adr/adr-280.md) D10),
    /// which the handler's half used to leave out.
    pub fn full_of(&self, error: &E) -> crate::block::Text
    where
        E: fmt::Display,
    {
        let mut out = full_form(
            error,
            self.tail.origin(),
            self.tail.trace(),
            self.tail.crossings(),
        );
        for later in self.tail.secondary() {
            out.push_str(&indented(&later.long(false, false)));
        }
        for later in self.tail.others() {
            out.push_str(&indented(&later.long_form_in(false)));
        }
        crate::block::Text::from(out)
    }

    /// `throw error`: put the error back in the channel, in the envelope it
    /// arrived in (D3).
    ///
    /// The **original** site and the original trace. A handler that passed an
    /// error on is not where it was raised, and re-capturing here would make it
    /// look like it was ([ADR-023](../../../docs/specification/adr/adr-023.md)
    /// D6).
    #[cold]
    #[inline(never)]
    pub fn refill(self, error: E) -> Thrown<E> {
        // **And what joined it travels on with it**, in the same word. A
        // handler that passes an error along passes what came with it; dropping
        // the list here would make `throw error` the one place a failure
        // quietly loses the others ([ADR-292](../../../docs/specification/adr/adr-292.md) D8).
        Thrown {
            inner: error,
            tail: self.tail,
        }
    }

    /// The failures that joined this one, for a handler that reads them
    /// ([ADR-292](../../../docs/specification/adr/adr-292.md) D8).
    pub fn secondary(&self) -> &[Thrown<E>] {
        self.tail.secondary()
    }
}

/// The long form, from its three parts.
fn full_form<E: fmt::Display>(
    error: &E,
    origin: &'static str,
    trace: Option<&Backtrace>,
    crossings: &[Crossing],
) -> String {
    full_form_with(error, origin, trace, crossings, true, false)
}

/// The same, told whether to say anything about the trace
/// ([ADR-292](../../../docs/specification/adr/adr-292.md) D8).
fn full_form_with<E: fmt::Display>(
    error: &E,
    origin: &'static str,
    trace: Option<&Backtrace>,
    crossings: &[Crossing],
    note_trace: bool,
    escape: bool,
) -> String {
    // The head - the message, then where it was raised or that no `throw` of
    // this program did ([ADR-280](../../../docs/specification/adr/adr-280.md)
    // D3) - is written in `runtime/error.nika`.
    let mut out = String::from(long_head(&shown(error, escape), origin));
    crossed_lines(&mut out, crossings);
    trace_part(&mut out, trace, crossings, note_trace);
    out
}

/// **Where the error crossed a task's boundary** (ADR-async-v7 D23, Part I
/// 7.1): a `started` and an `arrived` line per crossing, under the `raised`
/// one, the innermost first.
fn crossed_lines(out: &mut String, crossings: &[Crossing]) {
    for crossing in crossings {
        out.push_str(&format!("\n  started at {}", crossing.started));
        if let Some(arrived) = crossing.arrived {
            out.push_str(&format!("\n  arrived at {arrived}"));
        }
    }
}

/// **The trace, or the note that there is none.** Under `NIKAIA_TRACE` an
/// error that crossed a task's boundary shows the task's trace, then per
/// crossing a line `── started at <site> ──` and the trace of the code that
/// waited for it (ADR-async-v7 D23).
fn trace_part(
    out: &mut String,
    trace: Option<&Backtrace>,
    crossings: &[Crossing],
    note_trace: bool,
) {
    let captured = trace.filter(|t| t.status() == BacktraceStatus::Captured);
    if let Some(t) = captured {
        out.push_str(&format!("\n{t}"));
        for crossing in crossings {
            out.push_str(&format!("\n── started at {} ──", crossing.started));
            if let Some(waited) = &crossing.trace
                && waited.status() == BacktraceStatus::Captured
            {
                out.push_str(&format!("\n{waited}"));
            }
        }
    }
    // The note that there is none (ADR-292 D8), in `runtime/error.nika`.
    out.push_str(&trace_note(captured.is_some(), note_trace));
}

impl<E: fmt::Display> fmt::Display for Thrown<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

/// **What an uncaught failure prints**, which is where the list is read most
/// ([ADR-292](../../../docs/specification/adr/adr-292.md) D8).
///
/// A `main` that hands back an `Err` is printed by the language below through
/// `Debug`, so this is the operator's view of a program that stopped — and a
/// short form there would be the one place the failures that joined are
/// dropped on the floor. It is the long form, with them under it.
impl<E: fmt::Display> fmt::Debug for Thrown<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.long(true, true))
    }
}

/// **Into the box, the envelope goes with it**
/// ([ADR-280](../../../docs/specification/adr/adr-280.md) D28): a `?` from a
/// typed channel into the boxed one converts the `Thrown` into a [`Raised`]
/// with the same site, trace and list, so `error.full()` names the `throw` the
/// callee wrote and what joins it later is kept.
///
/// This is why `Thrown` is not an `Error` itself: were it one, the language
/// below's own `From<E: Error> for Box<dyn Error>` would take this `?` and put
/// the envelope in the box as an opaque value, where nothing can reach its
/// site without knowing `E`. A typed channel is never a `dyn Error` anywhere
/// else, so nothing is lost by the missing impl.
impl<E: Error + 'static> From<Thrown<E>> for Box<dyn Error> {
    fn from(thrown: Thrown<E>) -> Box<dyn Error> {
        Box::new(Raised {
            inner: Box::new(thrown.inner),
            tail: thrown.tail.map_into(Box::<dyn Error>::from),
        })
    }
}

/// What `throw` lowers to where the channel is **the error type** (D1).
///
/// No `Box` and no `'static`, which is the half a typed channel buys: an error
/// carrying a view of the caller's buffer — `ConfigError::NotFound(path)`,
/// Part I 7.1's own example — has a lifetime, and boxing it into a
/// `Box<dyn Error>` asks it to outlive the program (`E0521`).
///
/// **Inlined, with the trace machinery out of line**
/// ([ADR-failure-return-1](../../../docs/specification/adr/adr-failure-return-1.md)
/// D1): inlined whole, that machinery gave every call of a failing function,
/// failing or not, two pushes and a 168-byte frame. What is left here is the
/// error itself and one word beside it, which a parser that fails to try its
/// next alternative pays per failure.
#[inline]
pub fn throwing<E>(error: E, origin: Origin) -> Thrown<E> {
    Thrown {
        inner: error,
        tail: Tail::raised(origin),
    }
}

/// **A library's error, put in an envelope** — [ADR-292](../../../docs/specification/adr/adr-292.md)
/// D1 read against [ADR-280](../../../docs/specification/adr/adr-280.md) D13.
///
/// That record said a library's error travels **bare**, because there is no
/// `throw` in this program to have a site. That holds for the site and not for
/// the list: an `overlap` that combines failures is the language doing
/// something, so there is something to attach even where nothing was raised
/// here. Since [ADR-280](../../../docs/specification/adr/adr-280.md) D13 every
/// channel that is one library error is the envelope, and this is what a `?`
/// from a `std` call, which hands the error bare, converts through.
///
/// The site stays absent, which [`Full`] already has words for.
impl<E> From<E> for Thrown<E> {
    #[inline]
    fn from(error: E) -> Thrown<E> {
        Thrown {
            inner: error,
            tail: Tail::site(&BELOW_SITE),
        }
    }
}

/// What the origin says for an error no `throw` of this program raised.
/// `long_head` in `runtime/error.nika` reads it and writes the below-Nikaia
/// sentence for it ([ADR-280](../../../docs/specification/adr/adr-280.md)
/// D3); it stays here because the runtime has no file-level constant to hand
/// an envelope (a top-level `let` is not an item, adr-database-v2).
const BELOW_SITE: &str = "(below Nikaia)";

/// **What a joining block does with the failures after the first**
/// ([ADR-292](../../../docs/specification/adr/adr-292.md) D9).
///
/// The first failure in written order is the block's
/// ([ADR-292](../../../docs/specification/adr/adr-292.md) D5) and every later
/// one joins its list, in written order. One trait so that
/// a group's end ([`crate::task::group`]) needs to know only that the channel
/// can take one, whichever of the envelopes it is.
pub trait Joined {
    /// Put `later` in this error's list, after whatever is already there.
    fn joined_by(&mut self, later: Self);
}

impl<E> Joined for Thrown<E> {
    fn joined_by(&mut self, later: Thrown<E>) {
        self.tail.cold_mut().secondary.push(later);
    }
}

impl<E> Thrown<E> {
    /// **A later failure of another type** joins this one's list in the box:
    /// what a sum channel does when its later failure is of a member other
    /// than the first one's (ADR-292 D8, ADR-346 D7), so nothing is lost.
    pub fn joined_by_other<W: fmt::Display + Send + Sync + 'static>(&mut self, later: Thrown<W>) {
        self.tail.cold_mut().others.push(Box::new(later));
    }

    /// The failures of another type that joined this one, in the order they
    /// joined.
    pub fn others(&self) -> &[Box<dyn JoinedLater>] {
        self.tail.others()
    }
}

/// **The emitter's way to [`Thrown::joined_by_other`]** for a member whose
/// `Send` it cannot see (ADR-async-v7 D21, #2997): `(&&Later::new(first,
/// later)).join()` with [`LaterSend`] and [`LaterNot`] in scope joins a `Send`
/// failure as itself, and any other as its long form, written where it
/// joins. Either way every unread failure of a group is kept.
pub struct Later<'a, E, W>(std::cell::RefCell<Option<(&'a mut Thrown<E>, Thrown<W>)>>);

impl<'a, E, W> Later<'a, E, W> {
    pub fn new(first: &'a mut Thrown<E>, later: Thrown<W>) -> Self {
        Later(std::cell::RefCell::new(Some((first, later))))
    }
}

/// The [`Later`] of a failure that can cross threads: it joins as itself.
pub trait LaterSend {
    fn join(&self);
}

impl<E, W: fmt::Display + Send + Sync + 'static> LaterSend for &Later<'_, E, W> {
    fn join(&self) {
        if let Some((first, later)) = self.0.take() {
            first.joined_by_other(later);
        }
    }
}

/// The [`Later`] of any other failure: it joins as its long form.
pub trait LaterNot {
    fn join(&self);
}

impl<E, W: fmt::Display> LaterNot for Later<'_, E, W> {
    fn join(&self) {
        if let Some((first, later)) = self.0.take() {
            let written = Written {
                plain: later.long(false, false),
                escaped: later.long(false, true),
            };
            first.tail.cold_mut().others.push(Box::new(written));
        }
    }
}

/// **A joined failure of another type than the one it is reopened as**
/// (#3001), kept as its long form, as [`Raised::long`] writes it. The box
/// itself, since [`Full`] is the box's.
#[allow(clippy::borrowed_box)]
fn written_of(later: &Box<dyn Error>) -> Written {
    let long = |escape: bool| match later.downcast_ref::<Raised>() {
        Some(raised) => raised.long(false, escape),
        None if escape => crate::text::escape_control(&String::from(later.full()))
            .as_str()
            .to_owned(),
        None => String::from(later.full()),
    };
    Written {
        plain: long(false),
        escaped: long(true),
    }
}

/// A later failure of a type that cannot cross threads, kept as its long
/// form as it was where it joined.
struct Written {
    plain: String,
    escaped: String,
}

impl JoinedLater for Written {
    fn long_form_in(&self, escape: bool) -> String {
        if escape {
            self.escaped.clone()
        } else {
            self.plain.clone()
        }
    }

    fn arrive_at(&mut self, _site: Origin) {}
}

/// **A failure of another type in a sum's list**: its long form, with its own
/// site and what joined it. `Send` and `Sync` so that the envelope still
/// crosses threads where its error does.
pub trait JoinedLater: Send + Sync {
    /// The long form, without the note about a missing trace, its texts
    /// escaped where it is printed uncaught (ADR-398 D3).
    fn long_form_in(&self, escape: bool) -> String;
    /// Its crossings not arrived yet arrived at `site` (ADR-async-v7 D23).
    fn arrive_at(&mut self, site: Origin);
}

impl<W: fmt::Display + Send + Sync> JoinedLater for Thrown<W> {
    fn long_form_in(&self, escape: bool) -> String {
        self.long(false, escape)
    }

    fn arrive_at(&mut self, site: Origin) {
        Crossed::arrived_at(self, site);
    }
}

/// **An error that crosses a task's boundary records where**
/// ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D23, Part I
/// 7.1): where the task was started, as the failure leaves it, and where the
/// failure arrived, as the code that waited for it receives it. One trait so
/// that the emitter's two calls, [`started`] and [`arrived`], need to know
/// only that the channel can take them, whichever channel it is; a channel
/// with no envelope (a crash, a full block) takes them and keeps nothing.
pub trait Crossed {
    /// A crossing started at `site`, its arrival not known yet.
    fn started_at(&mut self, site: Origin);
    /// Every crossing not arrived yet arrived at `site`, in this error and in
    /// each that joined it, which carries its own.
    fn arrived_at(&mut self, site: Origin);
}

/// **The failure leaves a task started at `site`** (D23): what the emitter
/// writes around a task's body. Nothing on the success path but the branch
/// the `Result` already has.
#[inline]
pub fn started<T, E: Crossed>(result: Result<T, E>, site: Origin) -> Result<T, E> {
    match result {
        Ok(value) => Ok(value),
        Err(error) => Err(started_cold(error, site)),
    }
}

#[cold]
#[inline(never)]
fn started_cold<E: Crossed>(mut error: E, site: Origin) -> E {
    error.started_at(site);
    error
}

/// [`started`] around a task's body that is a future: a detached task's.
pub async fn started_paused<T, E: Crossed>(
    body: impl std::future::Future<Output = Result<T, E>>,
    site: Origin,
) -> Result<T, E> {
    started(body.await, site)
}

/// **The failure of a task arrived where it was waited for** (D23): what the
/// emitter writes around a wait point, a handle's `join` and a group's end.
#[inline]
pub fn arrived<T, E: Crossed>(result: Result<T, E>, site: Origin) -> Result<T, E> {
    match result {
        Ok(value) => Ok(value),
        Err(error) => Err(arrived_cold(error, site)),
    }
}

#[cold]
#[inline(never)]
fn arrived_cold<E: Crossed>(mut error: E, site: Origin) -> E {
    error.arrived_at(site);
    error
}

impl<E> Crossed for Thrown<E> {
    fn started_at(&mut self, site: Origin) {
        self.tail.start(site);
    }

    fn arrived_at(&mut self, site: Origin) {
        self.tail.arrive(site);
        for later in self.tail.secondary_mut() {
            later.arrived_at(site);
        }
        for later in self.tail.others_mut() {
            later.arrive_at(site);
        }
    }
}

/// The box crosses through a downcast, as it joins: what this program raised
/// into it is a [`Raised`]; an error from below Nikaia has no envelope to
/// record in, and keeps nothing.
///
/// **A sum in the box crosses as its member** (#5912), whose envelope holds
/// the site: the sum itself is no [`Raised`].
impl Crossed for Box<dyn Error> {
    fn started_at(&mut self, site: Origin) {
        enveloped(self);
        if let Some(raised) = self.downcast_mut::<Raised>() {
            raised.tail.start(site);
        }
    }

    fn arrived_at(&mut self, site: Origin) {
        // A read of a waiter cancelled because what it waited for failed
        // arrives as that failure, `task::Abandoned` (ADR-async-v7 D41).
        let why = self
            .downcast_ref::<crate::task::Crashed>()
            .and_then(crate::task::Crashed::abandoned_by)
            .cloned();
        if let Some(why) = why {
            *self = Box::new(why);
        }
        if let Some(raised) = self.downcast_mut::<Raised>() {
            raised.tail.arrive(site);
            for later in raised.tail.secondary_mut() {
                later.arrived_at(site);
            }
            for later in raised.tail.others_mut() {
                later.arrive_at(site);
            }
        }
    }
}

/// **The boxed channel joins through a downcast**: what is inside it is a
/// [`Raised`] wherever this program raised it into the box. An error that
/// arrived without one - from below Nikaia, or in a callee's typed channel that
/// a `?` put in the box - is put in one here, with no site, so what joins it is
/// kept ([ADR-297](../../../docs/specification/adr/adr-297.md) D4: a cleanup
/// that fails while such an error is leaving joins it rather than vanishing).
impl Joined for Box<dyn Error> {
    fn joined_by(&mut self, later: Box<dyn Error>) {
        enveloped(self);
        if !self.is::<Raised>() {
            let bare = std::mem::replace(self, Box::from(""));
            *self = Box::new(Raised {
                inner: bare,
                tail: Tail::site(&BELOW_SITE),
            });
        }
        if let Some(raised) = self.downcast_mut::<Raised>() {
            raised.tail.cold_mut().secondary.push(later);
        }
    }
}

/// `error.full()` on whatever a `catch` bound.
///
/// A `catch` binds the failure channel's type, which is a box. An error that
/// came through `raise` can say where it was raised; one that came from a
/// library below can only say what it is, and says so rather than pretending.
///
/// It answers a block's text (#490), the `String` of a program.
pub trait Full {
    fn full(&self) -> crate::block::Text;
}

impl Full for Box<dyn Error> {
    fn full(&self) -> crate::block::Text {
        match self.downcast_ref::<Raised>() {
            Some(raised) => raised.full(),
            // A sum has the site in its member's envelope.
            None => sum_probes()
                .into_iter()
                .find_map(|probe| (probe.full)(&**self))
                .unwrap_or_else(|| long_head(&self.to_string(), BELOW_SITE)),
        }
    }
}

/// The long form for a **library's** error type, where one is the channel (D2).
///
/// It has no envelope, because there is no `throw` in this program to have a
/// site — so `full()` says so, in the words the boxed channel has always used
/// for an error that came from below. What it carries instead is **what** the
/// failure was about, which is in the message.
///
/// **Named types and not a blanket impl**: `Box<dyn Error>` does not implement
/// `Error`, so the language below cannot be told that an `impl<E: Error>` would
/// not overlap the one above. One line per library error type that can be a
/// channel: the library's own and the runtime's task
/// ends (`task::OverBudget`, `task::TimedOut`, `task::Crashed`, #2780;
/// `task::Abandoned`, ADR-async-v7 D41).
impl Full for crate::io::IoError {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::lock::Overtaken {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::process::Exit {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::supervisor::Escalated {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::cleanup::Failure {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::io::LineTooLong {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::regex::Error {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::grammar::ParseError {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::task::OverBudget {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::task::TimedOut {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::task::AllFailed {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::task::Abandoned {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

impl Full for crate::task::Crashed {
    fn full(&self) -> crate::block::Text {
        long_head(&self.to_string(), BELOW_SITE)
    }
}

/// **A generated error sum, opened** (#1372): the member it holds, as the
/// error the program threw. A box holding the sum is asked through it, since
/// the box cannot name the sum's type; `main` registers each sum with [`sum`].
pub trait Members {
    /// The member, read in place.
    fn member(&self) -> &(dyn Error + 'static);
    /// The member, taken out.
    fn into_member(self: Box<Self>) -> Box<dyn Error>;
}

type MemberProbe = for<'a> fn(&'a (dyn Error + 'static)) -> Option<&'a (dyn Error + 'static)>;
type FullProbe = fn(&(dyn Error + 'static)) -> Option<crate::block::Text>;
type IntoMemberProbe = fn(Box<dyn Error>) -> Result<Box<dyn Error>, Box<dyn Error>>;

/// One registered sum's three questions: its member read and taken out, and
/// the long form its member's envelope gives (#5912).
#[derive(Clone, Copy)]
struct SumProbe {
    member: MemberProbe,
    into_member: IntoMemberProbe,
    full: FullProbe,
}

/// The program's error sums, for a box that holds one: `main` registers each
/// before its first statement.
static SUMS: crate::rt::sync::Mutex<Vec<SumProbe>> = crate::rt::sync::Mutex::new(Vec::new());

/// **Register a program's error sum** (#1372) so that [`holds`] and
/// [`opened`] see its members through a box.
pub fn sum<T: Members + Error + Full + 'static>() {
    SUMS.lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(probe::<T>());
}

fn probe<T: Members + Error + Full + 'static>() -> SumProbe {
    SumProbe {
        member: |error| error.downcast_ref::<T>().map(Members::member),
        into_member: |error| error.downcast::<T>().map(Members::into_member),
        full: |error| error.downcast_ref::<T>().map(Full::full),
    }
}

/// The registered sums, after `std`'s own: the sums its Nikaia steps throw,
/// which no program's `main` registers (#3828): `io::bytes(within:)`'s step
/// throws `io::IoError` or `task::TimedOut` in one.
/// `tests/compiler/tests/std_sums_are_named_in_the_ledger.nika` turns red on a
/// sum of `std`'s this list lacks (#4313).
fn sum_probes() -> Vec<SumProbe> {
    let mut probes = vec![probe::<
        crate::runtime::__NikaiaThrows_io_IoError__task_TimedOut,
    >()];
    probes.extend(
        SUMS.lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .copied(),
    );
    probes
}

/// The member of the registered sum `error` is, if it is one.
fn member_of<'a>(error: &'a (dyn Error + 'static)) -> Option<&'a (dyn Error + 'static)> {
    sum_probes()
        .into_iter()
        .find_map(|probe| (probe.member)(error))
}

/// A registered sum in the box, replaced by its member in the envelope it was
/// raised in; any other error stays as it is.
pub(crate) fn enveloped(error: &mut Box<dyn Error>) {
    if error.is::<Raised>() {
        return;
    }
    let held = std::mem::replace(error, Box::new(std::fmt::Error));
    *error = member_into(held).unwrap_or_else(|whole| whole);
}

/// The member of the registered sum in the box, or the box as it is.
pub(crate) fn member_into(error: Box<dyn Error>) -> Result<Box<dyn Error>, Box<dyn Error>> {
    let mut error = error;
    for probe in sum_probes() {
        match (probe.into_member)(error) {
            Ok(member) => return Ok(member),
            Err(back) => error = back,
        }
    }
    Err(error)
}

/// **Whether the box a `join` hands on holds an `E`**
/// ([ADR-346](../../docs/specification/adr/adr-346.md) D5): as itself, or
/// raised into the box from its envelope, or as the member of a sum the box
/// holds (#1372).
pub fn holds<E: Error + 'static>(error: &(dyn Error + 'static)) -> bool {
    error.is::<E>()
        || error
            .downcast_ref::<Raised>()
            .is_some_and(|raised| holds::<E>(raised.inner()))
        || match error.downcast_ref::<crate::task::Late>() {
            Some(crate::task::Late::Crashed(e)) => (e as &dyn Error).is::<E>(),
            Some(crate::task::Late::TimedOut(e)) => (e as &dyn Error).is::<E>(),
            None => false,
        }
        || error
            .downcast_ref::<crate::task::Crashed>()
            .and_then(crate::task::Crashed::abandoned_by)
            .is_some_and(|why| (why as &dyn Error).is::<E>())
        || read_failed_holds::<E>(error)
        || member_of(error).is_some_and(holds::<E>)
}

/// Whether `error` is a timed read's failure ([`crate::io::ReadFailed`]),
/// or a failed step of `io::byte_lines()` ([`crate::io::LineFailed`],
/// [`crate::io::TimedLineFailed`], ADR-byte-lines-v1 D3), carrying an `E`.
fn read_failed_holds<E: Error + 'static>(error: &(dyn Error + 'static)) -> bool {
    use crate::io::{LineFailed, ReadFailed, TimedLineFailed};
    let inner: &(dyn Error + 'static) = if let Some(failed) = error.downcast_ref::<ReadFailed>() {
        match failed {
            ReadFailed::Io(e) => e,
            ReadFailed::TimedOut(e) => e,
        }
    } else if let Some(failed) = error.downcast_ref::<LineFailed>() {
        match failed {
            LineFailed::Io(e) => e,
            LineFailed::TooLong(e) => e,
        }
    } else if let Some(failed) = error.downcast_ref::<TimedLineFailed>() {
        match failed {
            TimedLineFailed::Io(e) => e,
            TimedLineFailed::TimedOut(e) => e,
            TimedLineFailed::TooLong(e) => e,
        }
    } else {
        return false;
    };
    inner.is::<E>()
}

/// A timed read's failure or a failed step of `io::byte_lines()`, as the
/// error it carries; any other error back.
fn read_failed_opened(error: Box<dyn Error>) -> Result<Box<dyn Error>, Box<dyn Error>> {
    use crate::io::{LineFailed, ReadFailed, TimedLineFailed};
    let error = match error.downcast::<ReadFailed>() {
        Ok(failed) => {
            return Ok(match *failed {
                ReadFailed::Io(e) => Box::new(e),
                ReadFailed::TimedOut(e) => Box::new(e),
            });
        }
        Err(error) => error,
    };
    let error = match error.downcast::<LineFailed>() {
        Ok(failed) => {
            return Ok(match *failed {
                LineFailed::Io(e) => Box::new(e),
                LineFailed::TooLong(e) => Box::new(e),
            });
        }
        Err(error) => error,
    };
    match error.downcast::<TimedLineFailed>() {
        Ok(failed) => Ok(match *failed {
            TimedLineFailed::Io(e) => Box::new(e),
            TimedLineFailed::TimedOut(e) => Box::new(e),
            TimedLineFailed::TooLong(e) => Box::new(e),
        }),
        Err(error) => Err(error),
    }
}

/// **The `E` out of that box**; the emitter asks [`holds`] first. Each layer
/// [`holds`] looks through is opened in turn: the envelope, a late task's
/// error, a socket read's failure and a sum (#1372).
pub fn opened<E: Error + 'static>(error: Box<dyn Error>) -> E {
    let mut error = error;
    loop {
        error = match error.downcast::<E>() {
            Ok(found) => return *found,
            Err(error) => error,
        };
        error = match error.downcast::<Raised>() {
            Ok(raised) => {
                error = raised.inner;
                continue;
            }
            Err(error) => error,
        };
        error = match error.downcast::<crate::task::Late>() {
            Ok(late) => {
                error = match *late {
                    crate::task::Late::Crashed(e) => Box::new(e),
                    crate::task::Late::TimedOut(e) => Box::new(e),
                };
                continue;
            }
            Err(error) => error,
        };
        error = match read_failed_opened(error) {
            Ok(inner) => {
                error = inner;
                continue;
            }
            Err(error) => error,
        };
        error = match member_into(error) {
            Ok(member) => member,
            Err(_) => unreachable!("the emitter asked `holds` first"),
        };
    }
}

/// **What crosses a thread with an error from the box** (ADR-async-v7 D23,
/// #2803): where it was raised, its trace, and where it crossed the boundary
/// of a task so far - every part of its envelope that can be sent. The
/// failures that joined it are not `Send` and stay behind.
pub(crate) struct CarriedSite {
    origin: &'static str,
    trace: Option<Backtrace>,
    crossings: Vec<Crossing>,
}

impl std::fmt::Debug for CarriedSite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CarriedSite")
            .field("origin", &self.origin)
            .field("crossings", &self.crossings.len())
            .finish()
    }
}

/// The [`CarriedSite`] of the error in the box, if it went in with one: taken out
/// of the envelope, which the crossing drops.
pub(crate) fn raised_site(error: &mut (dyn Error + 'static)) -> Option<CarriedSite> {
    let raised = error.downcast_mut::<Raised>()?;
    let origin = raised.tail.origin();
    let (trace, crossings) = match raised.tail.word.boxed_mut() {
        Some(cold) => (cold.trace.take(), std::mem::take(&mut cold.crossings)),
        None => (None, Vec::new()),
    };
    Some(CarriedSite {
        origin,
        trace,
        crossings,
    })
}

/// The box again with the [`CarriedSite`] it carried, after a thread crossing that
/// carried the error apart from its envelope: raised where it was, with the
/// crossings it made so far, so that the join records its arrival (D23).
pub(crate) fn raised_at(inner: Box<dyn Error>, site: CarriedSite) -> Box<dyn Error> {
    Box::new(Raised {
        inner,
        tail: Tail::cold(Cold {
            origin: site.origin,
            trace: site.trace,
            secondary: Vec::new(),
            others: Vec::new(),
            crossings: site.crossings,
        }),
    })
}

/// **[`opened`] in its envelope, keeping where it was raised**: what passes a
/// `catch` into a typed channel is the error the program threw, with its site.
pub fn reopened<E: Error + 'static>(error: Box<dyn Error>) -> Thrown<E> {
    match error.downcast::<Raised>() {
        Ok(raised) => {
            let Raised { inner, mut tail } = *raised;
            // **And what joined it comes along** (ADR-292 D8, #3001): a
            // handler that passes the error on with `throw error` passes
            // what came with it. A joined failure of this type is reopened
            // as one; any other is kept as its long form.
            let origin = tail.origin();
            let cold = tail.cold_mut();
            let mut secondary: Vec<Thrown<E>> = Vec::new();
            let mut others: Vec<Box<dyn JoinedLater>> = Vec::new();
            for later in std::mem::take(&mut cold.secondary) {
                match holds::<E>(&*later) {
                    true => secondary.push(reopened::<E>(later)),
                    false => others.push(Box::new(written_of(&later))),
                }
            }
            others.append(&mut cold.others);
            Thrown {
                inner: opened::<E>(inner),
                tail: Tail::cold(Cold {
                    origin,
                    trace: cold.trace.take(),
                    secondary,
                    others,
                    crossings: std::mem::take(&mut cold.crossings),
                }),
            }
        }
        // A sum's member comes out in its envelope (#2998): a group's error
        // is the sum of what its members throw.
        Err(error) => match member_into(error) {
            Ok(member) => reopened::<E>(member),
            Err(error) => Thrown::from(opened::<E>(error)),
        },
    }
}

/// `value` as a `B`, where that is the type it has; itself back otherwise.
/// It moves through the stack, so nothing is allocated.
fn moved<A: 'static, B: 'static>(value: A) -> Result<B, A> {
    let mut slot = Some(value);
    let here: &mut dyn std::any::Any = &mut slot;
    if let Some(found) = here.downcast_mut::<Option<B>>()
        && let Some(value) = found.take()
    {
        return Ok(value);
    }
    match slot {
        Some(value) => Err(value),
        None => unreachable!("the value is taken only where it is handed back"),
    }
}

/// **What the code a function is handed can fail with** (ADR-351 D8, #6300):
/// the caller's set, which the function knows as a type parameter alone. The
/// envelope of one error, the sum the compiler writes for several
/// (`write_error_sums`), and the box where nobody can name the set.
///
/// A member is looked at, taken out and put in by its type, in place.
pub trait Held: fmt::Display + fmt::Debug + Sized + 'static {
    /// The error itself, read in place.
    fn error(&self) -> &(dyn Error + 'static);
    /// Whether it is an `M`.
    fn holds<M: Error + 'static>(&self) -> bool;
    /// The `M` it is, in its envelope; itself back where it is another.
    fn taken<M: Error + 'static>(self) -> Result<Thrown<M>, Self>;
    /// An `M` as one of its members; the `M` back where it has none.
    fn put<M: Error + 'static>(thrown: Thrown<M>) -> Result<Self, Thrown<M>>;
    /// What a box holds as one of its members; the box back where it has none.
    fn unboxed(error: Box<dyn Error>) -> Result<Self, Box<dyn Error>>;
    /// The same error in another set, which has every member of this one.
    fn passed<S: Held>(self) -> S;
    /// The error in the box, for a place that has no name for the set.
    fn boxed(self) -> Box<dyn Error>;
}

#[cold]
fn outside_its_set() -> ! {
    unreachable!("an error outside the set of the code that was handed (ADR-351)")
}

impl<E: Error + 'static> Held for Thrown<E> {
    fn error(&self) -> &(dyn Error + 'static) {
        &self.inner
    }
    fn holds<M: Error + 'static>(&self) -> bool {
        std::any::TypeId::of::<M>() == std::any::TypeId::of::<E>()
    }
    fn taken<M: Error + 'static>(self) -> Result<Thrown<M>, Self> {
        moved(self)
    }
    fn put<M: Error + 'static>(thrown: Thrown<M>) -> Result<Self, Thrown<M>> {
        moved(thrown)
    }
    fn unboxed(error: Box<dyn Error>) -> Result<Self, Box<dyn Error>> {
        if holds::<E>(&*error) {
            return Ok(reopened(error));
        }
        Err(error)
    }
    fn passed<S: Held>(self) -> S {
        S::put(self).unwrap_or_else(|_| outside_its_set())
    }
    fn boxed(self) -> Box<dyn Error> {
        self.into()
    }
}

/// `Held` and [`Members`] for a sum the compiler writes, by its variants.
#[macro_export]
#[doc(hidden)]
macro_rules! __nikaia_held_sum {
    ($sum:ident { $($variant:ident: $held:ty,)+ }) => {
        impl $crate::error::Held for $sum {
            fn error(&self) -> &(dyn ::std::error::Error + 'static) {
                match self {
                    $($sum::$variant(e) => $crate::error::Held::error(e),)+
                }
            }
            fn holds<M: ::std::error::Error + 'static>(&self) -> bool {
                match self {
                    $($sum::$variant(e) => $crate::error::Held::holds::<M>(e),)+
                }
            }
            fn taken<M: ::std::error::Error + 'static>(
                self,
            ) -> ::std::result::Result<$crate::error::Thrown<M>, Self> {
                match self {
                    $($sum::$variant(e) => $crate::error::Held::taken::<M>(e).map_err($sum::$variant),)+
                }
            }
            fn put<M: ::std::error::Error + 'static>(
                thrown: $crate::error::Thrown<M>,
            ) -> ::std::result::Result<Self, $crate::error::Thrown<M>> {
                $(let thrown = match <$held as $crate::error::Held>::put(thrown) {
                    Ok(e) => return Ok($sum::$variant(e)),
                    Err(other) => other,
                };)+
                Err(thrown)
            }
            fn unboxed(
                error: ::std::boxed::Box<dyn ::std::error::Error>,
            ) -> ::std::result::Result<Self, ::std::boxed::Box<dyn ::std::error::Error>> {
                $(let error = match <$held as $crate::error::Held>::unboxed(error) {
                    Ok(e) => return Ok($sum::$variant(e)),
                    Err(other) => other,
                };)+
                Err(error)
            }
            fn passed<S: $crate::error::Held>(self) -> S {
                match self {
                    $($sum::$variant(e) => $crate::error::Held::passed(e),)+
                }
            }
            fn boxed(self) -> ::std::boxed::Box<dyn ::std::error::Error> {
                match self {
                    $($sum::$variant(e) => $crate::error::Held::boxed(e),)+
                }
            }
        }
        impl $crate::error::Members for $sum {
            fn member(&self) -> &(dyn ::std::error::Error + 'static) {
                $crate::error::Held::error(self)
            }
            fn into_member(
                self: ::std::boxed::Box<Self>,
            ) -> ::std::boxed::Box<dyn ::std::error::Error> {
                $crate::error::Held::boxed(*self)
            }
        }
    };
}

impl Held for Box<dyn Error> {
    fn error(&self) -> &(dyn Error + 'static) {
        &**self
    }
    fn holds<M: Error + 'static>(&self) -> bool {
        holds::<M>(&**self)
    }
    fn taken<M: Error + 'static>(self) -> Result<Thrown<M>, Self> {
        if holds::<M>(&*self) {
            return Ok(reopened(self));
        }
        Err(self)
    }
    fn put<M: Error + 'static>(thrown: Thrown<M>) -> Result<Self, Thrown<M>> {
        Ok(thrown.into())
    }
    fn unboxed(error: Box<dyn Error>) -> Result<Self, Box<dyn Error>> {
        Ok(error)
    }
    fn passed<S: Held>(self) -> S {
        S::unboxed(self).unwrap_or_else(|_| outside_its_set())
    }
    fn boxed(self) -> Box<dyn Error> {
        self
    }
}

/// Whether the caught `error` is an `M`: what an arm of a `match error` asks.
pub fn holds_in<M: Error + 'static, S: Held>(error: &S) -> bool {
    error.holds::<M>()
}

/// The `M` that [`holds_in`] found, in its envelope.
pub fn taken<M: Error + 'static, S: Held>(error: S) -> Thrown<M> {
    error.taken().unwrap_or_else(|_| outside_its_set())
}

/// The error in the box, for a channel that has no name for the set.
pub fn boxed<S: Held>(error: S) -> Box<dyn Error> {
    error.boxed()
}

/// The error of code that is handed on, in the set of the call it goes to.
pub fn passed<S: Held, T: Held>(error: S) -> T {
    match moved(error) {
        Ok(same) => same,
        Err(error) => error.passed(),
    }
}

/// **The failure channel of a function that hands on what its code fails
/// with** (#6300): `S` in a type of `std`, so that a `?` puts into it both
/// the code's own failure, an `S`, and an error the function names itself.
/// The call takes the `S` out again with [`Entering::held`].
pub struct Entering<S>(S);

impl<S> Entering<S> {
    pub fn held(self) -> S {
        self.0
    }
}

/// An error a `?` or a `throw` can put into an [`Entering`].
pub trait Enters {
    fn enter<S: Held>(self) -> S;
}

impl<T: Held> Enters for T {
    fn enter<S: Held>(self) -> S {
        passed(self)
    }
}

impl<S: Held, E: Enters> From<E> for Entering<S> {
    fn from(error: E) -> Entering<S> {
        Entering(error.enter())
    }
}

/// A library's error arrives bare, and enters in an envelope (ADR-280 D13).
macro_rules! enters_bare {
    ($($error:ty),* $(,)?) => {
        $(impl Enters for $error {
            fn enter<S: Held>(self) -> S {
                Thrown::from(self).passed()
            }
        })*
    };
}

enters_bare!(
    crate::io::IoError,
    crate::io::LineTooLong,
    crate::process::Exit,
    crate::task::TimedOut,
);

impl Enters for crate::io::ReadFailed {
    fn enter<S: Held>(self) -> S {
        match self {
            crate::io::ReadFailed::Io(error) => error.enter(),
            crate::io::ReadFailed::TimedOut(error) => error.enter(),
        }
    }
}
