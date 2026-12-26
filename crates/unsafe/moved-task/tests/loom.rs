//! **The hand-over in every interleaving** (#1232, item 4), with Loom:
//!
//! ```sh
//! RUSTFLAGS="--cfg loom" LOOM_MAX_PREEMPTIONS=3 \
//!     cargo test --release --features guard --test loom
//! ```
//!
//! Threads: the group's (the model's main thread), two pool workers and one
//! waker. A task holding a plain-counted value pauses twice; the waker wakes
//! it from outside; it resumes on either worker; the group waits for its
//! value. Loom reports two threads touching the task's state or the plain
//! count at once (its `UnsafeCell`), a lost wake-up (a deadlock), and every
//! failed assertion below, in any interleaving up to the preemption bound
//! (3 unless `LOOM_MAX_PREEMPTIONS` says otherwise).
#![cfg(all(loom, feature = "guard"))]
#![deny(unsafe_op_in_unsafe_fn)]

// The crate's own source, against Loom's primitives (`src/sync.rs` picks them
// under `cfg(loom)`).
#[path = "../src/run.rs"]
mod run;
#[path = "../src/sync.rs"]
mod sync;
#[path = "../src/task.rs"]
#[allow(dead_code)]
mod task;

use loom::cell::UnsafeCell;
use loom::sync::atomic::{AtomicUsize, Ordering};
use loom::sync::{Arc, Condvar, Mutex};
use loom::thread;
use run::RunId;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::ptr::NonNull;
use std::task::{Context, Poll, Waker};
use task::{Cancelled, Runnable, hand_over};

/// Runs `model` in every interleaving up to the preemption bound.
fn every_interleaving(model: impl Fn() + Sync + Send + 'static) {
    let mut builder = loom::model::Builder::new();
    if builder.preemption_bound.is_none() {
        builder.preemption_bound = Some(3);
    }
    builder.check(model);
}

/// Waits for `future` on this thread, parking between polls (Loom's park,
/// so a lost wake-up is a deadlock Loom reports).
fn block_on<F: Future>(future: F) -> F::Output {
    struct Unpark(thread::Thread);
    impl std::task::Wake for Unpark {
        fn wake(self: std::sync::Arc<Self>) {
            self.0.unpark()
        }
    }
    let waker = Waker::from(std::sync::Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
        thread::park();
    }
}

/// Where the task pauses until the gate was opened `index` times.
fn pause(gate: &Arc<Gate>, index: usize) -> Pause {
    Pause(gate.clone(), index)
}

// ---- the plain count, with the guard of item 5 ----

/// A use of a plain count from a run that does not own it.
#[derive(Debug, PartialEq, Eq)]
struct Tripped;

struct Inner {
    /// The plain count: not atomic, so Loom reports two threads changing it
    /// at once.
    count: UnsafeCell<usize>,
    /// The run that owns the count (item 5).
    owner: UnsafeCell<RunId>,
    drops: Arc<AtomicUsize>,
    value: i64,
}

/// A plain-counted value (Nikaia's plain count, ADR-037 D7, an `Rc`): not
/// `Send`, so a future holding it is not either.
struct Plain(NonNull<Inner>);

impl Plain {
    fn new(value: i64, drops: &Arc<AtomicUsize>) -> Plain {
        Plain(NonNull::from(Box::leak(Box::new(Inner {
            count: UnsafeCell::new(1),
            owner: UnsafeCell::new(run::current()),
            drops: drops.clone(),
            value,
        }))))
    }

    fn inner(&self) -> &Inner {
        // SAFETY: a holder keeps the allocation alive.
        unsafe { self.0.as_ref() }
    }

    /// The guard: the current run owns the count. Checked before the count
    /// is touched, so a trip never races.
    fn check(&self) -> Result<(), Tripped> {
        let owner = self.inner().owner.with(|owner| unsafe { *owner });
        if owner == run::current() {
            Ok(())
        } else {
            Err(Tripped)
        }
    }

    fn try_clone(&self) -> Result<Plain, Tripped> {
        self.check()?;
        self.inner().count.with_mut(|count| unsafe { *count += 1 });
        Ok(Plain(self.0))
    }

    fn get(&self) -> Result<i64, Tripped> {
        self.check()?;
        Ok(self.inner().value)
    }

