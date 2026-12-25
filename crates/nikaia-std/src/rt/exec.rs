//! The executor: what drives a Nikaia program that can pause
//! ([ADR-055](../../../../docs/specification/adr/adr-055.md) D3).
//!
//! **Why this is ours and not a bound runtime.**
//! [ADR-303](../../../../docs/specification/adr/adr-303.md) D3 built the I/O —
//! completion for files, readiness for everything else — and D4 starts it before
//! the program's first statement. A `tokio` or a `smol` brings an executor *and*
//! an I/O layer, so binding one would put two event loops in one process, which
//! is the hazard D7 treats when a foreign crate causes it. What was missing is
//! the smaller half: a task queue and a waker. That is this file.
//!
//! **What a suspension point becomes.** Before this, a Nikaia function that
//! paused did it by blocking its thread, and Part II 11.2's *"at `no` the task is
//! interleaved on the same thread"* was unbuildable — two synchronous closures
//! cannot interleave, because neither yields. Here a pause is a `Poll::Pending`,
//! and the executor runs something else.
//!
//! **One thread, deliberately.** This is `user-pool = 1`, which is the
//! default ([ADR-037](../../../../docs/specification/adr/adr-037.md) D2), and at
//! that setting *nothing the user wrote ever runs concurrently* — interleaved is
//! not concurrent. The `yes` executor is the next step and is not here.

use crate::rt::sync::Mutex;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Waker};

/// A task the executor owns: a future that has been started and whose result
/// nobody is holding.
///
/// `Output = ()` because a task's value leaves through its
/// [`TaskHandle`](crate::task::TaskHandle) rather than through the queue - the
/// queue only has to know how to poll it to the end.
type Task = Pin<Box<dyn Future<Output = ()>>>;

/// Whether a task is ready to be polled again.
///
/// **A flag and not a queue of wakers**, which is what keeps this sound with no
/// locking discipline to get wrong: waking a task sets a bit, and the executor
/// reads the bit. A wake that arrives while the task is already queued is
/// therefore free rather than a duplicate.
///
/// **A wake from another thread also rings the bell** (#829): the executor
/// may be parked in `rt::io` - on a `sleep`'s timer, say - and a flag alone
/// does not reach it there. A C library's `cancel()` from the caller's thread
/// waited out a whole 60-second `sleep` that way. The thread is the one that
/// made the alarm, which is the one whose executor polls it.
struct Alarm(AtomicBool, std::thread::ThreadId);

thread_local! {
    /// **This thread's id, asked once**: `std::thread::current()` hands out
    /// a counted handle on the thread each time it is asked, and a wake asks
    /// which thread it is on at every value a channel hands over.
    static HERE: std::thread::ThreadId = std::thread::current().id();
}

impl Alarm {
    fn woken() -> Arc<Alarm> {
        Arc::new(Alarm(AtomicBool::new(true), HERE.with(|here| *here)))
    }

    fn ring(self: &Arc<Self>) {
        self.0.store(true, Ordering::Release);
    }

    /// [`Alarm::ring`], and the bell when the waker is on another thread.
    fn wake_up(self: &Arc<Self>) {
        self.ring();
        // A thread whose locals are gone (its own teardown) is not the
        // executor's either: it rings.
        if HERE.try_with(|here| *here != self.1).unwrap_or(true) {
            crate::rt::ring_the_bell();
        }
    }

    /// Whether it rang, and clear it.
    fn take(&self) -> bool {
        self.0.swap(false, Ordering::Acquire)
    }
}

/// A `Waker` over a [`Alarm`]: `std`'s own, through [`std::task::Wake`], so
/// the count on the `Arc` is `std`'s to keep.
fn waker_for(alarm: Arc<Alarm>) -> Waker {
    Waker::from(alarm)
}

impl std::task::Wake for Alarm {
    fn wake(self: Arc<Self>) {
        self.wake_up();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.wake_up();
    }
}

/// How long this thread waits on the bell before looking again, while the pool
/// is carrying tasks.
///
/// **A safety net rather than a schedule.** Everything that could make `main`
/// runnable rings the bell, so the usual wake has no delay; the bound is there
/// because `main` is not the thread driving the I/O in that case, and a wait
/// with no bound on a bell somebody else is responsible for ringing is one
/// mistake away from a hang.
const SLICE: std::time::Duration = std::time::Duration::from_millis(20);

/// One started task and the alarm that says it is ready.
struct Queued {
    task: Task,
    alarm: Arc<Alarm>,
}

// The tasks this thread has started but not finished.
//
// Thread-local because this executor is one thread's (ADR-055 D4 at `no`), and
// because that removes the question of what a `spawn` from inside a task means:
// it joins the same queue.
//
// **A value the thread holds and can hand over** (ADR-blocking-calls-v1 D1,
// #4402): while the thread sits in a blocking call, a stand-in may take the
// whole queue and run its ready tasks ([`blocking`]).
thread_local! {
    static STARTED: RefCell<Queue> = const { RefCell::new(Queue::new()) };
}

/// **A thread's tasks**: the ones started and waiting, and the ones of the
/// round being walked.
///
/// The round is part of it, not a local of [`block_on`], so that a blocking
/// call inside a task's poll hands over every other task of the thread.
struct Queue {
    started: VecDeque<Queued>,
    /// The tasks a round has still to look at, and the pending ones it has
    /// looked at; empty between rounds, where it is `started`'s spare.
    round: VecDeque<Queued>,
    /// Whether a stand-in ran the queue while it was lent.
    stood: bool,
    /// What a task the stand-in polled panicked with, for the lender to go on
    /// with once the call returns.
    panicked: Option<Box<dyn std::any::Any + Send>>,
}

impl Queue {
    const fn new() -> Queue {
        Queue {
            started: VecDeque::new(),
            round: VecDeque::new(),
            stood: false,
            panicked: None,
        }
    }

    fn len(&self) -> usize {
        self.started.len() + self.round.len()
    }

    fn is_empty(&self) -> bool {
        self.started.is_empty() && self.round.is_empty()
    }

