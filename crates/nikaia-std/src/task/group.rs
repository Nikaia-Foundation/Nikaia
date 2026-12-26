//! **The group runtime** ([ADR-async-v7](../../../../docs/specification/adr/adr-async-v7.md)
//! D1, D3, D9, D11, D12, D13, D14, D20, D21).
//!
//! Every task is started in a group and ends before the group does (D1). A
//! group counts its tasks in start order, which is the written order, hands
//! each task's end to its receiver (D3), and keeps every failure nobody read
//! until its own end, where the first in start order is thrown and the others
//! join it, in that order (D21). The forms of async-v7 (`async { }`,
//! `async(handle)`, `async(deferred)`) are lowered onto this runtime, through
//! the entry points below.
//!
//! **The receiver of a task's end** is its [`ChildHandle`] where it has one,
//! and the group otherwise: a task started without a handle, or one whose
//! handle was dropped neither joined nor cancelled (D11), hands its failure to
//! the group as an unread one.

use super::{Abandoned, Crashed, OnTimeout, Outcome, TimedOut, caught, locked};

/// **How a task of a group ended** (D3): with a value, a failure, a crash, a
/// cancellation its handle asked for (D14), or a full memory block.
#[derive(Debug)]
pub enum Ended<T, E> {
    /// The task's value.
    Value(T),
    /// The task's body failed with this error.
    Failed(E),
    /// The task panicked; the group throws [`Crashed`] at its end as well
    /// (ADR-328 D8).
    Crashed(Crashed),
    /// The task was cancelled through its handle, or never ran because a task
    /// before it crashed. Not a failure (D22): it runs no fallback.
    Cancelled,
    /// **The task waited for a pending value whose failure an earlier mention
    /// received** (ADR-async-v7 D8), so it was cancelled where it waited. Not
    /// a failure of its own (D22); a read of it throws [`Abandoned`] (D41).
    Abandoned(Box<Abandoned>),
    /// **Reserved**: a full memory block ends as a [`Crashed`] that says so
    /// (`Crashed::over_budget`, ADR-327 D13), which a channel naming
    /// `task::OverBudget` takes as that, and which cancels no other task.
    OverBudget,
}

/// **What a group has seen of its tasks**: how many started, whether one
/// crashed and the place of the first that did, and the failures nobody
/// read, each with its place in start order.
pub(super) struct Group<E> {
    pub(super) started: usize,
    pub(super) crashed: bool,
    /// **The place of the first task that crashed** (ADR-async-v7 D47): its
    /// crash leads where the group ends, if nobody read it.
    pub(super) crash_at: Option<usize>,
    pub(super) failed: Vec<(usize, E)>,
}

impl<E> Group<E> {
    pub(super) fn new() -> Self {
        Group {
            started: 0,
            crashed: false,
            crash_at: None,
            failed: Vec::new(),
        }
    }

    /// The next task's place, or `None` where a crash cancelled it.
    pub(super) fn start(&mut self) -> Option<usize> {
        if self.crashed {
            return None;
        }
        self.started += 1;
        Some(self.started - 1)
    }

    /// What another group's record of one task adds to this one.
    pub(super) fn absorb(&mut self, mut own: Group<E>) {
        self.crashed |= own.crashed;
        self.crash_at = self.crash_at.or(own.crash_at);
        self.failed.append(&mut own.failed);
    }
}

impl<E: From<Crashed>> Group<E> {
    pub(super) fn crash(&mut self, at: usize, crash: Crashed) {
        // A cancelled waiter (D8) is no failure: nothing to keep.
        if crash.cancelled {
            return;
        }
        // A full block fails only its own task (ADR-async-v7 D19).
        if !crash.over_budget() {
            self.crashed_at(at);
        }
        self.failed.push((at, E::from(crash)));
    }
}

impl<E> Group<E> {
    /// The task at `at` crashed: the tasks after it are cancelled, and the
    /// first crash is the one that leads (ADR-async-v7 D47).
    pub(super) fn crashed_at(&mut self, at: usize) {
        // The tasks that run in place are polled again: they stop (#3251).
        CRASHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.crashed = true;
        self.crash_at = self.crash_at.or(Some(at));
    }

    /// **The failures nobody read, the group's crash first** (ADR-async-v7
    /// D21, D47): where a task's crash nobody took is among them, it leads
    /// whatever else failed, since which siblings had ended, failed or were
    /// cancelled by then follows the threads, not the program; the rest keep
    /// their start order.
    pub(super) fn unread(&mut self) -> (Option<E>, Vec<(usize, E)>) {
        let mut failed = std::mem::take(&mut self.failed);
        let crash = self
            .crash_at
            .and_then(|at| failed.iter().position(|(place, _)| *place == at))
            .map(|i| failed.remove(i).1);
        (crash, failed)
    }
}

/// **How a group ends** (D21): `value` where nothing failed; else an unread
/// crash (D47), or the first failure in start order, every later one joined
/// to it in that order.
pub(super) fn ended<T, E: crate::error::Joined>(
    value: T,
    (crash, mut failed): (Option<E>, Vec<(usize, E)>),
) -> Result<T, E> {
    failed.sort_by_key(|(at, _)| *at);
    let mut each = crash
        .into_iter()
        .chain(failed.into_iter().map(|(_, error)| error));
    match each.next() {
        None => Ok(value),
        Some(mut first) => {
            for later in each {
                first.joined_by(later);
            }
            Err(first)
        }
    }
}

/// **A group left by a failure** (D21): the failure, with the ones nobody read
/// joined to it in start order; where a task's crash nobody took is among
/// them, that crash leads and the failure joins it first (D47): a read that
/// failed because the crash cancelled its task, or one that failed before the
/// crash arrived, is a sibling's end, which the threads decide.
pub(super) fn left<E: crate::error::Joined>(
    first: E,
    (crash, mut failed): (Option<E>, Vec<(usize, E)>),
) -> E {
    failed.sort_by_key(|(at, _)| *at);
    let mut lead = match crash {
        Some(mut crash) => {
            crash.joined_by(first);
            crash
        }
        None => first,
    };
    for (_, later) in failed {
        lead.joined_by(later);
    }
    lead
}

/// One task of a group run where it starts: its crash or its error recorded
/// as unread, since a task started this way has no other receiver.
pub(super) fn ran<E: From<Crashed>, R: Outcome<E>>(
    seen: &mut Group<E>,
    at: usize,
    body: impl FnOnce() -> R,
) {
    let mut outcome = None;
    match caught(|| outcome = Some(body())) {
        Err(crash) => seen.crash(at, crash),
        Ok(()) => {
            if let Some(error) = outcome.and_then(Outcome::failed) {
                seen.failed.push((at, error));
            }
        }
    }
}

/// **A group as its tasks and handles see it**: where a task takes its place,
/// where its crash goes, and where a failure nobody reads waits for the end.
/// Each scope of `task.rs` that hands out [`ChildHandle`]s is one.
pub trait Receiver<E> {
    /// The next task's place in start order, or `None` where a crash
    /// cancelled it.
    fn place(&self) -> Option<usize>;
    /// A task panicked: the tasks not yet started are cancelled (ADR-328
    /// D8). The crash itself is the task's end, read where it arrives like
    /// any failure (ADR-async-v7 D22, D35); only one nobody reads is the
    /// group's at its end ([`Receiver::unread_crash`]).
    fn crashed(&self, at: usize);
    /// **Whether a task of the group crashed** (ADR-async-v7 D3, ADR-328
    /// D8): a crash cancels the siblings still running, each at its next
    /// pause, not only those not yet started.
    fn has_crashed(&self) -> bool {
        false
    }
    /// A crash nobody read, kept until the group's end (D21).
    fn unread_crash(&self, at: usize, crash: Crashed);
    /// A failure nobody read, kept until the group's end (D21).
    fn unread(&self, at: usize, error: E);
}

