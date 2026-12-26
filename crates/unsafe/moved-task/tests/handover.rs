//! The hand-over on real threads, natively and under Miri: a task holding a
//! plain-counted value (`Rc`) pauses, is woken from another thread, resumes
//! on whichever pool thread takes it, and its value reaches the group.
#![cfg(not(loom))]

use moved_task::{Cancelled, Join, Runnable, hand_over};
use std::cell::Cell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;

/// A pool of `n` threads, ended by `stop`. The queue's state is the jobs,
/// whether the pool stops, and how many jobs a worker runs right now.
struct Pool {
    queue: Mutex<(VecDeque<Runnable>, bool, usize)>,
    ready: Condvar,
    idle: Condvar,
}

impl Pool {
    fn start(n: usize) -> (Arc<Pool>, Vec<thread::JoinHandle<()>>) {
        let pool = Arc::new(Pool {
            queue: Mutex::new((VecDeque::new(), false, 0)),
            ready: Condvar::new(),
            idle: Condvar::new(),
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
                                    queue.2 += 1;
                                    break Some(job);
                                }
                                if queue.1 {
                                    break None;
                                }
                                queue = pool.ready.wait(queue).unwrap();
                            }
                        };
                        match job {
                            Some(job) => {
                                job.run();
                                pool.queue.lock().unwrap().2 -= 1;
                                pool.idle.notify_all();
                            }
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

    /// Waits until no job is queued and no worker runs one: every task the
    /// pool polled has left `poll`.
    fn idle(pool: &Arc<Pool>) {
        let mut queue = pool.queue.lock().unwrap();
        while !queue.0.is_empty() || queue.2 > 0 {
            queue = pool.idle.wait(queue).unwrap();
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

/// Waits for `future` on this thread, parking between polls.
fn block_on<F: Future>(future: F) -> F::Output {
    struct Unpark(thread::Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark()
        }
    }
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
        thread::park();
    }
}

/// A gate a task pauses at, opened from outside.
#[derive(Default)]
struct Gate {
    state: Mutex<(usize, Option<Waker>)>,
    waiting: Condvar,
}

impl Gate {
    /// Pauses until the gate was opened `index` times.
    fn pause(self: &Arc<Self>, index: usize) -> Pause {
        Pause(self.clone(), index)
    }

    /// Opens the gate once a task waits at it, and wakes that task.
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

/// Counts its drops.
struct Counted(Arc<AtomicUsize>, i64);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn a_task_holding_a_plain_count_pauses_twice_and_moves() {
    let drops = Arc::new(AtomicUsize::new(0));
    let gate = Arc::new(Gate::default());
    let (pool, workers) = Pool::start(2);
    let value = Rc::new(Counted(drops.clone(), 20));
    let (pause1, pause2) = (gate.pause(1), gate.pause(2));
    let task = async move {
        let held = value.clone();
        pause1.await;
        let sum = held.1 + value.1;
        pause2.await;
        drop(held);
        sum + Rc::strong_count(&value) as i64
    };
    // SAFETY: the task takes every holder of `value` along and borrows
    // nothing.
    let (first, join) = unsafe { hand_over(task, Pool::schedule(&pool)) };
    Pool::schedule(&pool)(first);
    let opener = {
        let gate = gate.clone();
        thread::spawn(move || {
            gate.open_when_waited();
            gate.open_when_waited();
        })
    };
    assert_eq!(block_on(join), Ok(41));
    opener.join().unwrap();
    Pool::stop(&pool, workers);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[test]
fn a_paused_task_cancelled_is_dropped_by_the_group_at_once() {
    let drops = Arc::new(AtomicUsize::new(0));
    let gate = Arc::new(Gate::default());
    let (pool, workers) = Pool::start(1);
    let value = Rc::new(Counted(drops.clone(), 1));
    let pause = gate.pause(1);
    let task = async move {
        pause.await;
        value.1
    };
    // SAFETY: the task takes its only holder along and borrows nothing.
    let (first, join) = unsafe { hand_over(task, Pool::schedule(&pool)) };
    Pool::schedule(&pool)(first);
    // Wait until it paused, then cancel: its future is dropped here. The
    // waker is set inside `poll`, while the task still runs, and a cancel
    // then leaves the drop to that worker; so wait for the pool to be idle
    // too, the task out of `poll` (#3153).
    let waker = {
        let mut state = gate.state.lock().unwrap();
        while state.1.is_none() {
            state = gate.waiting.wait(state).unwrap();
        }
        state.1.take()
    };
    Pool::idle(&pool);
    join.cancel();
    assert_eq!(drops.load(Ordering::SeqCst), 1);
    // A wake-up after the end does nothing.
    if let Some(waker) = waker {
        waker.wake()
    }
    assert_eq!(block_on(join), Err(Cancelled));
    Pool::stop(&pool, workers);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[test]
fn a_join_dropped_cancels_and_a_runnable_dropped_unrun_drops_the_task() {
    let drops = Arc::new(AtomicUsize::new(0));
    let value = Rc::new(Counted(drops.clone(), 7));
    // SAFETY: the task takes its only holder along and borrows nothing.
    let (first, join): (Runnable, Join<i64>) =
        unsafe { hand_over(async move { value.1 }, |job: Runnable| drop(job)) };
    drop(join);
    assert_eq!(
        drops.load(Ordering::SeqCst),
        0,
        "queued: its holder drops it"
    );
    drop(first);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[test]
fn a_cancelled_queued_task_is_dropped_by_its_runner_unpolled() {
    let polled = Rc::new(Cell::new(false));
    let seen = polled.clone();
    // SAFETY: the task takes its only holder along and borrows nothing; it
    // runs on this thread.
    let (first, join) = unsafe {
        hand_over(
            async move {
                seen.set(true);
            },
            |job: Runnable| drop(job),
        )
    };
    join.cancel();
    first.run();
    assert!(!polled.get());
    assert_eq!(block_on(join), Err(Cancelled));
}

#[cfg(feature = "guard")]
#[test]
fn a_moved_task_runs_in_its_own_run_on_every_thread() {
    use moved_task::run;
    let (pool, workers) = Pool::start(2);
    let gate = Arc::new(Gate::default());
    let pause = gate.pause(1);
    let runs = Arc::new(Mutex::new(Vec::new()));
    let seen = runs.clone();
    let task = async move {
        seen.lock().unwrap().push(run::current());
        pause.await;
        seen.lock().unwrap().push(run::current());
    };
    // SAFETY: the task shares nothing but an atomically counted `Arc`.
    let (first, join) = unsafe { hand_over(task, Pool::schedule(&pool)) };
    let moved = join.run();
    Pool::schedule(&pool)(first);
    gate.open_when_waited();
    assert_eq!(block_on(join), Ok(()));
    Pool::stop(&pool, workers);
    assert_eq!(*runs.lock().unwrap(), vec![moved, moved]);
    assert_ne!(run::current(), moved);
}