    fn ring_every_task(&self) {
        for queued in self.started.iter().chain(self.round.iter()) {
            queued.alarm.ring();
        }
    }
}

/// Ring the alarm of every task of this thread's queue.
fn ring_every_task() {
    STARTED.with(|queue| queue.borrow().ring_every_task());
}

/// **Every task that says it is ready, once round.** Taking the queue rather
/// than iterating it is what lets a task start another one without this loop
/// seeing its own tail. **The queue taken is the one put back**: each task is
/// taken off its front and a pending one goes to its back, so a round
/// allocates nothing and drops no queue. No borrow of the queue is held
/// across a poll, which may start a task or lend the queue ([`blocking`]).
///
/// `after_poll` runs after each poll, and `stop` is asked before each.
/// Whether a task was polled.
fn run_round(after_poll: impl Fn(), stop: impl Fn() -> bool) -> bool {
    let count = STARTED.with(|queue| {
        let mut queue = queue.borrow_mut();
        let queue = &mut *queue;
        std::mem::swap(&mut queue.round, &mut queue.started);
        queue.round.len()
    });
    let mut progressed = false;
    for _ in 0..count {
        if stop() {
            break;
        }
        let Some(mut queued) = STARTED.with(|queue| queue.borrow_mut().round.pop_front()) else {
            break;
        };
        if !queued.alarm.take() {
            STARTED.with(|queue| queue.borrow_mut().round.push_back(queued));
            continue;
        }
        progressed = true;
        let task_waker = waker_for(queued.alarm.clone());
        let mut task_context = Context::from_waker(&task_waker);
        if queued.task.as_mut().poll(&mut task_context).is_pending() {
            STARTED.with(|queue| queue.borrow_mut().round.push_back(queued));
        }
        after_poll();
    }
    STARTED.with(|queue| {
        let mut queue = queue.borrow_mut();
        let queue = &mut *queue;
        // The tasks a task started go after the ones that were already
        // waiting, so a `spawn` cannot starve what was queued before it.
        if !queue.started.is_empty() {
            queue.round.append(&mut queue.started);
        }
        std::mem::swap(&mut queue.started, &mut queue.round);
    });
    progressed
}

/// **The promise the stand-in lends under**, given once by the program's
/// generated `main` ([`licensed`]); a thread of a program that never gave
/// it lends nothing.
static LICENSED: std::sync::OnceLock<stand_in::Licence> = std::sync::OnceLock::new();

/// **The program lends its queues while it blocks** (ADR-blocking-calls-v1
/// D1). The emitted `main` calls this first, with the licence it grants: the
/// code a Nikaia program runs inside a blocking call is C's, which touches no
/// value of the program's tasks.
pub fn licensed(licence: stand_in::Licence) {
    let _ = LICENSED.set(licence);
}

/// **The generated `main` grants the licence** (ADR-blocking-calls-v1 D1)
/// through this, so the emitted program writes no `unsafe` of its own
/// (ADR-378): only the program's `unsafe` appears in it.
#[allow(unsafe_code)]
pub fn licensed_by_main() {
    // SAFETY: what a Nikaia program runs inside a blocking call is C's or
    // `std`'s platform code, which touches no value of the program's tasks
    // (no `Rc`, `RefCell` or thread-local of theirs) until the call returns
    // and the thread takes its queue back; `Relay::lend`'s `Lent` is given
    // back by `std` itself, never forgotten.
    licensed(unsafe { stand_in::Licence::granted() });
}

thread_local! {
    /// The place this thread lends its queue into.
    static RELAY: Arc<stand_in::Relay<Queue>> = Arc::new(stand_in::Relay::new());
    /// How many doors this thread has open (`lock.rs`): a stand-in must not
    /// run a task that may open the same one.
    static DOORS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// Whether this thread is the stand-in, which lends nothing itself.
    static STANDING_IN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// **A door is open on this thread** while this lives (ADR-blocking-calls-v1
/// D1): no stand-in runs its tasks then, since one of them could open the
/// same door, find it held and stop, or wait on it for ever.
pub(crate) struct DoorOpen(());

/// Count a door open, until the value is dropped.
#[inline]
pub(crate) fn door_open() -> DoorOpen {
    DOORS.with(|doors| doors.set(doors.get() + 1));
    DoorOpen(())
}

impl Drop for DoorOpen {
    #[inline]
    fn drop(&mut self) {
        DOORS.with(|doors| doors.set(doors.get() - 1));
    }
}

/// The queues lent right now, which the stand-in looks at.
static LENT: Mutex<Vec<Arc<stand_in::Relay<Queue>>>> = Mutex::new(Vec::new());
/// Rung when a queue is lent.
static LENT_BELL: crate::rt::sync::Condvar = crate::rt::sync::Condvar::new();
/// The stand-in thread, started at the first lend.
static STAND_IN: std::sync::Once = std::sync::Once::new();

/// **How long a call blocks before its queue is run by the stand-in**
/// (ADR-blocking-calls-v1 D1): a call shorter than this costs its tasks
/// nothing, since the queue is taken back as it was.
const STAND_IN_AFTER: std::time::Duration = std::time::Duration::from_micros(20);

/// **The mark around a blocking call** (ADR-blocking-calls-v1 D1, #4402):
/// the emitter writes it around every call of an `extern` function, and
/// `std::fs` around the calls that wait for the disk. While it lives, the
/// thread's queue is lent, and a stand-in may run its ready tasks; dropped,
/// the queue is back, and the thread goes on with it at its next suspension
/// point.
///
/// Nothing is lent where there is nothing to run (no task), where the
/// program granted no licence, on a thread with a door open, inside a
/// stepper's tick, or on the stand-in itself.
#[must_use]
pub fn blocking() -> Blocking<'static> {
    Blocking(lend(false, |relay, queue, licence| {
        relay.lend(queue, licence)
    }))
}