/// **Where a child task's end waits for its handle**: filled once, taken by
/// `join`, or handed to the group when the handle is gone.
struct Slot<T, E> {
    ended: Option<Ended<T, E>>,
    joiner: Option<std::task::Waker>,
    /// The handle was dropped neither joined nor cancelled: the end goes to
    /// the group (D11).
    unclaimed: bool,
    /// The handle asked for a cancel (D14); a pausing task stops at its next
    /// pause.
    cancel: bool,
    /// Its place in start order, for a task that waited for a place
    /// (ADR-async-v7 D37) and so took it after its handle was made.
    at: Option<usize>,
}

type Shared<T, E> = std::sync::Arc<crate::rt::sync::Mutex<Slot<T, E>>>;

fn empty_slot<T, E>() -> Shared<T, E> {
    std::sync::Arc::new(crate::rt::sync::Mutex::new(Slot {
        ended: None,
        joiner: None,
        unclaimed: false,
        cancel: false,
        at: None,
    }))
}

/// **A task's end, handed to its receiver**: the handle if it still wants it,
/// else the group, which keeps a failure as unread and drops the rest.
fn settle<T, E>(group: &dyn Receiver<E>, slot: &Shared<T, E>, at: usize, end: Ended<T, E>) {
    let mut held = locked(slot);
    if held.unclaimed {
        drop(held);
        match end {
            Ended::Failed(error) => group.unread(at, error),
            Ended::Crashed(crash) => group.unread_crash(at, crash),
            _ => {}
        }
        return;
    }
    held.ended = Some(end);
    if let Some(joiner) = held.joiner.take() {
        joiner.wake();
    }
}

/// **A task that never pauses, run where it starts** into its slot: its
/// place, or `None` where a crash before it cancelled it.
fn run_now<T, E>(
    group: &dyn Receiver<E>,
    slot: &Shared<T, E>,
    body: impl FnOnce() -> Result<T, E>,
) -> Option<usize> {
    let Some(at) = group.place() else {
        locked(slot).ended = Some(Ended::Cancelled);
        return None;
    };
    let mut outcome = None;
    // **The task's own block** (ADR-327 D5): its lists live there, and a
    // full one ends it alone (ADR-async-v7 D19).
    let block = crate::block::for_a_task();
    let entered = crate::block::enter(&block);
    let caught = caught(|| outcome = Some(body()));
    drop(entered);
    let end = match caught {
        Err(crash) if crash.cancelled => Ended::Abandoned(
            crash
                .abandoned
                .unwrap_or_else(|| Box::new(Abandoned::unknown())),
        ),
        Err(crash) => {
            // A full block fails only its own task (ADR-async-v7 D19).
            if !crash.over_budget() {
                group.crashed(at);
            }
            Ended::Crashed(crash)
        }
        Ok(()) => match outcome {
            Some(Ok(value)) => Ended::Value(value),
            Some(Err(error)) => Ended::Failed(error),
            None => unreachable!("a body that did not panic ended"),
        },
    };
    settle(group, slot, at, end);
    Some(at)
}

/// **A pausing task's slot, if the task is dropped before it ended** - the
/// group dropping every task after a crash (ADR-328 D8) - says so, so that a
/// `join` waiting on it is woken rather than left waiting.
struct Unended<T, E>(Shared<T, E>);

impl<T, E> Drop for Unended<T, E> {
    fn drop(&mut self) {
        let mut held = locked(&self.0);
        if held.ended.is_none() && !held.unclaimed {
            held.ended = Some(Ended::Cancelled);
            if let Some(joiner) = held.joiner.take() {
                joiner.wake();
            }
        }
    }
}

/// **A pausing task's body in its own block** (ADR-327 D5): the block is in
/// place while the body is made, polled and dropped, also where the group
/// drops the task before it ended, and is handed back after the body.
struct InBlock<F> {
    running: Option<std::pin::Pin<Box<F>>>,
    block: crate::block::Block,
}

impl<F: std::future::Future> InBlock<F> {
    fn new() -> InBlock<F> {
        InBlock {
            running: None,
            block: crate::block::for_a_task(),
        }
    }

    /// Make the body, in the block.
    fn made(&mut self, body: impl FnOnce() -> F) {
        let _block = crate::block::enter(&self.block);
        self.running = Some(Box::pin(body()));
    }

    /// Poll the body, in the block.
    fn poll(&mut self, cx: &mut std::task::Context<'_>) -> std::task::Poll<F::Output> {
        let _block = crate::block::enter(&self.block);
        self.running
            .as_mut()
            .expect("a task's body is made before it is polled")
            .as_mut()
            .poll(cx)
    }
}

impl<F> Drop for InBlock<F> {
    fn drop(&mut self) {
        if let Some(running) = self.running.take() {
            let _block = crate::block::enter(&self.block);
            drop(running);
        }
    }
}

/// **A task as a program that keeps a view of its tasks records it**
/// (ADR-tasks-view-v1 D2): its record made where it is made.
#[cfg(feature = "task-view")]
pub(super) fn viewed<F: std::future::Future>(
    task: F,
) -> impl std::future::Future<Output = F::Output> {
    crate::task_view::tracked(task)
}

/// Without the view, the task as it is.
#[cfg(not(feature = "task-view"))]
#[inline(always)]
pub(super) fn viewed<F>(task: F) -> F {
    task
}

/// **A pausing task of `async e` as its handle polls it** (D20, #1226): as
/// [`paused_task`], and a panic in its body is its crash, which the group sees
/// as well (ADR-328 D8), since no group's poll catches it.
async fn held_task<'g, T: 'g, E: 'g, F>(
    group: &'g dyn Receiver<E>,
    slot: Shared<T, E>,
    at: usize,
    body: impl FnOnce() -> F + 'g,
) where
    F: std::future::Future<Output = Result<T, E>> + 'g,
{
    let _unended = Unended(slot.clone());
    let mut body = Some(body);
    let mut running = InBlock::new();
    let outcome = std::future::poll_fn(|cx| {
        // A sibling's crash cancels it at this pause (ADR-async-v7 D3).
        if locked(&slot).cancel || group.has_crashed() {
            return std::task::Poll::Ready(Ok(None));
        }
        let mut polled = std::task::Poll::Pending;
        let crash = caught(|| {
            if let Some(body) = body.take() {
                running.made(body);
            }
            polled = running.poll(cx).map(Some);
        });
        match crash {
            Err(crash) => std::task::Poll::Ready(Err(crash)),
            Ok(()) => polled.map(Ok),
        }
    })
    .await;
    drop(running);
    let end = match outcome {
        Err(crash) if crash.cancelled => Ended::Abandoned(
            crash
                .abandoned
                .unwrap_or_else(|| Box::new(Abandoned::unknown())),
        ),
        Err(crash) => {
            // A full block fails only its own task (ADR-async-v7 D19).
            if !crash.over_budget() {
                group.crashed(at);
            }
            Ended::Crashed(crash)
        }
        Ok(None) => Ended::Cancelled,
        Ok(Some(Ok(value))) => Ended::Value(value),
        Ok(Some(Err(error))) => Ended::Failed(error),
    };
    settle(group, &slot, at, end);
}

/// **A pausing task that waited for a place** (ADR-async-v7 D37): it takes
/// its place in start order where its gate starts it, which is still the
/// written order, since its gate starts the waiting ones first in first out;
/// a crash before that cancelled it.
async fn queued_task<'g, T: 'g, E: 'g, F>(
    group: &'g dyn Receiver<E>,
    slot: Shared<T, E>,
    body: impl FnOnce() -> F + 'g,
) where
    F: std::future::Future<Output = Result<T, E>> + 'g,
{
    let Some(at) = group.place() else {
        let mut held = locked(&slot);
        held.ended = Some(Ended::Cancelled);
        if let Some(joiner) = held.joiner.take() {
            joiner.wake();
        }
        return;
    };
    locked(&slot).at = Some(at);
    held_task(group, slot, at, body).await;
}

