//! The hand-over itself (see the crate's documentation). Its own module, so
//! the Loom model compiles this very source against Loom's primitives
//! (`tests/loom.rs`) while Loom stays a dev-dependency of that build.

use super::run;
use super::sync::{Arc, AtomicUsize, Mutex, Ordering, UnsafeCell, locked};
use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

/// A [`Runnable`] exists: queued on the pool, or about to be polled.
const SCHEDULED: usize = 1;
/// A thread polls the future now.
const RUNNING: usize = 2;
/// The future is dropped, and its value or its cancel is in the landing.
const DONE: usize = 4;
/// The group cancelled the task.
const CANCELLED: usize = 8;

/// The task ended by its group's cancel before it had a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cancelled;

/// Where the task's end arrives, and who waits for it.
struct Landing<T> {
    value: Option<Result<T, Cancelled>>,
    waker: Option<Waker>,
}

/// One handed-over task.
///
/// `future` is touched only by the holder of the token: the thread that
/// moved the state out of idle by setting `SCHEDULED` (a [`Runnable`], or a
/// cancel that found the task paused), and only until it clears the bit or
/// sets `DONE`.
struct Shared<F: Future> {
    state: AtomicUsize,
    future: UnsafeCell<Option<F>>,
    landing: Arc<Mutex<Landing<F::Output>>>,
    schedule: Box<dyn Fn(Runnable) + Send + Sync>,
}

/// The task's shared state, carried to another thread.
struct Moving<F: Future>(Arc<Shared<F>>);

// SAFETY: the license of `hand_over`: the checker proved the future and its
// value share nothing with what stays behind (no borrow, no holder of a
// plain-counted value outside it), so every thread that touches them does so
// alone; the token (`SCHEDULED` / `RUNNING`, changed only by compare-and-swap
// with acquire and release) orders one thread's polls before the next's.
unsafe impl<F: Future> Send for Moving<F> {}

/// The right to poll a task once: exactly one exists while it is scheduled.
/// The pool calls [`Runnable::run`]; one dropped unrun drops its hold on the
/// task, and the task with the last hold.
pub struct Runnable(Box<dyn FnOnce() + Send>);

impl Runnable {
    /// Polls the task once, in its own run (`run::current`, with `guard`).
    pub fn run(self) {
        (self.0)()
    }
}

impl core::fmt::Debug for Runnable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Runnable")
    }
}

/// The group's side of a handed-over task: its value, waited for as a
/// future on the group's thread, and its cancel. Dropped, it cancels.
pub struct Join<T> {
    landing: Arc<Mutex<Landing<T>>>,
    cancel: Box<dyn Fn()>,
    run: run::RunId,
}

impl<T> Join<T> {
    /// Cancels the task: paused, its future is dropped here at once; queued
    /// or polled, by the thread that holds it, before that thread polls it
    /// again. The join then ends with [`Cancelled`], unless the value came
    /// first.
    pub fn cancel(&self) {
        (self.cancel)()
    }

    /// The moved task's run, which the values it takes along are marked
    /// with before its first poll (test builds, `run`).
    pub fn run(&self) -> run::RunId {
        self.run
    }
}