/// **[`blocking`] on a group's main line** (ADR-blocking-calls-v1 D1,
/// #4483): the emitter writes this where the call is on the line of a
/// gated group, whose tasks the line keeps itself, not the queue. The line
/// is lent with the queue, and the stand-in polls its due tasks, and starts
/// its waiting ones, as the line would at a pause; the line has them back
/// before it goes on.
#[must_use]
pub fn blocking_in<'a>(line: &'a crate::task::Waiting<'_>) -> Blocking<'a> {
    Blocking(lend(
        crate::task::Line::live(line),
        |relay, queue, licence| relay.lend_with(queue, line, licence),
    ))
}

fn lend<'a>(
    live: bool,
    with: impl FnOnce(
        &Arc<stand_in::Relay<Queue>>,
        Queue,
        stand_in::Licence,
    ) -> stand_in::Lent<'a, Queue>,
) -> Option<stand_in::Lent<'a, Queue>> {
    let licence = *LICENSED.get()?;
    if DOORS.with(std::cell::Cell::get) > 0
        || STANDING_IN.with(std::cell::Cell::get)
        || STEPPING.with(|s| s.get().0)
    {
        return None;
    }
    let queue = STARTED.with(|queue| {
        let mut queue = queue.try_borrow_mut().ok()?;
        if queue.is_empty() && !live {
            return None;
        }
        Some(std::mem::replace(&mut *queue, Queue::new()))
    })?;
    // What this thread printed goes out before what a task prints on the
    // stand-in (ADR-output-buffering-v1 D3.1).
    crate::io::out_point();
    let relay = RELAY.with(Arc::clone);
    let lent = with(&relay, queue, licence);
    LENT.lock().unwrap_or_else(|e| e.into_inner()).push(relay);
    LENT_BELL.notify_all();
    STAND_IN.call_once(|| {
        let _ = crate::rt::stack::spawn("nikaia-stand-in", || stand_in_loop);
    });
    Some(lent)
}

/// The value [`blocking`] returns; the queue, and the line lent with it,
/// come back when it is dropped.
pub struct Blocking<'a>(Option<stand_in::Lent<'a, Queue>>);

impl Drop for Blocking<'_> {
    fn drop(&mut self) {
        let Some(lent) = self.0.take() else {
            return;
        };
        let relay = RELAY.with(Arc::clone);
        LENT.lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|other| !Arc::ptr_eq(other, &relay));
        let mut back = lent.back(crate::rt::ring_the_bell);
        let stood = std::mem::take(&mut back.stood);
        let panicked = back.panicked.take();
        STARTED.with(|queue| {
            let mut queue = queue.borrow_mut();
            back.started.append(&mut queue.started);
            back.round.append(&mut queue.round);
            *queue = back;
        });
        if stood {
            // What the stand-in polled asked for the clock on its own
            // thread, and took alarms this thread's round has not seen:
            // every task is asked again.
            ring_every_task();
        }
        if let Some(panicked) = panicked
            && !std::thread::panicking()
        {
            std::panic::resume_unwind(panicked);
        }
    }
}

/// **The stand-in**: waits for a queue to be lent, and runs the queue of a
/// thread that stayed in its call past [`STAND_IN_AFTER`], until its thread
/// wants it back or nothing is left in it.
fn stand_in_loop() {
    STANDING_IN.with(|standing| standing.set(true));
    // The lends this thread has run to their end (emptied, wanted back, or
    // stopped by a panic): each is looked at once.
    let mut done: Vec<(usize, u64)> = Vec::new();
    let key = |relay: &Arc<stand_in::Relay<Queue>>| (Arc::as_ptr(relay) as usize, relay.lends());
    loop {
        // About to wait: before the list is locked, since it may take a while.
        crate::rt::stack::rest();
        let lent: Vec<(Arc<stand_in::Relay<Queue>>, u64)> = {
            let mut list = LENT.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                done.retain(|seen| list.iter().any(|relay| key(relay) == *seen));
                if list.iter().any(|relay| !done.contains(&key(relay))) {
                    break;
                }
                list = LENT_BELL.wait(list).unwrap_or_else(|e| e.into_inner());
            }
            list.iter()
                .filter(|relay| !done.contains(&key(relay)))
                .map(|relay| (relay.clone(), relay.lends()))
                .collect()
        };
        std::thread::sleep(STAND_IN_AFTER);
        for (relay, lends) in lent {
            // The same lend still, and not wanted back: its call blocks.
            if relay.lends() == lends && relay.is_lent() {
                relay.stand_in(stand_in_for);
                done.push((Arc::as_ptr(&relay) as usize, lends));
            }
        }
    }
}

/// Run a lent queue as this thread's own, and pump the line lent with it,
/// until it is wanted back or neither has anything left to run.
fn stand_in_for(
    queue: &mut Queue,
    line: Option<&stand_in::Line<'_>>,
    wanted: &stand_in::Wanted<'_>,
) {
    if queue.panicked.is_some() {
        return;
    }
    STARTED.with(|own| {
        let mut own = own.borrow_mut();
        std::mem::swap(&mut *own, queue);
        let own = &mut *own;
        own.round.append(&mut own.started);
        std::mem::swap(&mut own.started, &mut own.round);
        own.stood = true;
        own.ring_every_task();
    });
    let _ = crate::rt::timer::taken();
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut live = line.is_some();
        while !wanted.back() && (live || STARTED.with(|own| !own.borrow().is_empty())) {
            let generation = crate::rt::io::generation();
            let progressed = run_round(crate::io::out_point, || wanted.back());
            // The line's tasks, as at a pause of the line (#4483): what is
            // due is polled, what waits for a place starts.
            if let Some(line) = line.filter(|_| live && !wanted.back()) {
                live = line.pump();
                crate::io::out_point();
            }
            if progressed || wanted.back() {
                continue;
            }
            let rest = crate::rt::timer::taken()
                .map(|when| when.saturating_duration_since(std::time::Instant::now()))
                .map_or(SLICE, |rest| rest.min(SLICE));
            let on_the_pool = crate::rt::started()
                .and_then(|runtime| runtime.user_pool())
                .map(|pool| pool.live())
                .unwrap_or(0);
            // In the I/O where no pilot has it, as `block_on` parks; the
            // lender's bell ends either wait.
            let moved = !rest.is_zero()
                && on_the_pool == 0
                && crate::rt::io::park_for(generation, Some(rest));
            if !moved && !rest.is_zero() {
                crate::rt::io::wait_for_bell(generation, Some(rest));
            }
            ring_every_task();
        }
    }));
    crate::io::out_point();
    let _ = crate::rt::timer::taken();
    STARTED.with(|own| {
        let mut own = own.borrow_mut();
        std::mem::swap(&mut *own, queue);
    });
    if let Err(panicked) = ran {
        queue.panicked = Some(panicked);
    }
}