/// **`task::ChildHandle[T]`** (D11): the handle of a child task, bound to its
/// group. It has `join()` and `cancel()`, both of which take it, and
/// `start()` where it is deferred (D12). One dropped neither joined nor
/// cancelled is waited for at its group's end like every task of the group,
/// and its failure is the group's, as an unread one (D11, D21).
///
/// What #988 lowers onto it:
/// * `async(handle) fn { … }` is `scope.handle(body)` for a body that never
///   pauses and `scope.handle_paused(body)` for one that may;
/// * `async(deferred) fn { … }` is `scope.deferred(body)` /
///   `scope.deferred_paused(body)`, and `h.start()` is [`ChildHandle::start`];
/// * `h.join()` is `h.join().await`, `h.cancel()` is [`ChildHandle::cancel`].
///
/// A body hands back `Result<T, E>` in the group's channel `E` (`Ok(value)`
/// where it cannot fail).
pub struct ChildHandle<'g, T, E> {
    slot: Shared<T, E>,
    group: &'g dyn Receiver<E>,
    /// Its place in start order, once it started; `None` before a deferred
    /// handle's `start()`, or where a crash cancelled it.
    at: Option<usize>,
    /// What starts a deferred task (D12), until `start()` takes it.
    deferred: Option<Box<dyn FnOnce() -> Option<usize> + 'g>>,
    /// Made by `deferred`: `start()` is allowed once.
    is_deferred: bool,
    /// Joined or cancelled: its end is nobody else's.
    claimed: std::cell::Cell<bool>,
    /// **The rest of a pausing task of `async e`** (ADR-async-v7 D6, D20,
    /// #1226), after its first pause: polled where the checker waits, its
    /// `join`. Dropped unjoined, the task is cancelled at that pause.
    held: std::rc::Rc<Rested<'g>>,
    /// **The cell that holds the rest of a bound pausing task** (Part I 8.2,
    /// #987): where the handle is named after its `let`, the rest lives in a
    /// [`Rest`] the emitted code declares before it and finishes at the end of
    /// that block, so a handle dropped live is waited for there.
    kept: Option<&'g dyn Polled>,
    /// **The binding it starts**, `c` of `let c = async g(a)`: what an
    /// [`Abandoned`] read of it names (ADR-async-v7 D41). Empty where the
    /// lowering named none.
    name: &'static str,
    /// **Who takes its failure** (ADR-async-v7 D22, #2808): where its task
    /// has a fallback, the [`super::Hold`] it waits on.
    hold: Option<super::Hold>,
}

/// What a [`ChildHandle`] does with the [`Rest`] cell of its task.
pub trait Polled {
    /// Poll the rest in place, where the checker waits; an ended one is
    /// dropped.
    fn poll_rest(&self, cx: &mut std::task::Context<'_>);
    /// Drop the rest: the task stops at its pause.
    fn cancel_rest(&self);
    /// Drop what is left of a task that ended, at its join (#3032).
    fn drop_ended(&self) {}
    /// The cell of the rest, for a gate to poll (D15, D18).
    fn pollable(&self) -> std::rc::Weak<dyn super::Pollable + '_>;
    /// **The [`super::Hold`] of its task's fallback** (D22, #2808), which
    /// the block's end has fall back.
    fn hold_with(&self, _hold: super::Hold) {}
}

/// **The rest of a bound pausing task of `async e`** (Part I 8.2,
/// ADR-async-v7 D11, #987): declared by the emitted code just before the
/// handle's `let`, so it may borrow what the task borrows. `join` polls it
/// through the handle; [`Rest::finish`], at the end of the block, waits for a
/// rest whose handle was dropped live (its failure then reaches the group as
/// an unread one); leaving the block early drops it, at its pause.
pub struct Rest<'b> {
    held: std::rc::Rc<Rested<'b>>,
    /// The [`super::Hold`] of its task's fallback (D22, #2808), if any.
    hold: std::cell::RefCell<Option<super::Hold>>,
}

/// **Where the rest of a pausing task lives** after its first pause: shared
/// with the gates of `limit:` and `admission:` around it (ADR-async-v7 D15,
/// D18), which poll it while a sibling waits for a place.
///
/// **It is polled only when it is due** (#3251): its own waker rang, the
/// time its last poll asked for came, its last poll waited on I/O (which
/// stores no waker), or a crash in a group cancels it. So a wake of the
/// main line runs the tasks it is for, and a sleeping task is polled once
/// per sleep, not once per wake of any sibling.
pub(super) struct Rested<'b> {
    task: std::cell::RefCell<Option<Paused<'b>>>,
    /// **It waits for a place** (D37): unstarted, and polled by nobody until
    /// its gate starts it.
    queued: std::cell::Cell<bool>,
    /// **It was given its task** (#3237): with the cell empty again and not
    /// queued it ended, so its gate keeps it no longer; one not given its
    /// task yet (a deferred task before `start()`) is still to come.
    began: std::cell::Cell<bool>,
    /// What its task is polled with: rung, it is due (#3251).
    wake: std::sync::Arc<Wake>,
    waker: std::task::Waker,
    /// The time its last poll asked to be polled again at, if any.
    until: std::cell::Cell<Option<std::time::Instant>>,
    /// Whether its last poll waited on I/O, which stores no waker: then it
    /// is due at every wake, as before #3251.
    io: std::cell::Cell<bool>,
    /// The waker it was last polled with, as `wake` holds it for any thread.
    parent: std::cell::RefCell<Option<std::task::Waker>>,
    /// The crash count before its last poll.
    crashes: std::cell::Cell<u64>,
    /// Its polls, for `NIKAIA_COUNT_TASK_RUNS` (#3251).
    runs: std::cell::Cell<u64>,
    /// The gate's list it is in, and its number there, if any (#3251).
    line: std::cell::RefCell<Option<(std::rc::Rc<Due>, u64)>>,
}