    /// Re-marks the whole value as `run`'s: at the hand-over, and where the
    /// task's end comes back to the group.
    fn mark(&self, run: RunId) {
        self.check().expect("only the owning run re-marks");
        self.inner().owner.with_mut(|owner| unsafe { *owner = run });
    }
}

impl Drop for Plain {
    fn drop(&mut self) {
        self.check().expect("a holder is dropped by its owning run");
        let last = self.inner().count.with_mut(|count| unsafe {
            *count -= 1;
            *count == 0
        });
        if last {
            // SAFETY: the last holder frees the allocation, once.
            let inner = unsafe { Box::from_raw(self.0.as_ptr()) };
            inner.drops.fetch_add(1, Ordering::SeqCst);
        }
    }
}

// ---- the pool, the waker's gate ----

struct Pool {
    queue: Mutex<(VecDeque<Runnable>, bool)>,
    ready: Condvar,
}

impl Pool {
    fn start(n: usize) -> (Arc<Pool>, Vec<thread::JoinHandle<()>>) {
        let pool = Arc::new(Pool {
            queue: Mutex::new((VecDeque::new(), false)),
            ready: Condvar::new(),
        });
        let workers = (0..n)
            .map(|_| {
                let pool = pool.clone();
                thread::spawn(move || {
                    loop {
                        let job = {
                            let mut queue = pool.queue.lock().unwrap();
                            loop {
                                if let Some(job) = queue.0.pop_front() {
                                    break Some(job);
                                }
                                if queue.1 {
                                    break None;
                                }
                                queue = pool.ready.wait(queue).unwrap();
                            }
                        };
                        match job {
                            Some(job) => job.run(),
                            None => return,
                        }
                    }
                })
            })
            .collect();
        (pool, workers)
    }

    fn schedule(pool: &Arc<Pool>) -> impl Fn(Runnable) + Send + Sync + 'static {
        let pool = pool.clone();
        move |job| {
            pool.queue.lock().unwrap().0.push_back(job);
            pool.ready.notify_one();
        }
    }

    fn stop(pool: &Arc<Pool>, workers: Vec<thread::JoinHandle<()>>) {
        pool.queue.lock().unwrap().1 = true;
        pool.ready.notify_all();
        for worker in workers {
            worker.join().unwrap();
        }
    }
}

/// Where the task pauses; the waker thread opens it from outside.
struct Gate {
    state: Mutex<(usize, Option<Waker>)>,
    waiting: Condvar,
}

impl Gate {
    fn new() -> Arc<Gate> {
        Arc::new(Gate {
            state: Mutex::new((0, None)),
            waiting: Condvar::new(),
        })
    }

    /// Waits until the task pauses here, opens the gate once and wakes it.
    fn open_when_waited(&self) {
        let waker = {
            let mut state = self.state.lock().unwrap();
            while state.1.is_none() {
                state = self.waiting.wait(state).unwrap();
            }
            state.0 += 1;
            state.1.take()
        };
        if let Some(waker) = waker {
            waker.wake()
        }
    }

    /// Opens the gate once without waiting, waking a task paused there.
    fn open_now(&self) {
        let waker = {
            let mut state = self.state.lock().unwrap();
            state.0 += 1;
            state.1.take()
        };
        if let Some(waker) = waker {
            waker.wake()
        }
    }
}

struct Pause(Arc<Gate>, usize);

impl Future for Pause {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut state = self.0.state.lock().unwrap();
        if state.0 >= self.1 {
            return Poll::Ready(());
        }
        state.1 = Some(cx.waker().clone());
        self.0.waiting.notify_all();
        Poll::Pending
    }
}

/// The task of the model: it holds `value` and a second holder of it, both
/// inside, and pauses twice; every use goes through the guard.
fn task(value: Plain, gate: &Arc<Gate>) -> impl Future<Output = i64> + 'static {
    let (first, second) = (pause(gate, 1), pause(gate, 2));
    async move {
        let held = value.try_clone().expect("the moved task owns its value");
        first.await;
        let sum = held.get().expect("the moved task owns its value") * 2;
        second.await;
        drop(held);
        sum + value.get().expect("the moved task owns its value")
    }
}