// Whether what this thread is polling right now is the future `block_on` was
// handed - `main` - rather than one of the tasks queued beside it.
thread_local! {
    static POLLING_MAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// **`main` is running and nothing else on this thread is waiting**
/// ([ADR-263](../../../../docs/specification/adr/adr-263.md) D2, its half that
/// is about tasks).
///
/// `true` only inside `main`'s own poll, with no task of this thread's queue
/// started and unfinished. A task's poll answers `false`, and so does every
/// thread of the pool: neither is `main`. That is the conservative side by
/// construction - a task on the pool reads through the runtime as before,
/// which costs that read the hand-off and never costs anything its overlap.
pub(crate) fn main_alone() -> bool {
    POLLING_MAIN.with(std::cell::Cell::get)
        && STARTED.with(|started| started.try_borrow().is_ok_and(|queue| queue.is_empty()))
}

/// Sets [`POLLING_MAIN`] for one poll of `main`, and puts back what was there,
/// on the way out and on an unwind alike.
struct PollingMain(bool);

impl PollingMain {
    fn enter() -> PollingMain {
        PollingMain(POLLING_MAIN.with(|polling| polling.replace(true)))
    }
}

impl Drop for PollingMain {
    fn drop(&mut self) {
        POLLING_MAIN.with(|polling| polling.set(self.0));
    }
}

/// Start a task on **this** thread's queue. It runs whether or not anybody
/// joins it (D5).
///
/// `user-pool = 1`'s half, and the one the emitter names there. A task
/// started here is polled by the `block_on` on this thread and by nothing else,
/// which is why it needs no `Send`: nothing it holds ever crosses.
pub fn start(future: impl Future<Output = ()> + 'static) {
    let queued = Queued {
        task: Box::pin(future),
        alarm: Alarm::woken(),
    };
    STARTED.with(|started| started.borrow_mut().started.push_back(queued));
}

/// Start a task on the **pool**, where another thread may pick it up
/// ([ADR-055](../../../../docs/specification/adr/adr-055.md) §6 step 1's `yes`
/// half).
///
/// The `Send` bound is §2 D6, and it is here rather than on [`start`] because
/// the two are different lowerings of one Nikaia line: the emitter writes this
/// one at a `user-pool` above 1 and that one at `no`, so a program at the
/// default is never asked for a property its setting does not need
/// ([ADR-312](../../../../docs/specification/adr/adr-312.md) D9 is the same
/// shape — at one user thread a `Shared` is a plain count, and it could not be
/// if every task had to be `Send`).
///
/// **With no pool the task runs on this thread**: at `user-pool = 1` the
/// program's own thread is the executor, and the task goes on its queue in the
/// order a run at `no` gives it
/// ([ADR-threads-v3](../../../../docs/specification/adr/adr-threads-v3.md)
/// D6); a runtime a test harness started as `Sequential` is the same. Where
/// there is to be a pool, the first task to get here starts it (D2).
pub fn start_on_pool(future: impl Future<Output = ()> + Send + 'static) {
    match crate::rt::handle().pool_for_tasks() {
        Some(pool) => pool.start_task(future),
        None => start(future),
    }
}

/// **Start a task on the pool that runs on one worker to its end** (#2830):
/// `make` crosses, the future it builds does not, so the future need not be
/// `Send`. What the emitter writes for a task at `yes`, since a task's body
/// may hold a group, and a group stays on its thread (ADR-async-v7 D20).
/// With no pool, as [`start_on_pool`], the task runs on this thread.
pub fn start_on_pool_pinned<F: Future<Output = ()> + 'static>(
    make: impl FnOnce() -> F + Send + 'static,
) {
    match crate::rt::handle().pool_for_tasks() {
        Some(pool) => pool.start_on_pool_pinned(make),
        None => start(make()),
    }
}