/// **The crashes of every group** (#3251): one cancels the tasks after it at
/// their next poll, so a move of this makes every task that runs in place due.
static CRASHES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(crate) fn crashes() -> u64 {
    CRASHES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether a task tells, where it ends, how often it was polled (#3251).
fn counted() -> bool {
    static COUNTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *COUNTED.get_or_init(|| std::env::var_os("NIKAIA_COUNT_TASK_RUNS").is_some())
}

/// **The waker of a task that runs in place** (#3251): rung, it marks the
/// task due, tells the gate's list of woken tasks once, and wakes whoever
/// polled it last, so the main line runs it.
pub(super) struct Wake {
    woken: std::sync::atomic::AtomicBool,
    parent: crate::rt::sync::Mutex<Option<std::task::Waker>>,
    line: crate::rt::sync::Mutex<Option<(std::sync::Arc<Woken>, u64)>>,
}

/// **The tasks of a gate's list whose waker rang** (#3251), by their number
/// in the list: a waker may ring on any thread.
#[derive(Default)]
pub struct Woken {
    pub(super) ids: crate::rt::sync::Mutex<Vec<u64>>,
}

/// **The tasks of a gate's list that are due** (#3251), on its main line's
/// thread: those whose waker rang, those whose time is asked for, and those
/// that wait on I/O, each by its number in the list.
#[derive(Default)]
pub struct Due {
    pub(super) woken: std::sync::Arc<Woken>,
    pub(super) times: std::cell::RefCell<
        std::collections::BinaryHeap<std::cmp::Reverse<(std::time::Instant, u64)>>,
    >,
    pub(super) io: std::cell::RefCell<Vec<u64>>,
}

fn held<T>(mutex: &crate::rt::sync::Mutex<T>) -> crate::rt::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl std::task::Wake for Wake {
    fn wake(self: std::sync::Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &std::sync::Arc<Self>) {
        if !self.woken.swap(true, std::sync::atomic::Ordering::AcqRel)
            && let Some((line, id)) = held(&self.line).as_ref()
        {
            held(&line.ids).push(*id);
        }
        let parent = held(&self.parent).clone();
        if let Some(parent) = parent {
            parent.wake();
        }
    }
}

type Paused<'b> = std::pin::Pin<Box<dyn std::future::Future<Output = ()> + 'b>>;

impl<'b> Rested<'b> {
    fn empty() -> std::rc::Rc<Self> {
        let wake = std::sync::Arc::new(Wake {
            woken: std::sync::atomic::AtomicBool::new(true),
            parent: crate::rt::sync::Mutex::new(None),
            line: crate::rt::sync::Mutex::new(None),
        });
        std::rc::Rc::new(Rested {
            task: std::cell::RefCell::new(None),
            queued: std::cell::Cell::new(false),
            began: std::cell::Cell::new(false),
            waker: std::task::Waker::from(wake.clone()),
            wake,
            until: std::cell::Cell::new(None),
            io: std::cell::Cell::new(false),
            parent: std::cell::RefCell::new(None),
            crashes: std::cell::Cell::new(crashes()),
            runs: std::cell::Cell::new(0),
            line: std::cell::RefCell::new(None),
        })
    }

    /// A task that waits, unstarted, for its gate to start it (D37).
    fn queue(&self, task: Paused<'b>) {
        *self.task.borrow_mut() = Some(task);
        self.queued.set(true);
        self.began.set(true);
    }

    /// A task that runs, from its first pause on, in this cell.
    fn hold(&self, task: Paused<'b>) {
        *self.task.borrow_mut() = Some(task);
        self.began.set(true);
    }

    /// The task, taken out: it is dropped, at its pause, or never starts.
    fn take(&self) -> Option<Paused<'b>> {
        self.queued.set(false);
        self.task.take()
    }

    /// **Whether it is due** (#3251): its waker rang, its time came, it
    /// waits on I/O, or a group crashed since its last poll.
    fn is_due(&self) -> bool {
        self.wake.woken.load(std::sync::atomic::Ordering::Acquire)
            || self
                .until
                .get()
                .is_some_and(|until| until <= std::time::Instant::now())
            || self.io.get()
            || self.crashes.get() != crashes()
    }

    /// **Poll it in place** where it runs; `true` where nothing of it is left
    /// to wait for. One that waits for a place is not polled: its gate starts
    /// it (D37). One polled already, further up the same poll, is skipped.
    /// One that is not due is not polled (#3251): what it waits for is asked
    /// again for it, its time and its I/O, so whoever polls this sees them.
    pub(super) fn poll_in_place(&self, cx: &mut std::task::Context<'_>) -> bool {
        if self.queued.get() {
            return false;
        }
        let Ok(mut held_task) = self.task.try_borrow_mut() else {
            return false;
        };
        let Some(task) = held_task.as_mut() else {
            return true;
        };
        {
            let mut parent = self.parent.borrow_mut();
            if !parent.as_ref().is_some_and(|w| w.will_wake(cx.waker())) {
                *parent = Some(cx.waker().clone());
                *held(&self.wake.parent) = Some(cx.waker().clone());
            }
        }
        if !self.is_due() {
            if let Some(until) = self.until.get() {
                crate::rt::timer::wake_at(until);
            }
            return false;
        }
        self.wake
            .woken
            .store(false, std::sync::atomic::Ordering::Release);
        let earlier = crate::rt::timer::taken();
        let untold_earlier = crate::rt::timer::took_untold();
        self.crashes.set(crashes());
        self.runs.set(self.runs.get() + 1);
        let ready = task
            .as_mut()
            .poll(&mut std::task::Context::from_waker(&self.waker))
            .is_ready();
        let until = crate::rt::timer::taken();
        let untold = crate::rt::timer::took_untold();
        // Whoever polls this sees what it waits for, as if polled itself.
        if let Some(earlier) = earlier {
            crate::rt::timer::wake_at(earlier);
        }
        if let Some(until) = until {
            crate::rt::timer::wake_at(until);
        }
        if untold_earlier || untold {
            crate::rt::timer::untold();
        }
        if ready {
            *held_task = None;
            self.until.set(None);
            self.io.set(false);
            self.tell_runs();
            return true;
        }
        self.until.set(until);
        self.io.set(untold);
        if let Some((line, id)) = self.line.borrow().as_ref() {
            if let Some(until) = until {
                line.times
                    .borrow_mut()
                    .push(std::cmp::Reverse((until, *id)));
            }
            if untold {
                line.io.borrow_mut().push(*id);
            }
        }
        false
    }

    /// `NIKAIA_COUNT_TASK_RUNS` (#3251): how often its task was polled, told
    /// where it ends.
    fn tell_runs(&self) {
        if counted() && self.runs.get() > 0 {
            eprintln!("nikaia: a task ran {} times", self.runs.get());
            self.runs.set(0);
        }
    }

    /// **It joins a gate's list** as its `id`-th task (#3251): what it is
    /// due for from now on is told there too.
    pub(super) fn register(&self, line: &std::rc::Rc<Due>, id: u64) {
        *held(&self.wake.line) = Some((line.woken.clone(), id));
        *self.line.borrow_mut() = Some((line.clone(), id));
        if self.wake.woken.load(std::sync::atomic::Ordering::Acquire) {
            held(&line.woken.ids).push(id);
        }
        if let Some(until) = self.until.get() {
            line.times.borrow_mut().push(std::cmp::Reverse((until, id)));
        }
        if self.io.get() {
            line.io.borrow_mut().push(id);
        }
    }

    /// **What is left of a task that ended**, dropped where it is joined
    /// (ADR-async-v7 D8, #3032). One polled further up the same poll is the
    /// poller's to drop.
    fn drop_ended(&self) {
        self.queued.set(false);
        if let Ok(mut held) = self.task.try_borrow_mut() {
            *held = None;
        }
    }

    /// Whether it waits for a place.
    pub(super) fn is_queued(&self) -> bool {
        self.queued.get() && self.task.try_borrow().is_ok_and(|held| held.is_some())
    }

    /// **Whether its task ended** (#3237): it was given one, which is gone,
    /// and it does not wait for a place. One polled further up the same poll
    /// has not.
    pub(super) fn is_ended(&self) -> bool {
        self.began.get()
            && !self.queued.get()
            && self.task.try_borrow().is_ok_and(|held| held.is_none())
    }

    /// Whether it started and has not ended yet.
    pub(super) fn is_running(&self) -> bool {
        !self.queued.get() && self.task.try_borrow().map_or(true, |held| held.is_some())
    }

    /// Whether it was given its task (#3251).
    pub(super) fn has_begun(&self) -> bool {
        self.began.get()
    }

    /// **Its gate starts it** (D37): from here it runs as any started task,
    /// to its first pause now.
    pub(super) fn begin(&self, cx: &mut std::task::Context<'_>) -> bool {
        self.queued.set(false);
        self.poll_in_place(cx)
    }
}

impl Drop for Rested<'_> {
    /// A task dropped at a pause (cancelled, or its block left early) tells
    /// its polls too (#3251).
    fn drop(&mut self) {
        if self.task.get_mut().is_some() {
            self.tell_runs();
        }
        *held(&self.wake.line) = None;
    }
}

impl Rest<'_> {
    pub fn new() -> Self {
        Rest {
            held: Rested::empty(),
            hold: std::cell::RefCell::new(None),
        }
    }

    /// **The block's end**: the rest still running, if any, is waited for.
    /// One still waiting for a place is started by its gate, which polls
    /// this wait ([`super::Waiting::during`]).
    pub async fn finish(&self) {
        // A handle still live here has the fallback run (D22, #2808).
        if let Some(hold) = self.hold.borrow().as_ref() {
            hold.fall_back();
        }
        std::future::poll_fn(|cx| {
            if self.held.queued.get() || !self.held.poll_in_place(cx) {
                return std::task::Poll::Pending;
            }
            std::task::Poll::Ready(())
        })
        .await
    }
}

/// **The cells of the tasks a loop adds to its group** (ADR-async-v7 D49):
/// declared where the group is; each pass makes its [`Rest`], starts its
/// task in it, has the gate keep it ([`super::Waiting::keep_rest`]) and hands
/// it here, so it lives to the group's end. The group grows at run time; only
/// a group with a statement `async` inside a loop pays for this store (D28).
pub struct Rests<'b> {
    cells: std::cell::RefCell<Vec<Rest<'b>>>,
}

impl<'b> Rest<'b> {
    /// Its cell, for a gate to poll while the cell lives (D49): as long as
    /// what the task borrows, not as long as this borrow of the `Rest`.
    pub(super) fn cell(&self) -> std::rc::Weak<dyn super::Pollable + 'b> {
        let cell: std::rc::Weak<Rested<'b>> = std::rc::Rc::downgrade(&self.held);
        cell
    }
}