impl<T> Future for Join<T> {
    type Output = Result<T, Cancelled>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut landing = locked(&self.landing);
        match landing.value.take() {
            Some(end) => Poll::Ready(end),
            None => {
                landing.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

impl<T> Drop for Join<T> {
    fn drop(&mut self) {
        (self.cancel)()
    }
}

impl<T> core::fmt::Debug for Join<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Join").field("run", &self.run).finish()
    }
}

/// **Hands `future` over to the pool**: the returned [`Runnable`] polls it
/// on whichever thread runs it, every wake-up schedules it again through
/// `schedule`, and the [`Join`] gets its value on the group's thread. The
/// first poll waits until the caller passes the runnable to the pool, so the
/// values the task takes along can be marked with [`Join::run`] first.
///
/// # Safety
///
/// `future`, and the value it ends with, **share nothing** with any code
/// that may run on another thread meanwhile: they borrow nothing, and every
/// holder of each plain-counted value they hold (an `Rc`, Nikaia's plain
/// count, ADR-037 D7) is inside them. Nikaia's checker proves it per `async`
/// task (#1232): no borrow; no plain-counted value of which a holder stays
/// outside, through a binding kept back, a `keep`, a lock, a `dyn` or a
/// container shared with a sibling. A value taken along whole, or one with
/// an atomic count, is fine. The task may then be polled, woken, dropped
/// and its value read on different threads, one at a time.
pub unsafe fn hand_over<F>(
    future: F,
    schedule: impl Fn(Runnable) + Send + Sync + 'static,
) -> (Runnable, Join<F::Output>)
where
    F: Future + 'static,
    F::Output: 'static,
{
    let landing = Arc::new(Mutex::new(Landing {
        value: None,
        waker: None,
    }));
    let shared = Arc::new(Shared {
        state: AtomicUsize::new(SCHEDULED),
        future: UnsafeCell::new(Some(future)),
        landing: landing.clone(),
        schedule: Box::new(schedule),
    });
    let run = run_of(&shared);
    let theirs = Moving(shared.clone());
    let join = Join {
        landing,
        cancel: Box::new(move || cancel(&theirs.0)),
        run,
    };
    (runnable(shared), join)
}

/// The run of the task `shared`.
fn run_of<F: Future>(shared: &Shared<F>) -> run::RunId {
    run::of_task(shared as *const Shared<F> as usize)
}

/// The token of `shared`, as the pool's job.
fn runnable<F: Future + 'static>(shared: Arc<Shared<F>>) -> Runnable
where
    F::Output: 'static,
{
    let moving = Moving(shared);
    Runnable(Box::new(move || {
        let moving = moving;
        poll_once(moving.0)
    }))
}

/// Drops the future, in place. The caller holds the token.
/// The task's future is dropped in the task's own run (with `guard`),
/// whichever thread drops it.
fn drop_future<F: Future>(shared: &Shared<F>) {
    #[cfg(feature = "guard")]
    let _run = run::enter(run_of(shared));
    // SAFETY: the caller holds the token, so no other thread touches the
    // future; dropping in place keeps the pin's promise.
    shared.future.with_mut(|future| unsafe { *future = None });
}

/// Writes the task's end into its landing and wakes the group, then marks
/// the task done. The caller holds the token and dropped the future.
fn finish<F: Future>(shared: &Shared<F>, end: Result<F::Output, Cancelled>) {
    let waker = {
        let mut landing = locked(&shared.landing);
        landing.value = Some(end);
        landing.waker.take()
    };
    shared.state.fetch_or(DONE, Ordering::AcqRel);
    if let Some(waker) = waker {
        waker.wake();
    }
}

/// One poll by the holder of the token.
fn poll_once<F: Future + 'static>(shared: Arc<Shared<F>>)
where
    F::Output: 'static,
{
    let mut state = shared.state.load(Ordering::Acquire);
    loop {
        let next = (state & !SCHEDULED) | RUNNING;
        match shared
            .state
            .compare_exchange(state, next, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => break,
            Err(now) => state = now,
        }
    }
    if state & CANCELLED != 0 {
        drop_future(&*shared);
        finish(&*shared, Err(Cancelled));
        return;
    }
    let waker = waker_of(&shared);
    let mut cx = Context::from_waker(&waker);
    let polled = {
        #[cfg(feature = "guard")]
        let _run = run::enter(run_of(&shared));
        // SAFETY: the token is held (`RUNNING`), so this thread alone
        // touches the future; it lives in the shared state behind an `Arc`
        // and is never moved until it is dropped in place, so pinning it
        // holds.
        shared.future.with_mut(|future| unsafe {
            match &mut *future {
                Some(future) => Pin::new_unchecked(future).poll(&mut cx),
                None => Poll::Pending,
            }
        })
    };
    if let Poll::Ready(value) = polled {
        drop_future(&*shared);
        finish(&*shared, Ok(value));
        return;
    }
    let mut state = shared.state.load(Ordering::Acquire);
    loop {
        if state & CANCELLED != 0 {
            drop_future(&*shared);
            finish(&*shared, Err(Cancelled));
            return;
        }
        let next = state & !RUNNING;
        match shared
            .state
            .compare_exchange(state, next, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => break,
            Err(now) => state = now,
        }
    }
    if state & SCHEDULED != 0 {
        // Woken while it ran: the waker left the token to this thread.
        let again = runnable(shared.clone());
        (shared.schedule)(again);
    }
}

/// Schedules the task, unless it is scheduled, running (its poller then
/// schedules it) or done.
fn wake<F: Future + 'static>(shared: &Arc<Shared<F>>)
where
    F::Output: 'static,
{
    let mut state = shared.state.load(Ordering::Acquire);
    loop {
        if state & (DONE | SCHEDULED) != 0 {
            return;
        }
        match shared.state.compare_exchange(
            state,
            state | SCHEDULED,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => break,
            Err(now) => state = now,
        }
    }
    if state & RUNNING == 0 {
        (shared.schedule)(runnable(shared.clone()));
    }
}

/// The group's cancel.
fn cancel<F: Future>(shared: &Shared<F>) {
    let mut state = shared.state.load(Ordering::Acquire);
    loop {
        if state & (DONE | CANCELLED) != 0 {
            return;
        }
        let idle = state & (SCHEDULED | RUNNING) == 0;
        let next = if idle {
            state | CANCELLED | SCHEDULED
        } else {
            state | CANCELLED
        };
        match shared
            .state
            .compare_exchange(state, next, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) if idle => {
                // Paused: this thread took the token, and drops the future.
                drop_future(shared);
                finish(shared, Err(Cancelled));
                return;
            }
            Ok(_) => return,
            Err(now) => state = now,
        }
    }
}

