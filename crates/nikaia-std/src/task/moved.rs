//! **A pausing task that shares nothing, polled on the pool as a whole**
//! ([ADR-async-v7](../../../../docs/specification/adr/adr-async-v7.md) D45,
//! #1232).
//!
//! The platform primitive of D45 (ADR-platform-layer-v1 D2): *which* task
//! moves is the checker's decision (`async_pooled`, in Nikaia); this only
//! carries a task the lowering hands it to the pool and its value back. The
//! one licence, that the task's `!Send` future may be polled on other
//! threads one at a time, is `moved_task::hand_over` (ADR-218), Loom-checked
//! there in every interleaving.
//!
//! **Why a driver task.** `moved-task` schedules a task again when its waker
//! is woken. This runtime's own pauses keep no waker: a `sleep` leaves its
//! time in a per-thread cell, an I/O future its place in the ring, and the
//! pool polls every task again when a time comes or a completion arrives
//! (`rt::pool`, "everybody gets another turn"). So the hand-over runs inside
//! one pool task of its own, the *driver*: each poll of it wakes the moved
//! task (a nudge, which schedules it if it is paused) and runs the
//! [`moved_task::Runnable`] that wake made, on the worker that polls the
//! driver. A `sleep` in the moved task then leaves its time on that worker,
//! and the pool takes it as the driver's; a wake-up from a waker that is
//! stored (a channel, a join) reaches the driver through `schedule`.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use super::{InATask, InFlight, PoolCrash, SITE, panicked_at};

/// What the driver and the moved task share: the runnable waiting to be run,
/// the wakers of both sides, and whether the moved task's future is gone.
#[derive(Default)]
pub struct Driving {
    runnable: Mutex<Option<moved_task::Runnable>>,
    /// The driver's waker, as the pool gave it at its last poll.
    driver: Mutex<Option<Waker>>,
    /// The moved task's waker, as `moved-task` gave it at its last poll: the
    /// driver's nudge.
    task: Mutex<Option<Waker>>,
    /// Set where the moved task's future is dropped: its end, or a cancel.
    gone: AtomicBool,
}

fn locked<T>(held: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    held.lock().unwrap_or_else(|e| e.into_inner())
}

impl Driving {
    fn wake_driver(&self) {
        let driver = locked(&self.driver).clone();
        if let Some(driver) = driver {
            driver.wake();
        }
    }
}

/// The moved task's future, as handed over: each poll runs as a task's
/// ([`InATask`]) with a panic caught, so the token `moved-task` holds is
/// never left half-taken and the crash reaches the group as the task's.
/// The lowering only passes it on to `moved_task::hand_over`.
pub struct Polled<F> {
    future: Pin<Box<F>>,
    /// **A block of the task's budget, which goes with it** (ADR-327 D13,
    /// D15), as a body of `on_pool` gets one on its pool thread
    /// (`task::pooled`): put in place on whichever worker polls the task, so
    /// what it holds outside is counted against its budget wherever it runs.
    block: Option<crate::block::Block>,
    driving: Arc<Driving>,
    /// The executor of the group's thread waits on the bell while this is
    /// alive, as for a body of `on_pool` (`task::in_flight`).
    _flight: InFlight,
}

/// What a moved task ends with: its value with what it still holds outside
/// its block (ADR-327 D9), which the group's task takes over where it waits
/// for it; or the crash with its site.
pub struct Ended<T>(Result<(T, usize), PoolCrash>);

/// How the hand-over schedules the moved task: its runnable goes to the
/// driver.
pub type Schedule = Box<dyn Fn(moved_task::Runnable) + Send + Sync + 'static>;

/// The hand-over the lowering writes at the site, inside the `unsafe` whose
/// argument is the checker's proof (ADR-218 D5): `|f, s| unsafe {
/// nikaia_std::moved_task::hand_over(f, s) }`.
pub type Handed<T> = (moved_task::Runnable, moved_task::Join<Ended<T>>);

impl<F: Future> Future for Polled<F> {
    type Output = Ended<F::Output>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        *locked(&self.driving.task) = Some(cx.waker().clone());
        let this = &mut *self;
        let _block = this.block.as_ref().map(crate::block::enter);
        let _task = InATask::enter();
        let future = this.future.as_mut();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| future.poll(cx))) {
            Ok(Poll::Ready(value)) => Poll::Ready(Ended(Ok((value, crate::block::leftover())))),
            Ok(Poll::Pending) => Poll::Pending,
            Err(crash) => Poll::Ready(Ended(Err((crash, SITE.with(|held| held.borrow().clone()))))),
        }
    }
}

impl<F> Drop for Polled<F> {
    fn drop(&mut self) {
        self.driving.gone.store(true, Ordering::Release);
        self.driving.wake_driver();
    }
}

/// The pool task that polls the moved task: `Send`, since it holds only the
/// shared bookkeeping, never the task's future.
struct Driver(Arc<Driving>);

impl Future for Driver {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let driving = &self.0;
        *locked(&driving.driver) = Some(cx.waker().clone());
        if driving.gone.load(Ordering::Acquire) {
            return Poll::Ready(());
        }
        let mut next = locked(&driving.runnable).take();
        if next.is_none() {
            // **A nudge**: the pool polls this driver when a time came or a
            // completion arrived, for whichever task it was; a paused moved
            // task is scheduled by its own waker, which puts its runnable in
            // the slot at once.
            let task = locked(&driving.task).clone();
            if let Some(task) = task {
                task.wake();
            }
            next = locked(&driving.runnable).take();
        }
        if let Some(runnable) = next {
            runnable.run();
        }
        if driving.gone.load(Ordering::Acquire) {
            return Poll::Ready(());
        }
        // A wake-up during the run left a runnable: this driver goes again.
        if locked(&driving.runnable).is_some() {
            cx.waker().wake_by_ref();
        }
        Poll::Pending
    }
}