impl<'b> Rests<'b> {
    pub fn new() -> Self {
        Rests {
            cells: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// The cell of one pass's task, kept to the group's end.
    pub fn push(&self, rest: Rest<'b>) {
        self.cells.borrow_mut().push(rest);
    }

    /// **The group's end**: each task still running is waited for, in the
    /// order they started, as [`Rest::finish`] waits for one.
    pub async fn finish(&self) {
        let cells = self.cells.take();
        for rest in &cells {
            rest.finish().await;
        }
    }
}

impl Default for Rests<'_> {
    fn default() -> Self {
        Rests::new()
    }
}

impl Default for Rest<'_> {
    fn default() -> Self {
        Rest::new()
    }
}

impl Polled for Rest<'_> {
    fn poll_rest(&self, cx: &mut std::task::Context<'_>) {
        self.held.poll_in_place(cx);
    }

    fn cancel_rest(&self) {
        drop(self.held.take());
    }

    fn drop_ended(&self) {
        self.held.drop_ended();
    }

    fn pollable(&self) -> std::rc::Weak<dyn super::Pollable + '_> {
        let cell: std::rc::Weak<Rested<'_>> = std::rc::Rc::downgrade(&self.held);
        cell
    }

    fn hold_with(&self, hold: super::Hold) {
        *self.hold.borrow_mut() = Some(hold);
    }
}

impl<'g, T: 'g, E: 'g> ChildHandle<'g, T, E> {
    fn new(group: &'g dyn Receiver<E>, slot: Shared<T, E>) -> Self {
        ChildHandle {
            slot,
            group,
            at: None,
            deferred: None,
            is_deferred: false,
            claimed: std::cell::Cell::new(false),
            held: Rested::empty(),
            kept: None,
            name: "",
            hold: None,
        }
    }

    /// **The handle of `let c = async …`, named `c`** (ADR-async-v7 D41): a
    /// read of it that throws [`Abandoned`] names it.
    pub fn named(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    /// **A handle to a bound pausing task of `async e`** (Part I 8.2, #987):
    /// as [`ChildHandle::held`], but the rest lives in `rest`, which the
    /// block that declared it finishes at its end.
    pub(super) async fn kept<'b, F>(
        group: &'b dyn Receiver<E>,
        rest: &'g Rest<'b>,
        body: impl FnOnce() -> F + 'b,
    ) -> Self
    where
        'b: 'g,
        T: 'b,
        E: 'b,
        F: std::future::Future<Output = Result<T, E>> + 'b,
    {
        let mut handle = ChildHandle::new(group, empty_slot());
        handle.kept = Some(rest);
        let Some(at) = group.place() else {
            locked(&handle.slot).ended = Some(Ended::Cancelled);
            return handle;
        };
        handle.at = Some(at);
        rest.held.hold(Box::pin(viewed(held_task(
            group,
            handle.slot.clone(),
            at,
            body,
        ))));
        std::future::poll_fn(|cx| {
            rest.poll_rest(cx);
            std::task::Poll::Ready(())
        })
        .await;
        handle
    }

    /// **A handle to a pausing task of `async e`** (ADR-async-v7 D6, D20,
    /// #1226): the task starts here, in written order, and runs to its first
    /// pause; the handle holds the rest, which its `join` polls. A crash
    /// before it cancelled it.
    pub(super) async fn held<F>(group: &'g dyn Receiver<E>, body: impl FnOnce() -> F + 'g) -> Self
    where
        F: std::future::Future<Output = Result<T, E>> + 'g,
    {
        let mut handle = ChildHandle::new(group, empty_slot());
        let Some(at) = group.place() else {
            locked(&handle.slot).ended = Some(Ended::Cancelled);
            return handle;
        };
        handle.at = Some(at);
        // Its first poll is in its cell too, so it is counted and asks for
        // its time there (#3251); one that ended at once was given its task
        // all the same: its gate drops it (#3237).
        handle.held.hold(Box::pin(viewed(held_task(
            group,
            handle.slot.clone(),
            at,
            body,
        ))));
        std::future::poll_fn(|cx| {
            handle.held.poll_in_place(cx);
            std::task::Poll::Ready(())
        })
        .await;
        handle
    }

    /// **A handle to a pausing task of `async e` that waits for a place**
    /// (ADR-async-v7 D37): unstarted, it is queued in its own cell, and the
    /// main line goes on; its gate starts it when a place frees.
    pub(super) fn held_queued<F>(group: &'g dyn Receiver<E>, body: impl FnOnce() -> F + 'g) -> Self
    where
        F: std::future::Future<Output = Result<T, E>> + 'g,
    {
        let handle = ChildHandle::new(group, empty_slot());
        handle.held.queue(Box::pin(viewed(queued_task(
            group,
            handle.slot.clone(),
            body,
        ))));
        handle
    }

    /// [`ChildHandle::held_queued`] for a bound task whose rest lives in
    /// `rest` (Part I 8.2, #987).
    pub(super) fn kept_queued<'b, F>(
        group: &'b dyn Receiver<E>,
        rest: &'g Rest<'b>,
        body: impl FnOnce() -> F + 'b,
    ) -> Self
    where
        'b: 'g,
        T: 'b,
        E: 'b,
        F: std::future::Future<Output = Result<T, E>> + 'b,
    {
        let mut handle = ChildHandle::new(group, empty_slot());
        handle.kept = Some(rest);
        rest.held.queue(Box::pin(viewed(queued_task(
            group,
            handle.slot.clone(),
            body,
        ))));
        handle
    }

    /// **A deferred handle to a bound pausing task** (D12, D37): `start()`
    /// queues the task in `rest`, unstarted, and the main line goes on; the
    /// gate around it, or the wait for it, starts it where the main line next
    /// pauses or waits. Before `start()` the cell holds nothing, so neither
    /// a gate nor the block's end waits for it.
    pub(super) fn kept_deferred<'b, F>(
        group: &'b dyn Receiver<E>,
        rest: &'g Rest<'b>,
        body: impl FnOnce() -> F + 'b,
    ) -> Self
    where
        'b: 'g,
        T: 'b,
        E: 'b,
        F: std::future::Future<Output = Result<T, E>> + 'b,
    {
        let mut handle = ChildHandle::new(group, empty_slot());
        handle.kept = Some(rest);
        let slot = handle.slot.clone();
        handle.deferred = Some(Box::new(move || {
            rest.held
                .queue(Box::pin(viewed(queued_task(group, slot, body))));
            None
        }));
        handle.is_deferred = true;
        handle
    }

    /// **A handle to a task that never pauses**, which runs now, to its end
    /// (D20 at `user-pool = 1`), unless a crash before it cancelled it.
    pub(super) fn now(
        group: &'g dyn Receiver<E>,
        body: impl FnOnce() -> Result<T, E> + 'g,
    ) -> Self {
        let mut handle = ChildHandle::new(group, empty_slot());
        handle.at = run_now(group, &handle.slot, body);
        handle
    }

    /// **A deferred handle to a task that never pauses** (D12): it runs at
    /// `start()`.
    pub(super) fn deferred_now(
        group: &'g dyn Receiver<E>,
        body: impl FnOnce() -> Result<T, E> + 'g,
    ) -> Self {
        let mut handle = ChildHandle::new(group, empty_slot());
        let slot = handle.slot.clone();
        handle.deferred = Some(Box::new(move || run_now(group, &slot, body)));
        handle.is_deferred = true;
        handle
    }

    /// **The rest of its pausing task, for the gates around it** (D15, D18):
    /// polled by a sibling that waits for a place.
    pub fn pollable(&self) -> std::rc::Weak<dyn super::Pollable + 'g> {
        if let Some(rest) = self.kept {
            return rest.pollable();
        }
        let cell: std::rc::Weak<Rested<'g>> = std::rc::Rc::downgrade(&self.held);
        cell
    }

    /// **`h.start()`** (D12): start a deferred task; the handle stays. A second
    /// `start()`, or one on a handle that started at once, panics: the
    /// compile-time check is `NK2121`.
    pub fn start(&mut self) {
        match self.deferred.take() {
            Some(launch) => self.at = launch(),
            None if self.is_deferred => panic!("a deferred task was started twice"),
            None => panic!("start() on a task that started at once"),
        }
    }

    /// **`h.cancel()`** (D14): the task stops at its current pause, its values
    /// are torn down, and its end - a failure included - is dropped. A task
    /// that never pauses has ended already, so only its end is dropped; a
    /// deferred one not started never runs. The group's end still waits until
    /// a cancelled pausing task has stopped.
    pub fn cancel(mut self) {
        self.deferred = None;
        self.cancel_here();
    }
}