/// **A call that cannot pause, driven where no `.await` can be written**
/// ([ADR-288](../../../../docs/specification/adr/adr-288.md) D31).
///
/// A function written `sync(f)` is lowered as the `async fn` its body is: `f`
/// may pause. A caller that is itself `sync`, and hands it a lambda that does
/// not pause, has been told by the checker that the call cannot pause - so the
/// future is ready the first time it is asked, and this asks once, with a waker
/// nothing will ever use. A future that is not ready is this compiler having
/// allowed a pause it said could not happen, and that is an abort with the
/// sentence that says so rather than a hang.
#[track_caller]
pub fn settled<T>(future: impl Future<Output = T>) -> T {
    let mut future = std::pin::pin!(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match future.as_mut().poll(&mut context) {
        std::task::Poll::Ready(value) => value,
        std::task::Poll::Pending => panic!(
            "a call the compiler proved cannot pause paused (a `sync(f)` function handed \
             a lambda that does not pause) - this is a Nikaia compiler bug"
        ),
    }
}

/// Drive `future` to its value, running every started task in between.
///
/// **The one place a Nikaia program's `main` is driven**
/// ([ADR-303](../../../../docs/specification/adr/adr-303.md) D4 says where it is
/// called from). Nothing else blocks: a pause inside the program is a
/// `Poll::Pending` that comes back here.
///
/// A task that is not ready and a `main` that is not ready mean there is nothing
/// to do on this thread, and the work that will wake either of them is the
/// runtime's I/O - which is on a thread of its own and already running. So the
/// wait is a park, and the I/O worker's reply is what ends it.
pub fn block_on<T>(future: impl Future<Output = T>) -> T {
    let mut main = std::pin::pin!(future);
    // **`main`'s value, held rather than returned** (ADR-055 D5).
    //
    // *"A task nobody joins still runs"* is what a program of one `spawn`
    // needs - Part I 8.2's own example keeps no handle - and returning here the
    // moment `main` is ready would have made that sentence false: the task
    // would be a future in a queue nobody polls again. So the value waits until
    // the queue is empty, and until then this loop is the tasks' turn.
    let mut outcome: Option<T> = None;
    // **The drain's deadline** ([ADR-297](../../../../docs/specification/adr/adr-297.md)
    // D5), started when `main`'s value arrives and not before: what it bounds is
    // the wait for the tasks nobody joined, and `main` itself may legitimately
    // run for as long as it likes.
    // Read when the drain begins, not here: asking starts the runtime, which
    // a `main` that never needs it does not (ADR-303 D4 as amended,
    // supervisor, 2026-12-06).
    let deadline = || crate::rt::handle().config().cleanup_deadline;
    let mut draining_since: Option<std::time::Instant> = None;
    let alarm = Alarm::woken();
    let waker = waker_for(alarm.clone());
    let mut context = Context::from_waker(&waker);
    // **The completion count everything here was last polled against.** An I/O
    // future stores no waker, so what says *poll everyone again* is this count
    // moving — which the park below says too, and could not say about a
    // completion that landed before the round it would have waited in.
    let mut polled_at = crate::rt::io::generation();

    loop {
        // **Read before polling, and that ordering is the correctness.** An I/O
        // completion that arrives between the poll below and the park at the
        // bottom has already moved this count, so the park returns at once
        // rather than waiting for a wake that has already happened
        // (`rt::io::generation`).
        let generation = crate::rt::io::generation();

        // **A completion that landed before this round is one everybody has to
        // hear about.** The park rings every alarm when it *waits* for one and
        // gets it; it cannot ring them for one that had already arrived, and a
        // task whose future stores no waker then has a clear alarm and is never
        // polled again — so `block_on`'s drain waits out the whole
        // `cleanup-deadline` and abandons a task whose answer was already in
        // its channel ([ADR-055](../../../../docs/specification/adr/adr-055.md)
        // D5 says it runs, and it did not).
        if generation != polled_at {
            polled_at = generation;
            alarm.ring();
            ring_every_task();
        }

        if outcome.is_none() && alarm.take() {
            let polled = {
                let _main = PollingMain::enter();
                main.as_mut().poll(&mut context)
            };
            if let Poll::Ready(value) = polled {
                outcome = Some(value);
            }
        }

        // **Every task that says it is ready, once round** (`run_round`).
        let progressed = run_round(|| {}, || false);

        // **`main` is done and so is every task it started.** The one place
        // this returns without a word.
        //
        // *Every* task: at a `user-pool` above 1 a `spawn` goes to the pool
        // rather than to this queue, and D5's *"a task nobody joins still
        // runs"* is the same promise there. So the drain below waits for both,
        // and the number it reports is both.
        let on_the_pool = crate::rt::started()
            .and_then(|runtime| runtime.user_pool())
            .map(|pool| pool.live())
            .unwrap_or(0)
            // …and a body handed to the pool by `task::on_pool`, whose wake
            // comes from a thread of the pool and not from the I/O.
            + crate::task::in_flight();
        let waiting = STARTED.with(|started| started.borrow().len()) + on_the_pool;
        if outcome.is_some() {
            // **The cleanups nobody will settle go first**
            // ([ADR-297](../../../../docs/specification/adr/adr-297.md) D5):
            // a cancelled task's, and one that died after a task's last
            // settle point. They are started here as tasks of this thread,
            // so the drain below waits for them under the same deadline.
            if crate::cleanup::start_orphans() > 0 {
                continue;
            }
            if waiting == 0 {
                return outcome.take().expect("checked just above");
            }
            // **D5's drain, bounded.** `"0"` disables draining, which is that
            // decision's own word for it - so a program configured that way
            // leaves the moment `main` is done and its unjoined tasks do not
            // finish. Otherwise the clock starts here.
            if deadline().is_zero() {
                return outcome.take().expect("checked just above");
            }
            let since = *draining_since.get_or_insert_with(std::time::Instant::now);
            if since.elapsed() >= deadline() {
                // **A cleanup the deadline cut off is a failure of the
                // program**, and each is named
                // ([ADR-297](../../../../docs/specification/adr/adr-297.md)
                // D5, ADR-297 D7 and D8): exit 70, on the panic path.
                let cut = crate::cleanup::unfinished();
                if !cut.is_empty() {
                    crate::rt::cleanups_expired(&cut, deadline());
                }
                // D5: the remainder are abandoned, and the program says so
                // rather than exiting quietly. A task has no name to give, so
                // what is named is how many and what the bound was.
                eprintln!(
                    "nikaia: {waiting} background task(s) did not finish within the \
                     {}s cleanup deadline and were abandoned",
                    deadline().as_secs_f64()
                );
                return outcome.take().expect("checked just above");
            }
        }

        // Something moved, so `main` may be able to move with it: ring its
        // alarm and go round. A task that made progress is the only thing on
        // this thread that could have changed what `main` is waiting for.
        if progressed {
            alarm.ring();
            continue;
        }
        // Or `main` was woken while the tasks were being polled - by a task
        // filling the slot it is waiting on, which is exactly what a `.join()`
        // is. **Only while `main` is still running**: once its value is in,
        // nothing takes its alarm at the top of the round, and asking it here
        // would go round for ever without reaching the park below - where
        // the clock a sleeping task waits for is read (ADR-297 D5 found it: an
        // adopted cleanup that sleeps waited out the whole deadline).
        if outcome.is_none() && alarm.take() {
            alarm.ring();
            continue;
        }

        // **Nothing on this thread can move**, so what will move is the I/O -
        // the kernel's completion queue, or an I/O worker, which is a thread of
        // its own and already running
        // ([ADR-303](../../../../docs/specification/adr/adr-303.md) D4). This is
        // the **one place in the program that parks**, which is what makes a
        // `std` read a suspension point: the thread is given up here and
        // nowhere else, so every other task has already had its turn.
        //
        // `generation` was read at the top of this round, before anything was
        // polled - so a completion that arrived while the tasks were being
        // polled is already accounted for and this returns immediately.
        // While draining, the park takes what is left of the deadline with it:
        // a worker that never answers must not become a program that never
        // exits (D5).
        let left = draining_since.map(|since| deadline().saturating_sub(since.elapsed()));

        // **Something is waiting for the clock rather than for a completion**
        // ([ADR-150](../../../../docs/specification/adr/adr-150.md) D1): a
        // `sleep` leaves the time it wants in `rt::timer`, and the park below
        // has nothing to wait for on its own account — `park_for` would answer
        // *nothing is outstanding* and this loop would either spin or call a
        // future that behaved correctly a defect.
        //
        // So the wait is the timer's, bounded by the nearer of the two bounds
        // there are, and every alarm is rung afterwards for the reason the I/O
        // path rings them: which future the clock was for is not something the
        // executor knows.
        if let Some(when) = crate::rt::timer::taken() {
            let rest = when.saturating_duration_since(std::time::Instant::now());
            let bound = |rest: std::time::Duration| match left {
                Some(drain) => drain.min(rest),
                None => rest,
            };
            if !rest.is_zero() {
                // **In the I/O where there is I/O and this thread drives it**,
                // because a completion the kernel has already accepted is only
                // reaped by whoever is in the ring - and with tasks on the pool
                // that thread is the pilot rather than this one.
                let moved =
                    on_the_pool == 0 && crate::rt::io::park_for(generation, Some(bound(rest)));
                if !moved {
                    // Either there was nothing to park in, or the park gave up
                    // early. What is left of the span is waited out on the
                    // bell, which every wake rings.
                    let rest = when.saturating_duration_since(std::time::Instant::now());
                    if !rest.is_zero() {
                        crate::rt::io::wait_for_bell(generation, Some(bound(rest)));
                    }
                }
            }
            alarm.ring();
            ring_every_task();
            continue;
        }
        // **At `yes`, with tasks on the pool, this thread waits on the bell and
        // not in the I/O**, because the pool's pilot has the I/O and exactly
        // one thread may. On the completion path that is not a preference: a
        // thread inside `io_uring_enter` is woken by the kernel alone, so a
        // task filling the slot `main` is joining would never reach it. Every
        // wake that matters rings the bell — a completion, a `Slot` filled, a
        // task finishing — so this is the same wait through one door.
        //
        // With **no** live pool task there is no pilot, and `main` is the only
        // thread that can drive the I/O, so it takes the park itself. Nothing
        // can add a task in between: at `yes` a `spawn` is written by `main`
        // or by a task, and here there is neither running.
        if on_the_pool > 0 {
            if crate::rt::io::wait_for_bell(generation, Some(left.unwrap_or(SLICE).min(SLICE))) {
                alarm.ring();
                ring_every_task();
            }
            continue;
        }
        if crate::rt::io::park_for(generation, left) {
            // **The I/O moved, so everything gets another turn.** Which task
            // was waiting for *this* completion is not something the executor
            // knows: an I/O future stores no waker, because the executor is the
            // only thing on this thread that parks and it parks in the I/O
            // (`rt::io::Reading`). So the answer to "who should be polled now"
            // is everyone, which at one thread is a handful of futures and one
            // `main`.
            alarm.ring();
            ring_every_task();
            continue;
        }
        // **Or the park gave up because the drain's deadline ran out**
        // ([ADR-297](../../../../docs/specification/adr/adr-297.md) D5): an
        // I/O operation that never answers (a FIFO nobody writes to) is what
        // the deadline bounds, and the round above abandons it and says so.
        // It is no future without a waker, so it must not reach the panic.
        if draining_since.is_some_and(|since| since.elapsed() >= deadline()) {
            continue;
        }

        // **There was no I/O to wait for either.** A future returned `Pending`
        // without arranging for its waker to be called, which is a defect in
        // `std` - and a hang is the worst way to report one.
        if waiting == 0 {
            // `main` alone, and nothing exists that could wake it. Poll once
            // more rather than park: the cheapest way to be wrong here is to
            // spin one extra round, and the most expensive is to hang.
            alarm.ring();
            continue;
        }
        panic!(
            "the runtime has {waiting} task(s) waiting, and neither the tasks nor the \
             I/O can move. This is a defect in nikaia-std: a future returned \
             `Pending` without arranging for its waker to be called (ADR-055 §6)."
        );
    }
}

/// The value a task hands back, and whether it is there yet.
///
/// **A slot with a waker in it**, which is what makes a `.join()` a suspension
/// point rather than a wait: the task fills it and wakes whoever asked.
pub struct Slot<T> {
    inner: Mutex<Inner<T>>,
}

struct Inner<T> {
    value: Option<T>,
    waiting: Option<Waker>,
    /// **What the task panicked with**, where it did
    /// ([ADR-net-serve-v1](../../../../docs/specification/adr/adr-net-serve-v1.md) D12): there is no
    /// value coming, and a `join` says so.
    panicked: Option<crate::task::Crashed>,
    /// **What the task still held outside its block as it ended**
    /// (ADR-327 D9): its value's deep size, which the joiner takes over.
    size: usize,
}

/// **A handle to the runtime's own bookkeeping** (ADR-327 D9): a task's
/// slot or its cancel flag, made outside every block (`TaskHandle::start`)
/// and freed outside every block too, so the task, its starter or its joiner,
/// whichever lets go last, takes no weight of it.
pub struct Uncounted<A>(Option<A>);

impl<A> Uncounted<A> {
    pub fn new(held: A) -> Uncounted<A> {
        Uncounted(Some(held))
    }
}

impl<A> std::ops::Deref for Uncounted<A> {
    type Target = A;

    fn deref(&self) -> &A {
        self.0.as_ref().expect("held until dropped")
    }
}

impl<A: Clone> Clone for Uncounted<A> {
    fn clone(&self) -> Uncounted<A> {
        Uncounted(self.0.clone())
    }
}

impl<A> Drop for Uncounted<A> {
    fn drop(&mut self) {
        let _outside = crate::block::outside();
        drop(self.0.take());
    }
}

impl<T> Slot<T> {
    pub fn empty() -> Uncounted<Arc<Slot<T>>> {
        Uncounted::new(Arc::new(Slot {
            inner: Mutex::new(Inner {
                value: None,
                waiting: None,
                panicked: None,
                size: 0,
            }),
        }))
    }

    /// Put the value in and wake whoever is waiting for it.
    pub fn fill(&self, value: T) {
        self.fill_sized(value, 0);
    }

    /// [`fill`](Slot::fill), with what the ended task held outside its block
    /// (ADR-327 D9): the joiner's account takes it at the join.
    pub fn fill_sized(&self, value: T, size: usize) {
        let waiting = {
            let mut inner = self.inner.lock().expect("the slot's lock");
            inner.value = Some(value);
            inner.size = size;
            inner.waiting.take()
        };
        // Outside the lock: a waker may poll, and polling may reach for this
        // slot again.
        if let Some(waker) = waiting {
            waker.wake();
        }
        // **And the bell, for the thread that is not on this one.** At
        // a `user-pool` above 1 a task fills its slot on a pool thread while
        // whoever joined it waits on the main one, and the waker above rings an
        // alarm nobody is reading — the wait is on the bell. Ringing it here is
        // what makes `.join()` a suspension point across a thread and not only
        // across a task.
        //
        // At `no` this is a counter and a `notify_all` nobody is waiting on,
        // which costs a lock the program was already going to take.
        crate::rt::ring_the_bell();
    }

    /// **The task panicked**, so no value is coming: whoever joins it is told
    /// (ADR-net-serve-v1 D12).
    pub fn fail(&self, crashed: crate::task::Crashed) {
        let waiting = {
            let mut inner = self.inner.lock().expect("the slot's lock");
            inner.panicked = Some(crashed);
            inner.waiting.take()
        };
        if let Some(waker) = waiting {
            waker.wake();
        }
        crate::rt::ring_the_bell();
    }

    pub(crate) fn take(&self, context: &mut Context<'_>) -> Poll<Result<T, crate::task::Crashed>> {
        let mut inner = self.inner.lock().expect("the slot's lock");
        // **A task that panicked has no value**, and the joiner is told so
        // with an error it may catch (ADR-328 D8).
        if let Some(crashed) = inner.panicked.take() {
            return Poll::Ready(Err(crashed));
        }
        match inner.value.take() {
            Some(value) => {
                let size = std::mem::take(&mut inner.size);
                drop(inner);
                // **The joiner takes the value's deep size** (ADR-327 D9), and
                // panics where it does not fit (decision (c)).
                crate::block::received(size);
                Poll::Ready(Ok(value))
            }
            None => {
                inner.waiting = Some(context.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// Awaiting a [`Slot`].
pub struct Waiting<T> {
    slot: Uncounted<Arc<Slot<T>>>,
}

impl<T> Waiting<T> {
    pub fn on(slot: Uncounted<Arc<Slot<T>>>) -> Waiting<T> {
        Waiting { slot }
    }
}

impl<T> Future for Waiting<T> {
    type Output = Result<T, crate::task::Crashed>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        self.slot.take(context)
    }
}

// --- A stepper: tasks run one tick at a time (ADR-steps-v1) ----------------

/// **The tasks a program runs one step at a time**, the platform half of
/// `task::Steps` (ADR-steps-v1 D2, D3, D9; ADR-platform-layer-v1): it holds
/// the tasks started `on:` it and polls the ready ones once, on the thread
/// that calls [`Stepper::tick`], never on the pool. It also keeps the game
/// clock's reading and the times its sleepers wait for, which it only stores:
/// what moves them is Nikaia (`task.nika`).
///
/// A handle, shared by its clones: `task::Steps` and every `task::StepClock`
/// of it hold one.
#[derive(Clone)]
pub struct Stepper(std::rc::Rc<Stepped>);

/// A stepper's task: its body, which ends with the failure's message or none.
type Stepping = Pin<Box<dyn Future<Output = Option<crate::block::Text>>>>;

struct Stepped {
    /// The tasks by number; `None` once one ended, or while it is polled.
    tasks: RefCell<Vec<Option<Stepping>>>,
    /// The tasks woken, in the order they woke (D2).
    woken: Arc<Mutex<VecDeque<usize>>>,
    /// The tasks that gave their turn up with `task::yield()` (D4): ready at
    /// the next tick.
    yielded: RefCell<Vec<usize>>,
    /// The tasks started and not ended.
    live: std::cell::Cell<i64>,
    /// The game time since the stepper was made (D6).
    now: std::cell::Cell<std::time::Duration>,
    /// The game times sleepers wait for (D6, D8), soonest first.
    sleepers: RefCell<std::collections::BinaryHeap<std::cmp::Reverse<std::time::Duration>>>,
}

/// **What one tick did** (ADR-steps-v1 D2, `task::TickReport`): the tasks
/// that ran, those that ended, those still waiting after it, and the
/// messages of the failures that arrived in it.
#[derive(Debug, Clone, PartialEq)]
pub struct TickReport {
    pub ran: i64,
    pub ended: i64,
    pub waiting: i64,
    pub failures: crate::block::names::Vec<crate::block::Text>,
}

/// The waker of one stepper task: it queues the task's number once.
struct StepWake {
    task: usize,
    woken: Arc<Mutex<VecDeque<usize>>>,
    queued: AtomicBool,
}

impl std::task::Wake for StepWake {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if !self.queued.swap(true, Ordering::AcqRel)
            && let Ok(mut woken) = self.woken.lock()
        {
            woken.push_back(self.task);
        }
    }
}

thread_local! {
    /// Whether this thread is polling a stepper's task right now, and whether
    /// that task called `task::yield()` in this poll (ADR-steps-v1 D4).
    static STEPPING: std::cell::Cell<(bool, bool)> = const { std::cell::Cell::new((false, false)) };
}

/// **`task::yield()` inside a stepper's task** (ADR-steps-v1 D4): `true`
/// where the poll running now is a stepper's, which then puts the task
/// behind this tick, to run at the next one, instead of waking it.
pub(crate) fn yielded_to_next_tick() -> bool {
    STEPPING.with(|s| {
        let (stepping, _) = s.get();
        if stepping {
            s.set((true, true));
        }
        stepping
    })
}

impl Default for Stepper {
    fn default() -> Stepper {
        Stepper::new()
    }
}

impl std::fmt::Debug for Stepper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Stepper({} live)", self.0.live.get())
    }
}

impl PartialEq for Stepper {
    fn eq(&self, other: &Stepper) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Stepper {
    /// A stepper with no task, its game clock at zero.
    pub fn new() -> Stepper {
        Stepper(std::rc::Rc::new(Stepped {
            tasks: RefCell::new(Vec::new()),
            woken: Arc::new(Mutex::new(VecDeque::new())),
            yielded: RefCell::new(Vec::new()),
            live: std::cell::Cell::new(0),
            now: std::cell::Cell::new(std::time::Duration::ZERO),
            sleepers: RefCell::new(std::collections::BinaryHeap::new()),
        }))
    }

    /// **Starts `body` on the stepper**: ready, it runs at the next tick
    /// (ADR-steps-v1 D1, D2). Its output is its failure's message, or none.
    /// The task's number, which [`Stepper::running`] and [`Stepper::forget`]
    /// take.
    pub fn start(&self, body: impl Future<Output = Option<crate::block::Text>> + 'static) -> usize {
        let mut tasks = self.0.tasks.borrow_mut();
        let number = tasks.len();
        tasks.push(Some(Box::pin(body)));
        drop(tasks);
        self.0.live.set(self.0.live.get() + 1);
        self.wake(number);
        number
    }

    /// Whether the task `number` has not ended (outside a tick, where none is
    /// being polled).
    pub fn running(&self, number: usize) -> bool {
        self.0
            .tasks
            .borrow()
            .get(number)
            .is_some_and(Option::is_some)
    }

    /// **Takes the task `number` off the stepper**, unfinished: its group
    /// left early (ADR-steps-v1 D8), so it never runs again; its body is
    /// dropped here, while what it borrows still lives.
    pub fn forget(&self, number: usize) {
        let taken = self
            .0
            .tasks
            .borrow_mut()
            .get_mut(number)
            .and_then(Option::take);
        if taken.is_some() {
            self.0.live.set(self.0.live.get() - 1);
        }
        drop(taken);
    }

    /// Queues the task `number` to run at the next tick, as its waker would.
    pub fn wake(&self, number: usize) {
        if let Ok(mut woken) = self.0.woken.lock() {
            woken.push_back(number);
        }
    }

    /// **One tick** (ADR-steps-v1 D2, D3, D4): the tasks that yielded at the
    /// last tick are ready again; every ready task is polled, in the order it
    /// became ready, until each waits or ends, a task woken in the tick
    /// running in it.
    pub fn tick(&self) -> TickReport {
        let yielded = std::mem::take(&mut *self.0.yielded.borrow_mut());
        if let Ok(mut woken) = self.0.woken.lock() {
            woken.extend(yielded);
        }
        let mut ran = std::collections::BTreeSet::new();
        let mut ended = 0;
        let mut failures = crate::block::names::Vec::new();
        loop {
            let next = self.0.woken.lock().ok().and_then(|mut w| w.pop_front());
            let Some(number) = next else { break };
            let taken = self
                .0
                .tasks
                .borrow_mut()
                .get_mut(number)
                .and_then(Option::take);
            let Some(mut task) = taken else { continue };
            let wake = Arc::new(StepWake {
                task: number,
                woken: self.0.woken.clone(),
                queued: AtomicBool::new(false),
            });
            let waker = Waker::from(wake.clone());
            let mut context = Context::from_waker(&waker);
            let before = STEPPING.with(|s| s.replace((true, false)));
            let polled = task.as_mut().poll(&mut context);
            let (_, gave_up) = STEPPING.with(|s| s.replace(before));
            ran.insert(number);
            match polled {
                Poll::Ready(failure) => {
                    ended += 1;
                    self.0.live.set(self.0.live.get() - 1);
                    if let Some(message) = failure {
                        failures.push(message);
                    }
                }
                Poll::Pending => {
                    self.0.tasks.borrow_mut()[number] = Some(task);
                    if gave_up {
                        // Marked queued, so a wake before the next tick does
                        // not run it in this one too.
                        wake.queued.store(true, Ordering::Release);
                        self.0.yielded.borrow_mut().push(number);
                    }
                }
            }
        }
        TickReport {
            ran: ran.len() as i64,
            ended,
            waiting: self.0.live.get(),
            failures,
        }
    }

    /// The tasks started on the stepper and not ended.
    pub fn live(&self) -> i64 {
        self.0.live.get()
    }

    /// The game time since the stepper was made (ADR-steps-v1 D6).
    pub fn now(&self) -> std::time::Duration {
        self.0.now.get()
    }

    /// Sets the game time; `advance` decides by how much (ADR-steps-v1 D6).
    pub fn set_now(&self, now: std::time::Duration) {
        self.0.now.set(now);
    }

    /// Keeps `until`, the game time a sleeper waits for (ADR-steps-v1 D6, D8).
    pub fn note_sleeper(&self, until: std::time::Duration) {
        self.0.sleepers.borrow_mut().push(std::cmp::Reverse(until));
    }

    /// The soonest game time a sleeper still waits for, later than now, or
    /// none (ADR-steps-v1 D8); the times already reached are dropped.
    pub fn next_sleeper(&self) -> Option<std::time::Duration> {
        let now = self.0.now.get();
        let mut sleepers = self.0.sleepers.borrow_mut();
        while let Some(std::cmp::Reverse(until)) = sleepers.peek().copied() {
            if until > now {
                return Some(until);
            }
            sleepers.pop();
        }
        None
    }
}