/// Every interleaving: the task's state is never touched by two threads at
/// once, no wake-up is lost, the value arrives intact and is dropped exactly
/// once, the moved task never trips the guard, and the group's own values,
/// shared among its own work, never trip it either.
#[test]
fn the_hand_over_loses_no_wake_up_and_drops_once() {
    every_interleaving(|| {
        let drops = Arc::new(AtomicUsize::new(0));
        let gate = Gate::new();
        let (pool, workers) = Pool::start(2);
        let value = Plain::new(7, &drops);
        let mine = Plain::new(1, &drops);
        let taken = value.0;
        let future = task(value, &gate);
        // SAFETY: the task takes every holder of its plain-counted value
        // along and borrows nothing.
        let (first, join) = unsafe { hand_over(future, Pool::schedule(&pool)) };
        // The test build re-marks what the task takes along, before its
        // first poll (the model's stand-in for the compiler's list of the
        // values a task captures).
        mark_at(taken, join.run());
        Pool::schedule(&pool)(first);
        let waker = {
            let gate = gate.clone();
            thread::spawn(move || {
                gate.open_when_waited();
                gate.open_when_waited();
            })
        };
        let got = block_on(async {
            let shared = mine.try_clone().expect("the group's run owns its value");
            let got = join.await;
            assert_eq!(shared.get(), Ok(1));
            got
        });
        assert_eq!(got, Ok(21));
        waker.join().unwrap();
        Pool::stop(&pool, workers);
        assert_eq!(drops.load(Ordering::SeqCst), 1, "the task's value");
        drop(mine);
        assert_eq!(drops.load(Ordering::SeqCst), 2);
    });
}

/// Every interleaving: the group cancels the task (a sibling crashed) while
/// it runs, while it is paused, or while it is being woken; its future is
/// dropped exactly once, by whichever thread holds it, and the join ends.
#[test]
fn a_cancel_at_any_point_drops_the_task_once() {
    every_interleaving(|| {
        let drops = Arc::new(AtomicUsize::new(0));
        let gate = Gate::new();
        let (pool, workers) = Pool::start(2);
        let value = Plain::new(7, &drops);
        let taken = value.0;
        let future = task(value, &gate);
        // SAFETY: as above.
        let (first, join) = unsafe { hand_over(future, Pool::schedule(&pool)) };
        mark_at(taken, join.run());
        Pool::schedule(&pool)(first);
        let waker = {
            let gate = gate.clone();
            thread::spawn(move || {
                gate.open_now();
                gate.open_now();
            })
        };
        join.cancel();
        let got = block_on(join);
        assert!(got == Ok(21) || got == Err(Cancelled), "{got:?}");
        assert_eq!(drops.load(Ordering::SeqCst), 1);
        waker.join().unwrap();
        Pool::stop(&pool, workers);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    });
}

/// Every interleaving: a holder the group kept back of a value the task took
/// along (what the checker refuses to move) trips the guard at its next use,
/// whatever the task does meanwhile; after the task's end comes back, the
/// value is the group's again.
#[test]
fn a_holder_kept_back_trips_the_guard_in_every_interleaving() {
    every_interleaving(|| {
        let drops = Arc::new(AtomicUsize::new(0));
        let gate = Gate::new();
        let (pool, workers) = Pool::start(1);
        let value = Plain::new(7, &drops);
        let kept = value.try_clone().expect("the group's run owns its value");
        let future = task(value, &gate);
        // SAFETY (of the model, not of a program): the kept holder is never
        // changed while the task can run; the guard refuses its use first.
        let (first, join) = unsafe { hand_over(future, Pool::schedule(&pool)) };
        kept.mark(join.run());
        Pool::schedule(&pool)(first);
        assert_eq!(kept.get(), Err(Tripped));
        assert!(kept.try_clone().is_err());
        gate.open_now();
        gate.open_now();
        assert_eq!(block_on(join), Ok(21));
        Pool::stop(&pool, workers);
        // The task ended: its values come back to the group's run, as the
        // runtime re-marks them where the end arrives.
        mark_at(kept.0, run::current());
        assert_eq!(kept.get(), Ok(7));
        drop(kept);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    });
}

/// Re-marks the value at `at` for `run` without the owner check: at the
/// hand-over, before the first poll, and where a task's end comes back, once
/// the task is gone.
fn mark_at(at: NonNull<Inner>, run: RunId) {
    // SAFETY: a holder keeps the allocation alive; no other thread touches
    // it at these points (before the first poll, after the join).
    unsafe { at.as_ref() }
        .owner
        .with_mut(|owner| unsafe { *owner = run });
}