impl<T, E> ChildHandle<'_, T, E> {
    /// What [`ChildHandle::cancel`] does, on a handle that stays a value: a
    /// `join(within:)` with [`OnTimeout::Cancel`] uses it up this way. The
    /// rest of a pausing task of `async e` is dropped here, at its pause.
    fn cancel_here(&self) {
        self.claimed.set(true);
        drop(self.held.take());
        if let Some(rest) = self.kept {
            rest.cancel_rest();
        }
        let mut held = locked(&self.slot);
        held.cancel = true;
        held.unclaimed = true;
        held.ended = None;
    }
}

impl<T, E> ChildHandle<'_, T, E> {
    /// **The [`super::Hold`] of its task's fallback** (ADR-async-v7 D22,
    /// #2808): its rest's cell keeps it too, for the block's end.
    pub fn holding(mut self, hold: super::Hold) -> Self {
        if let Some(kept) = self.kept {
            kept.hold_with(hold.clone());
        }
        self.hold = Some(hold);
        self
    }

    /// **A `join` under a `catch`** (D22): the failure goes to it.
    pub fn handing(self) -> Self {
        if let Some(hold) = &self.hold {
            hold.hand_over();
        }
        self
    }

    /// **A `join(within:)` under a `catch`** (D22, #2940): it lends the
    /// handle, so it hands by reference.
    pub fn hand(&self) -> &Self {
        if let Some(hold) = &self.hold {
            hold.hand_over();
        }
        self
    }

    fn falls_back(&self) {
        if let Some(hold) = &self.hold {
            hold.fall_back();
        }
    }

    fn unsay(&self) {
        if let Some(hold) = &self.hold {
            hold.unsay();
        }
    }
}

impl<T, E: From<Crashed>> ChildHandle<'_, T, E> {
    /// **`h.join()`**: the task's value, once it has one; its failure, or
    /// [`Crashed`] in the group's channel. A suspension point for a pausing
    /// task; ready at once for one that never pauses. A task a crash before it
    /// cancelled throws [`Crashed`] here too, as the group does at its end.
    pub async fn join(self) -> Result<T, E> {
        self.claimed.set(true);
        self.falls_back();
        assert!(
            self.deferred.is_none(),
            "a deferred task was joined before its start()"
        );
        let end = std::future::poll_fn(|cx| self.poll_end(cx)).await;
        joined_end(end, self.name)
    }

    /// One poll of the task's end, where it is waited for: a pausing task of
    /// `async e` is polled here (#1226); one waiting for a place, once its
    /// gate started it (D37).
    fn poll_end(&self, cx: &mut std::task::Context<'_>) -> std::task::Poll<Ended<T, E>> {
        self.held.poll_in_place(cx);
        if let Some(kept) = self.kept {
            kept.poll_rest(cx);
        }
        let mut held = locked(&self.slot);
        match held.ended.take() {
            Some(end) => {
                drop(held);
                // **Nothing of an ended task outlives its join** (ADR-async-v7
                // D8, #3032): its end is its body's last act, so the poll that
                // saw it end dropped it already; emptying its cell here keeps
                // that local, since `joined::erase` let the task borrow past
                // what Rust sees.
                self.held.drop_ended();
                if let Some(kept) = self.kept {
                    kept.drop_ended();
                }
                std::task::Poll::Ready(end)
            }
            None => {
                held.joiner = Some(cx.waker().clone());
                std::task::Poll::Pending
            }
        }
    }

    /// **`h.join(within: d, on_timeout: o)`** (ADR-async-v7 D17): the task's
    /// value, its failure or [`Crashed`] as `join` gives them, or
    /// [`TimedOut`] once `span` ran out. **It lends the handle**: with
    /// [`OnTimeout::Keep`] the task runs on and the handle stays live, joined
    /// again, cancelled, or waited for at its group's end; with
    /// [`OnTimeout::Cancel`] the task is cancelled as [`ChildHandle::cancel`]
    /// cancels it and the handle is used up. The error is boxed, whatever the
    /// group's channel, since a plain group's (`Crashed`) cannot hold a
    /// [`TimedOut`].
    pub async fn join_within(
        &self,
        span: std::time::Duration,
        on_timeout: OnTimeout,
    ) -> Result<T, Box<dyn std::error::Error>>
    where
        E: Into<Box<dyn std::error::Error>>,
    {
        match self.ended_within(span, on_timeout).await {
            Some(end) => end.map_err(Into::into),
            None => Err(Box::new(TimedOut)),
        }
    }

    /// **`join(within:)` in the group's channel** (#2940), where that
    /// carries [`TimedOut`]: a join no `catch` takes hands its failure on
    /// there, as `join` does.
    pub async fn join_within_typed(
        &self,
        span: std::time::Duration,
        on_timeout: OnTimeout,
    ) -> Result<T, E>
    where
        E: From<TimedOut>,
    {
        match self.ended_within(span, on_timeout).await {
            Some(end) => end,
            None => Err(E::from(TimedOut)),
        }
    }

    /// The task's end, or `None` once `span` ran out.
    async fn ended_within(
        &self,
        span: std::time::Duration,
        on_timeout: OnTimeout,
    ) -> Option<Result<T, E>> {
        use std::future::Future;
        self.falls_back();
        assert!(
            self.deferred.is_none(),
            "a deferred task was joined before its start()"
        );
        let slot = self.slot.clone();
        let mut sleeping = std::pin::pin!(crate::time::sleep(span));
        let end = std::future::poll_fn(|cx| {
            // A pausing task of `async e` is polled here, as in `join`.
            self.held.poll_in_place(cx);
            if let Some(kept) = self.kept {
                kept.poll_rest(cx);
            }
            let mut held = locked(&slot);
            if let Some(end) = held.ended.take() {
                return std::task::Poll::Ready(Some(end));
            }
            held.joiner = Some(cx.waker().clone());
            drop(held);
            match sleeping.as_mut().poll(cx) {
                std::task::Poll::Ready(()) => std::task::Poll::Ready(None),
                std::task::Poll::Pending => std::task::Poll::Pending,
            }
        })
        .await;
        match end {
            Some(end) => {
                self.claimed.set(true);
                Some(joined_end(end, self.name))
            }
            None => {
                // The task runs on: the handle keeps what is left of it.
                locked(&self.slot).joiner = None;
                if on_timeout == OnTimeout::Cancel {
                    self.cancel_here();
                } else {
                    self.unsay();
                }
                None
            }
        }
    }

    /// **`h.join()` of a task that never pauses** (D6, #988): it has ended
    /// where it started, so its end is there now.
    pub fn join_now(self) -> Result<T, E> {
        self.claimed.set(true);
        self.falls_back();
        let end = locked(&self.slot).ended.take();
        joined_end(
            end.expect("a task that pauses was joined where the main line cannot wait"),
            self.name,
        )
    }
}