/// **The value of a moved task**, a future the group polls where the task
/// is waited for; or the task itself, polled in place where there is no
/// pool to move it to.
///
/// **Dropped before it ended** - its group cancelling it after a sibling's
/// crash (ADR-async-v7 D3) - a moved task is cancelled and its future dropped
/// before the drop returns, as for a task polled in place: so its cleanup has
/// run where its group cancels it, in the order the group cancels, and before
/// the group's end is passed (D47, #3234).
pub enum Moved<T: 'static> {
    Here(Pin<Box<dyn Future<Output = T>>>),
    /// Its join, empty once the task's end has been taken, and what its
    /// driver shares.
    Away(Option<moved_task::Join<Ended<T>>>, Arc<Driving>),
}

/// Wakes the thread that waits for a cancelled moved task's end.
struct Unpark(std::thread::Thread);

impl std::task::Wake for Unpark {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

impl<T: 'static> Drop for Moved<T> {
    fn drop(&mut self) {
        let Moved::Away(held, driving) = self else {
            return;
        };
        let Some(mut join) = held.take() else {
            return;
        };
        // Paused, the cancel drops its future here at once. Queued, its
        // runnable waits in the driver's slot: run here, it finds the cancel
        // and drops the future. Polled by a worker just now, the worker drops
        // it once that poll ends, and this thread waits for that: a poll runs
        // to the task's next pause, and the task shares nothing this thread
        // could hold it up with.
        join.cancel();
        let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
        let mut cx = Context::from_waker(&waker);
        loop {
            if Pin::new(&mut join).poll(&mut cx).is_ready() {
                return;
            }
            let queued = locked(&driving.runnable).take();
            match queued {
                Some(runnable) => runnable.run(),
                None => std::thread::park(),
            }
        }
    }
}

impl<T: 'static> Future for Moved<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        // `Moved` holds nothing pinned in place: `Here` is boxed, `Away` is
        // `Unpin`.
        let held = match self.get_mut() {
            Moved::Here(future) => return future.as_mut().poll(cx),
            Moved::Away(held, _) => held,
        };
        let join = held
            .as_mut()
            .expect("a moved task is not polled after its end");
        let end = match Pin::new(join).poll(cx) {
            Poll::Pending => return Poll::Pending,
            Poll::Ready(end) => end,
        };
        // Ended: nothing is left to cancel or wait for where it is dropped.
        *held = None;
        match end {
            Ok(Ended(Ok((value, held_outside)))) => {
                if !crate::block::take_over(held_outside) {
                    crate::block::full()
                }
                Poll::Ready(value)
            }
            Ok(Ended(Err((crash, site)))) => {
                panicked_at(site);
                std::panic::resume_unwind(crash)
            }
            // Only this handle cancels, and only where it is dropped.
            Err(moved_task::Cancelled) => {
                unreachable!("a moved task was cancelled while its group waited for it")
            }
        }
    }
}

/// **A pausing child task that shares nothing, on the pool from its start**
/// (ADR-async-v7 D45, #1232): the lowering hands it here where the checker
/// proved that everything it reads from outside is copied or moved into it
/// (`async_pooled`: no borrow, no plain-counted value with a holder left
/// behind) and that it is no small task. It may then pause and resume on any
/// thread of the pool, one at a time, while the group's thread polls its
/// siblings. A panic in it is raised again where the group waits for it.
///
/// It stays where it is started, polled in place as before, where the pool
/// is not there to take it (`user-pool = 1`, a sequential runtime). A memory
/// budget goes with it: the task gets a block of the budget of the task it
/// is started in, as a body of `on_pool` does (ADR-327 D13, D15). Every
/// program runs under one (its main block), so a task that stayed under a
/// budget never moved at all.
///
/// `hand` is the licence, written by the lowering at the proved site, since
/// this crate has no `unsafe` (ADR-218): `|f, s| unsafe {
/// nikaia_std::moved_task::hand_over(f, s) }`.
pub fn moved<F, H>(future: F, hand: H) -> Moved<F::Output>
where
    F: Future + 'static,
    F::Output: 'static,
    H: FnOnce(Polled<F>, Schedule) -> Handed<F::Output>,
{
    let Some(pool) = crate::rt::handle().pool_for_tasks() else {
        return Moved::Here(Box::pin(future));
    };
    let driving = Arc::new(Driving::default());
    let polled = Polled {
        future: Box::pin(future),
        block: task_block::budget_of_running().map(crate::block::Block::with_budget),
        driving: driving.clone(),
        _flight: InFlight::started(),
    };
    let theirs = driving.clone();
    let schedule: Schedule = Box::new(move |runnable| {
        *locked(&theirs.runnable) = Some(runnable);
        theirs.wake_driver();
    });
    let (first, join) = hand(polled, schedule);
    *locked(&driving.runnable) = Some(first);
    pool.start_task(Driver(driving.clone()));
    Moved::Away(Some(join), driving)
}