/// A waker of the task, holding it alive.
fn waker_of<F: Future + 'static>(shared: &Arc<Shared<F>>) -> Waker
where
    F::Output: 'static,
{
    let data = Arc::into_raw(shared.clone()) as *const ();
    // SAFETY: `data` is a strong hold on the shared state, which the vtable
    // below takes over: cloning adds a hold, waking or dropping gives one up.
    unsafe { Waker::from_raw(RawWaker::new(data, vtable::<F>())) }
}

/// The waker functions of one task type.
struct Vtable<F>(core::marker::PhantomData<F>);

impl<F: Future + 'static> Vtable<F>
where
    F::Output: 'static,
{
    const OF: RawWakerVTable = RawWakerVTable::new(
        clone_waker::<F>,
        wake_waker::<F>,
        wake_by_ref_waker::<F>,
        drop_waker::<F>,
    );
}

fn vtable<F: Future + 'static>() -> &'static RawWakerVTable
where
    F::Output: 'static,
{
    &Vtable::<F>::OF
}

unsafe fn clone_waker<F: Future + 'static>(data: *const ()) -> RawWaker
where
    F::Output: 'static,
{
    // SAFETY: `data` is a live hold (`waker_of`); this adds one.
    unsafe { Arc::increment_strong_count(data as *const Shared<F>) };
    RawWaker::new(data, vtable::<F>())
}

unsafe fn wake_waker<F: Future + 'static>(data: *const ())
where
    F::Output: 'static,
{
    // SAFETY: `data` is a live hold, given up here.
    let shared = unsafe { Arc::from_raw(data as *const Shared<F>) };
    wake(&shared);
}

unsafe fn wake_by_ref_waker<F: Future + 'static>(data: *const ())
where
    F::Output: 'static,
{
    // SAFETY: `data` is a live hold, kept: the `Arc` is not dropped.
    let shared = core::mem::ManuallyDrop::new(unsafe { Arc::from_raw(data as *const Shared<F>) });
    wake(&shared);
}

unsafe fn drop_waker<F: Future + 'static>(data: *const ())
where
    F::Output: 'static,
{
    // SAFETY: `data` is a live hold, given up here.
    drop(unsafe { Arc::from_raw(data as *const Shared<F>) });
}