/// **A pending binding several tasks read** (ADR-async-v7 D8, #986): `let b =
/// async f(a)` and `let c = async g(a)` both wait for `a` and read the one
/// value. The first to wait joins `a`'s task and keeps its value here; every
/// other reads it. Where `a` failed, the first receives the error and every
/// other waiter is cancelled where it waits: it unwinds with [`WaitCancelled`],
/// its values torn down, and ends as [`Ended::Cancelled`], which is no failure
/// (D22): the group keeps nothing of it and no fallback runs. One error, one
/// receiver (ADR-346 D1).
///
/// What #986 lowers onto it: `let __task_N = Read::new(group.start_here(…))`,
/// and a mention of `a` in another task as `(*__task_N.join_now()?)`, or
/// `.join().await` for a task that pauses.
pub struct Read<'g, T, E> {
    handle: std::cell::RefCell<Option<ChildHandle<'g, T, E>>>,
    value: std::cell::OnceCell<T>,
    /// The task failed and its first waiter received it.
    failed: std::cell::Cell<bool>,
    /// A waiter is polling the pausing task: the first to wait, which is the
    /// first mention in written order (ADR-async-v7 D8). Another waiter does
    /// not poll it, or its waker would replace the first's and the failure
    /// would go to the last.
    polling: std::cell::Cell<bool>,
    /// The tasks waiting for a pausing one besides the one polling it.
    waiting: std::cell::RefCell<Vec<std::task::Waker>>,
    /// **Why every later waiter is cancelled**, once the first received the
    /// failure (ADR-async-v7 D41): the binding's name and what its failure
    /// said, which a read of such a waiter throws as [`Abandoned`].
    why: std::cell::RefCell<Option<Abandoned>>,
    /// The binding, `a`; empty where the lowering named none.
    name: &'static str,
}

impl<'g, T: 'g, E: From<Crashed> + std::fmt::Display + 'g> Read<'g, T, E> {
    /// A `join` under a `catch` (ADR-async-v7 D22, #2808): a read of a
    /// pending binding holds nothing.
    pub fn handing(&self) -> &Self {
        self
    }

    /// A `join(within:)` under a `catch` (#2940): nothing held either.
    pub fn hand(&self) -> &Self {
        self
    }

    pub fn new(handle: ChildHandle<'g, T, E>) -> Self {
        let name = handle.name;
        Read {
            handle: std::cell::RefCell::new(Some(handle)),
            value: std::cell::OnceCell::new(),
            failed: std::cell::Cell::new(false),
            polling: std::cell::Cell::new(false),
            waiting: std::cell::RefCell::new(Vec::new()),
            why: std::cell::RefCell::new(None),
            name,
        }
    }

    /// **The binding's own read on the line that started it** (ADR-async-v7
    /// D43): where an earlier mention, another task's, received the failure,
    /// it throws [`Abandoned`] instead of being cancelled, since nothing
    /// around it is a task to end.
    pub fn here(&self) -> Here<'_, 'g, T, E> {
        Here(self)
    }

    /// The value of a task that never pauses: it has ended where it started.
    pub fn join_now(&self) -> Result<&T, E> {
        self.joined_now(false)
    }

    fn joined_now(&self, here: bool) -> Result<&T, E> {
        if let Some(value) = self.value.get() {
            return Ok(value);
        }
        let handle = self.handle.borrow_mut().take();
        match handle {
            Some(handle) => self.kept(handle.join_now()),
            None => self.received(here),
        }
    }

    /// The value of a task that pauses: whoever waits polls it.
    pub async fn join(&self) -> Result<&T, E> {
        self.joined(false).await
    }

    async fn joined(&self, here: bool) -> Result<&T, E> {
        let first = FirstWaiter {
            read: self,
            mine: std::cell::Cell::new(false),
        };
        std::future::poll_fn(|cx| {
            if self.value.get().is_some() || self.failed.get() {
                return std::task::Poll::Ready(self.read(here));
            }
            if self.polling.get() && !first.mine.get() {
                self.waiting.borrow_mut().push(cx.waker().clone());
                return std::task::Poll::Pending;
            }
            let end = match self.handle.borrow().as_ref() {
                Some(handle) => {
                    self.polling.set(true);
                    first.mine.set(true);
                    handle.claimed.set(true);
                    handle.poll_end(cx)
                }
                None => return std::task::Poll::Ready(self.read(here)),
            };
            match end {
                std::task::Poll::Ready(end) => {
                    drop(self.handle.borrow_mut().take());
                    for waker in self.waiting.borrow_mut().drain(..) {
                        waker.wake();
                    }
                    std::task::Poll::Ready(self.kept(joined_end(end, self.name)))
                }
                std::task::Poll::Pending => {
                    self.waiting.borrow_mut().push(cx.waker().clone());
                    std::task::Poll::Pending
                }
            }
        })
        .await
    }

    /// The task's end, kept: its value for every waiter, its failure for the
    /// first only.
    fn kept(&self, end: Result<T, E>) -> Result<&T, E> {
        match end {
            Ok(value) => Ok(self.value.get_or_init(|| value)),
            Err(error) => {
                self.failed.set(true);
                *self.why.borrow_mut() = Some(Abandoned::of(self.name, error.to_string()));
                Err(error)
            }
        }
    }

    fn read(&self, here: bool) -> Result<&T, E> {
        match self.value.get() {
            Some(value) => Ok(value),
            None => self.received(here),
        }
    }

    /// The failure went to an earlier mention: a waiter in a task is
    /// cancelled (D8, D41); the binding's own read throws (D43).
    fn received(&self, here: bool) -> Result<&T, E> {
        if !here {
            return self.cancelled_waiter();
        }
        let why = self.why.borrow().clone().unwrap_or_else(Abandoned::unknown);
        Err(E::from(Crashed::abandoned(Box::new(
            why.received_earlier(),
        ))))
    }

    /// A waiter of a pending value whose failure an earlier mention received:
    /// it cannot go on, and is cancelled where it waits (ADR-async-v7 D8),
    /// carrying why (D41).
    fn cancelled_waiter<V>(&self) -> V {
        let why = self.why.borrow().clone().unwrap_or_else(Abandoned::unknown);
        std::panic::resume_unwind(Box::new(WaitCancelled(Box::new(why))))
    }
}

/// **A [`Read`] as the line that started it reads it** (ADR-async-v7 D43):
/// `Read::here`.
pub struct Here<'r, 'g, T, E>(&'r Read<'g, T, E>);

impl<'r, 'g, T: 'g, E: From<Crashed> + std::fmt::Display + 'g> Here<'r, 'g, T, E> {
    /// The value of a task that never pauses, or [`Abandoned`].
    pub fn join_now(self) -> Result<&'r T, E> {
        self.0.joined_now(true)
    }

    /// The value of a task that pauses, or [`Abandoned`].
    pub async fn join(self) -> Result<&'r T, E> {
        self.0.joined(true).await
    }
}

/// **The waiter that polls a pausing task** of a [`Read`]: where its wait ends
/// without the task's end (it is cancelled, or dropped), the next waiter takes
/// the polling over.
struct FirstWaiter<'r, 'g, T, E> {
    read: &'r Read<'g, T, E>,
    mine: std::cell::Cell<bool>,
}

impl<T, E> Drop for FirstWaiter<'_, '_, T, E> {
    fn drop(&mut self) {
        if self.mine.get() {
            self.read.polling.set(false);
            for waker in self.read.waiting.borrow_mut().drain(..) {
                waker.wake();
            }
        }
    }
}

/// **The payload a cancelled waiter unwinds with** (D8): its task's runner
/// ends it as [`Ended::Abandoned`], with why (D41); `resume_unwind` runs no
/// panic hook.
pub(crate) struct WaitCancelled(pub(crate) Box<Abandoned>);

/// What `join` hands back for a task's end; `name` is the joined binding's,
/// which an [`Abandoned`] read names.
fn joined_end<T, E: From<Crashed>>(end: Ended<T, E>, name: &str) -> Result<T, E> {
    match end {
        Ended::Value(value) => Ok(value),
        Ended::Failed(error) => Err(error),
        Ended::Crashed(crash) => Err(E::from(crash)),
        Ended::Abandoned(why) => Err(E::from(Crashed::abandoned(Box::new(why.of_waiter(name))))),
        Ended::Cancelled | Ended::OverBudget => Err(E::from(Crashed::said(
            "a task before it in its group crashed, which cancelled it",
        ))),
    }
}

/// **A task of one call, operation or tuple, waited for after a sibling's
/// failure** (ADR-async-v7 D6, D20, #3137): its end is polled without being
/// claimed, so the handle, dropped where that failure leaves, hands it to the
/// group as an unread one.
pub trait Settles {
    /// One poll: `Ready` once the task has ended (or was joined, cancelled,
    /// or never started).
    fn poll_settled(&self, cx: &mut std::task::Context<'_>) -> std::task::Poll<()>;
}

impl<T, E> Settles for ChildHandle<'_, T, E> {
    fn poll_settled(&self, cx: &mut std::task::Context<'_>) -> std::task::Poll<()> {
        if self.claimed.get() || self.deferred.is_some() {
            return std::task::Poll::Ready(());
        }
        self.held.poll_in_place(cx);
        if let Some(kept) = self.kept {
            kept.poll_rest(cx);
        }
        let mut held = locked(&self.slot);
        if held.ended.is_some() {
            return std::task::Poll::Ready(());
        }
        held.joiner = Some(cx.waker().clone());
        std::task::Poll::Pending
    }
}

/// **The join of one task of a call, operation or tuple** (ADR-async-v7 D6,
/// D20, #3137): where it fails, the tasks after it in written order are
/// waited for before the failure leaves, so each one's failure reaches the
/// group and is joined to it with `and then:`. A task on the pool has not
/// ended where the first failure arrives, and dropped live it was cancelled
/// at its pause, its failure lost.
pub async fn settled_after<T, E>(
    joined: impl std::future::Future<Output = Result<T, E>>,
    later: &[&dyn Settles],
) -> Result<T, E> {
    let end = joined.await;
    if end.is_err() {
        std::future::poll_fn(|cx| {
            let mut all = std::task::Poll::Ready(());
            for each in later {
                if each.poll_settled(cx).is_pending() {
                    all = std::task::Poll::Pending;
                }
            }
            all
        })
        .await;
    }
    end
}

/// **A handle neither joined nor cancelled** hands its task's end to the
/// group (D11): a failure there now is kept as unread, one still to come is
/// handed over when the task ends.
impl<T, E> Drop for ChildHandle<'_, T, E> {
    fn drop(&mut self) {
        self.falls_back();
        if self.claimed.get() || self.deferred.is_some() {
            return;
        }
        let mut held = locked(&self.slot);
        held.unclaimed = true;
        let end = held.ended.take();
        let at = self.at.or(held.at);
        drop(held);
        match (end, at) {
            (Some(Ended::Failed(error)), Some(at)) => self.group.unread(at, error),
            (Some(Ended::Crashed(crash)), Some(at)) => self.group.unread_crash(at, crash),
            _ => {}
        }
    }
}

/// **A deferred free task**: `async(detached, deferred) fn { … }` (D12, D13),
/// the `TaskHandle[T]` that runs only from `h.start()`. A type of its own
/// because Rust's [`super::TaskHandle::start`] is the call that starts a task.
///
/// What #2512 lowers onto it: `Deferred::new(move || start)`, where `start`
/// is the very call `spawn` writes ([`super::TaskHandle::start`] or
/// `start_on_pool`, [`super::FailingTask`], [`super::BoxedTask`]), so the
/// setting and the body's channel pick the handle as they do for `spawn`;
/// `h.start()` is [`Deferred::start`], which makes that call. `join`,
/// `join_within`, `cancel` and `detach` are the started handle's.
pub struct Deferred<S, H> {
    start: Option<S>,
    handle: Option<H>,
}

impl<S: FnOnce() -> H, H> Deferred<S, H> {
    /// A handle whose task `start` starts, only from `start()`.
    pub fn new(start: S) -> Self {
        Deferred {
            start: Some(start),
            handle: None,
        }
    }

    /// **`h.start()`**: start the task; the handle stays. A second `start()`
    /// panics (`NK2121` at compile time).
    pub fn start(&mut self) {
        match self.start.take() {
            Some(start) => self.handle = Some(start()),
            None => panic!("a deferred task was started twice"),
        }
    }
}

impl<S, H> Deferred<S, H> {
    fn started(self) -> H {
        match self.handle {
            Some(handle) => handle,
            None => panic!("a deferred task was joined before its start()"),
        }
    }

    fn started_ref(&self) -> &H {
        match &self.handle {
            Some(handle) => handle,
            None => panic!("a deferred task was joined before its start()"),
        }
    }
}

impl<S, T> Deferred<S, super::TaskHandle<T>> {
    /// **A `join` under a `catch`** (ADR-async-v7 D22, #2940): the started
    /// task's failure goes to it.
    pub fn handing(mut self) -> Self {
        self.handle = self.handle.map(|handle| handle.handing());
        self
    }

    /// **A `join(within:)` under a `catch`** (D22, #2940).
    pub fn hand(&self) -> &Self {
        if let Some(handle) = &self.handle {
            handle.hand();
        }
        self
    }

    /// Stop the task as [`super::TaskHandle::cancel`]; one not started never
    /// runs.
    pub fn cancel(self) {
        if let Some(handle) = self.handle {
            handle.cancel();
        }
    }

    /// Nobody waits for this task (ADR-346 D2); one not started never runs.
    pub fn detach(self) {}

    /// As [`super::TaskHandle::join_within`].
    pub async fn join_within(
        &self,
        span: std::time::Duration,
        on_timeout: super::OnTimeout,
    ) -> Result<T, super::Late> {
        self.started_ref().join_within(span, on_timeout).await
    }
}

impl<S, T: Send + 'static> Deferred<S, super::TaskHandle<T>> {
    /// The task's value, as [`super::TaskHandle::join`].
    pub async fn join(self) -> Result<T, Crashed> {
        self.started().join().await
    }
}

impl<S, T, E> Deferred<S, super::FailingTask<T, E>> {
    /// **A `join` under a `catch`** (ADR-async-v7 D22, #2940): the started
    /// task's failure goes to it.
    pub fn handing(mut self) -> Self {
        self.handle = self.handle.map(|handle| handle.handing());
        self
    }

    /// **A `join(within:)` under a `catch`** (D22, #2940).
    pub fn hand(&self) -> &Self {
        if let Some(handle) = &self.handle {
            handle.hand();
        }
        self
    }

    /// As [`super::FailingTask::cancel`].
    pub fn cancel(self) {
        if let Some(handle) = self.handle {
            handle.cancel();
        }
    }

    /// As [`super::FailingTask::detach`]; one not started never runs.
    pub fn detach(self) {
        if let Some(handle) = self.handle {
            handle.detach();
        }
    }
}

impl<S, T: 'static, E: 'static + From<Crashed>> Deferred<S, super::FailingTask<T, E>> {
    /// As [`super::FailingTask::join`].
    pub async fn join(self) -> Result<T, E> {
        self.started().join().await
    }
}

impl<S, T: 'static, E: 'static + From<Crashed> + From<super::TimedOut>>
    Deferred<S, super::FailingTask<T, E>>
{
    /// As [`super::FailingTask::join_within`].
    pub async fn join_within(
        &self,
        span: std::time::Duration,
        on_timeout: super::OnTimeout,
    ) -> Result<T, E> {
        self.started_ref().join_within(span, on_timeout).await
    }
}

impl<S, T> Deferred<S, super::BoxedTask<T>> {
    /// **A `join` under a `catch`** (ADR-async-v7 D22, #2940): the started
    /// task's failure goes to it.
    pub fn handing(mut self) -> Self {
        self.handle = self.handle.map(|handle| handle.handing());
        self
    }

    /// **A `join(within:)` under a `catch`** (D22, #2940).
    pub fn hand(&self) -> &Self {
        if let Some(handle) = &self.handle {
            handle.hand();
        }
        self
    }

    /// As [`super::BoxedTask::cancel`].
    pub fn cancel(self) {
        if let Some(handle) = self.handle {
            handle.cancel();
        }
    }

    /// As [`super::BoxedTask::detach`]; one not started never runs.
    pub fn detach(self) {
        if let Some(handle) = self.handle {
            handle.detach();
        }
    }
}

impl<S, T: Send + 'static> Deferred<S, super::BoxedTask<T>> {
    /// As [`super::BoxedTask::join`].
    pub async fn join(self) -> Result<T, Box<dyn std::error::Error>> {
        self.started().join().await
    }

    /// As [`super::BoxedTask::join_within`].
    pub async fn join_within(
        &self,
        span: std::time::Duration,
        on_timeout: super::OnTimeout,
    ) -> Result<T, Box<dyn std::error::Error>> {
        self.started_ref().join_within(span, on_timeout).await
    }
}
