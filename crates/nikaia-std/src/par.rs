//! **A list walked on every core at once** — `par_iter()`
//! ([ADR-235](../../../docs/specification/adr/adr-235.md), Part II 12.6).
//!
//! A `Par[T]` has `Seq[T]`'s surface, and this is that surface over rayon at
//! a `user-pool` above 1; at `no` the compiler writes the list's own
//! `iter()` and nothing here is used. So a program means the same at both
//! settings: `collect` keeps the list's order, `count` counts in `usize` as
//! `Iterator::count` does, and what the lambda may do - not change a name
//! outside it (`NK2107`), and for `fold`'s, not pause (`NK2209`) - is asked
//! by the checker at both. A `map`, `filter` or `for_each` whose lambda
//! pauses runs one task per element instead, a state the compiler writes
//! over the walk made here and [`fanned`] ([`Fanned`], ADR-async-v7 D25).
//!
//! **What rayon has only for a walk whose length is known** - `take`, `skip`,
//! `step_by`, `rev`, `zip` - goes through a list here, so it works after a
//! `filter` too. That is the special case paying: a `map` or a `filter` over
//! the list allocates nothing it would not have.

use crate::rt::sync::Mutex;
use rayon::prelude::*;
use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering as Atomic};
use std::time::{Duration, Instant};

use crate::task::gate::Admitting;
use crate::task::{Adaptive, Admission};

/// **Whether a fold keeps the input's order**
/// ([ADR-372](../../../docs/specification/adr/adr-372.md) D5): `Kept` merges
/// runs that lie together in input order; `Any` keeps one accumulator per
/// worker and merges them as the workers end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Order {
    Kept,
    Any,
}

/// A tuning option below 1 is a panic at the call, naming the option (ADR-372
/// D6).
#[track_caller]
fn at_least_one(option: &str, value: i64) -> usize {
    if value < 1 {
        crate::abort::panic(format!(
            "`{option}:` is {value}, and it has to be at least 1"
        ));
    }
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// The least `stack_bytes:` a walk's workers may be given
/// (ADR-host-primitives-v1 D2): 64 KiB.
const LEAST_STACK: i64 = 64 * 1024;

/// A `stack_bytes:` as written: below 64 KiB a panic, naming it.
#[track_caller]
fn stack_of(value: i64) -> usize {
    if value < LEAST_STACK {
        crate::abort::panic(format!(
            "`stack_bytes:` is {value}, and it has to be at least {LEAST_STACK}"
        ));
    }
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// A `limit:` where one is written, checked. No `map` with a closure: that
/// would name its own line, not the call's, for one below 1.
#[track_caller]
fn written_limit(limit: Option<i64>) -> Option<usize> {
    let limit = limit?;
    Some(at_least_one("limit", limit))
}

/// The elements of `items` on every core at once, cut into pieces of about
/// `piece` elements (`par_iter(piece: n)`, ADR-372 D6).
#[track_caller]
pub fn iter_in_pieces<T: Sync>(
    items: &[T],
    piece: i64,
) -> Par<rayon::iter::MaxLen<rayon::iter::MinLen<rayon::slice::Iter<'_, T>>>> {
    let piece = at_least_one("piece", piece);
    Par(
        items.par_iter().with_min_len(piece).with_max_len(piece),
        Run::default(),
    )
}

/// **The options a grammar's `par_fold` names after its `;`**
/// ([ADR-372](../../../docs/specification/adr/adr-372.md) D6, Part II 10.7),
/// checked where they are made: a `limit:` or `piece:` below 1 is a panic
/// at every `user-pool`, and at `no` that is all they do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoldOptions {
    /// D5: whether the pieces' results are merged in input order.
    pub order: Order,
    /// At most this many accumulators are folded at once; as many as the
    /// pool has threads where `limit:` is not written.
    pub limit: Option<usize>,
    /// The bytes a piece is cut near.
    pub piece: usize,
}

impl FoldOptions {
    /// The options as written: `limit` is left to the pool, whose size is
    /// `task::cores()`, and `piece` is the runtime's where they are left out.
    #[track_caller]
    pub fn new(order: Order, limit: Option<i64>, piece: Option<i64>) -> FoldOptions {
        let limit = written_limit(limit);
        let piece = piece.map_or(PIECE_BYTES, |n| at_least_one("piece", n));
        FoldOptions {
            order,
            limit,
            piece,
        }
    }
}

/// A list's own walk at `user-pool = 1`, where `piece:` is read and
/// does nothing but be checked (ADR-372 D7).
#[track_caller]
pub fn pieced<I>(walk: I, piece: i64) -> I {
    at_least_one("piece", piece);
    walk
}

/// **The pools a fold with fewer or more workers than [`user_pool`] runs
/// on**, one per size and worker stack (`stack_bytes:`, the pool's own where
/// it is `None`) and kept: a pool's threads are made once.
fn pool_of(workers: usize, stack: Option<usize>) -> Arc<rayon::ThreadPool> {
    type Pools = Vec<((usize, Option<usize>), Arc<rayon::ThreadPool>)>;
    static POOLS: Mutex<Pools> = Mutex::new(Vec::new());
    let mut pools = POOLS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, pool)) = pools.iter().find(|(key, _)| *key == (workers, stack)) {
        return pool.clone();
    }
    let build = |bytes: Option<usize>| {
        let builder = rayon::ThreadPoolBuilder::new()
            .num_threads(workers)
            .thread_name(|n| format!("nikaia-fold-{n}"));
        match bytes {
            Some(bytes) => builder.stack_size(bytes).build(),
            None => builder.build(),
        }
    };
    // A stack the program wrote is the one it gets.
    let pool = Arc::new(
        match stack {
            Some(_) => build(stack),
            None => build(crate::rt::stack::for_threads()).or_else(|_| build(None)),
        }
        .unwrap_or_else(|why| crate::abort::panic(format!("no threads for a fold: {why}"))),
    );
    pools.push(((workers, stack), pool.clone()));
    pool
}

/// **The pool a walk, a fold or a task runs on, sized at the threads that
/// run user code** (`task::cores()`, ADR-372 D1), made when one first needs
/// it. Not rayon's global pool: that one sizes itself by
/// `available_parallelism` once more, reading the CPU affinity and the cgroup
/// quota a second time at start-up (#4552), and at a `user-pool` below the
/// machine's threads it had more workers than the program may use; rayon's
/// `build_global` would size it, but waits for every worker to start first.
pub(crate) fn user_pool() -> &'static rayon::ThreadPool {
    static POOL: std::sync::OnceLock<rayon::ThreadPool> = std::sync::OnceLock::new();
    POOL.get_or_init(|| {
        let threads = usize::try_from(crate::task::cores()).unwrap_or(1).max(1);
        let build = |bytes: Option<usize>| {
            let builder = rayon::ThreadPoolBuilder::new().num_threads(threads);
            match bytes {
                Some(bytes) => builder.stack_size(bytes).build(),
                None => builder.build(),
            }
        };
        build(crate::rt::stack::for_threads())
            .or_else(|_| build(None))
            .unwrap_or_else(|why| crate::abort::panic(format!("no threads for a walk: {why}")))
    })
}

/// The threads of the pool a walk asked from here runs on: a worker's own,
/// from any other thread [`user_pool`]'s.
fn threads_here() -> usize {
    if rayon::current_thread_index().is_some() {
        rayon::current_num_threads()
    } else {
        user_pool().current_num_threads()
    }
}

/// `body` on `pool`, whose threads then give back what a deep call took of
/// their stacks (`rt::stack`).
fn installed<R: Send>(pool: &rayon::ThreadPool, body: impl FnOnce() -> R + Send) -> R {
    let value = pool.install(body);
    crate::rt::stack::rest_of(pool);
    value
}

/// `body` on the pool it is asked from: on a worker's own (a walk inside a
/// fold's lambda stays under that fold's `limit:`, ADR-async-v7 D15), from
/// any other thread on [`user_pool`].
fn on_pool_here<R: Send>(body: impl FnOnce() -> R + Send) -> R {
    if rayon::current_thread_index().is_some() {
        body()
    } else {
        installed(user_pool(), body)
    }
}

/// `body` on a pool of `workers` threads: the one it runs on where that is its
/// size, or where none is named. More workers than the machine runs at once
/// is capped there, which changes no answer (ADR-372 D6).
pub(crate) fn on_workers<R: Send>(workers: Option<usize>, body: impl FnOnce() -> R + Send) -> R {
    let Some(workers) = workers else {
        return on_pool_here(body);
    };
    let here = threads_here();
    let most = here.max(usize::try_from(crate::task::cores()).unwrap_or(1));
    let workers = workers.min(most);
    if workers == here {
        return on_pool_here(body);
    }
    installed(&pool_of(workers, None), body)
}

/// `body` on a pool of `workers` threads (every core where `None`), each with
/// a stack of `stack` bytes (ADR-host-primitives-v1 D2).
fn on_stacked<R: Send>(workers: Option<usize>, stack: usize, body: impl FnOnce() -> R + Send) -> R {
    let most = threads_here().max(usize::try_from(crate::task::cores()).unwrap_or(1));
    let workers = workers.unwrap_or(most).min(most);
    installed(&pool_of(workers, Some(stack)), body)
}

/// **A step or merge that changes its accumulator in place** (ADR-372 D9):
/// `f(acc, x)`, called from the closure the lowering wraps it in,
/// `|mut a, x| { in_place(&mut a, x, f); a }`. Its arguments come first, so
/// a lambda handed as `f` is typed by the accumulator it is lent.
#[inline(always)]
pub fn in_place<A, T, F: FnOnce(&mut A, T)>(acc: &mut A, x: T, f: F) {
    f(acc, x);
}

/// **The fold of a walk that is not on every core** - a list's own `iter()` at
/// `user-pool = 1` (ADR-372 D7): one accumulator, every element in
/// order, `merge` never called. The options are checked and do nothing else.
pub trait SeqFold: Iterator + Sized {
    /// `fold(init, step, merge; order:, limit:)`, sequentially.
    #[track_caller]
    fn fold_merged<A, M: Fn() -> A, S: FnMut(A, Self::Item) -> A, G: Fn(A, A) -> A>(
        self,
        init: M,
        step: S,
        merge: G,
        order: Order,
        limit: Option<i64>,
    ) -> A {
        written_limit(limit);
        let _ = (merge, order);
        self.fold(init(), step)
    }
}

impl<I: Iterator> SeqFold for I {}

/// A walk of a list on every core at once, and what its options ask of the
/// step that ends it.
pub struct Par<I>(I, Run);

/// **What a walk's `limit:`, `within:` and `admission:` ask of the step that
/// ends it** (ADR-async-v7 D15, D18, D27): at most `limit` workers run its
/// elements, and once the deadline has passed no element starts and the walk
/// ends with `task::TimedOut`. A walk with neither carries an open one. The
/// strategy waits for a step whose lambda pauses ([`Fanned`]), which takes it.
#[derive(Clone, Default)]
pub struct Run {
    limit: Option<usize>,
    /// `stack_bytes:`, the workers' stack; the pool's own where `None`.
    stack: Option<usize>,
    deadline: Option<Instant>,
    admission: Arc<Mutex<Option<Box<dyn Admission + Send>>>>,
    /// Set by the first element that finds the deadline passed.
    expired: Arc<AtomicBool>,
}

thread_local! {
    /// **Whether the walk that just ended on this thread ran out of its
    /// deadline**: written by the step that ends a walk with `within:`, and
    /// taken by [`ended`] around that step.
    static TIMED_OUT: Cell<bool> = const { Cell::new(false) };
}

impl Run {
    /// The options as written; a `limit:` below 1 panics, naming it.
    #[track_caller]
    fn gated(
        limit: Option<i64>,
        within: Option<Duration>,
        admission: Option<Box<dyn Admission + Send>>,
    ) -> Run {
        // Checked here and not in a closure, which would hide the caller.
        let mut cap = None;
        if let Some(n) = limit {
            cap = Some(at_least_one("limit", n));
        }
        Run {
            limit: cap,
            stack: None,
            deadline: within.map(|span| Instant::now() + span),
            admission: Arc::new(Mutex::new(admission)),
            expired: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Whether an element may still start: always without a deadline.
    fn live(&self) -> bool {
        let Some(at) = self.deadline else {
            return true;
        };
        if self.expired.load(Atomic::Relaxed) {
            return false;
        }
        if Instant::now() >= at {
            self.expired.store(true, Atomic::Relaxed);
            return false;
        }
        true
    }

    /// `body` on at most `limit` workers. The caller's text goes out first:
    /// it waits for the walk, whose elements print on other threads (D3.1 of
    /// ADR-output-buffering-v1).
    fn limited<R: Send>(&self, body: impl FnOnce() -> R + Send) -> R {
        crate::io::out_point();
        match self.stack {
            Some(stack) => on_stacked(self.limit, stack, body),
            None => on_workers(self.limit, body),
        }
    }

    /// Says on this thread that the walk ran out of its deadline, for the
    /// [`ended`] around the step that ends it. Only ever sets it: a walk
    /// handed to another (`zip`, `chain`) settles first, and the walk that
    /// ends both, in time itself, may not wipe that out (#1423).
    fn settle(&self) {
        if self.deadline.is_some() && self.expired.load(Atomic::Relaxed) {
            TIMED_OUT.with(|t| t.set(true));
        }
    }

    /// The step that ends a walk: on at most `limit` workers, and settled.
    fn end<R: Send>(self, body: impl FnOnce() -> R + Send) -> R {
        let out = self.limited(body);
        self.settle();
        out
    }
}

/// **The elements of `items` on every core at once, under the walk's
/// options** (`xs.par_iter(limit:, within:, admission:, piece:)`,
/// ADR-async-v7 D15, D27, ADR-372 D6). `admission:` names the strategy of a
/// walk whose lambdas pause: it decides when each of its tasks starts
/// ([`fanned`], D18, D37).
#[track_caller]
pub fn gated<'a, T: Sync, A: Admission + Send + 'static>(
    items: &'a [T],
    piece: Option<i64>,
    limit: Option<i64>,
    within: Option<Duration>,
    admission: Option<A>,
) -> Par<impl ParallelIterator<Item = &'a T> + 'a> {
    let (least, most) = match piece {
        Some(n) => {
            let piece = at_least_one("piece", n);
            (piece, piece)
        }
        None => (1, usize::MAX),
    };
    let run = Run::gated(limit, within, admission.map(crate::task::gate::admitted));
    TIMED_OUT.with(|t| t.set(false));
    let held = run.clone();
    Par(
        items
            .par_iter()
            .with_min_len(least)
            .with_max_len(most)
            .filter(move |_| held.live()),
        run,
    )
}

/// [`gated`] at `user-pool = 1` (ADR-372 D7): the list's own walk,
/// in order on this thread; the options are checked, and once the deadline
/// has passed no element starts and the walk ends with `task::TimedOut`.
#[track_caller]
pub fn gated_in_order<I: Iterator, A: Admission + Send + 'static>(
    walk: I,
    piece: Option<i64>,
    limit: Option<i64>,
    within: Option<Duration>,
    admission: Option<A>,
) -> InOrder<I> {
    if let Some(n) = piece {
        at_least_one("piece", n);
    }
    let mut cap = None;
    if let Some(n) = limit {
        cap = Some(at_least_one("limit", n));
    }
    TIMED_OUT.with(|t| t.set(false));
    InOrder {
        walk,
        deadline: within.map(|span| Instant::now() + span),
        done: false,
        limit: cap,
        admission: admission.map(crate::task::gate::admitted),
    }
}

/// A list's own walk under a deadline, at `user-pool = 1`.
pub struct InOrder<I> {
    walk: I,
    deadline: Option<Instant>,
    done: bool,
    /// The `limit:` written, for a step whose lambda pauses ([`Fanned`]).
    limit: Option<usize>,
    /// The `admission:` written, for that step.
    admission: Option<Box<dyn Admission + Send>>,
}

/// **What the tasks of a step whose lambda pauses run under** (ADR-async-v7
/// D15, D18, D51): the walk's `limit:`, open where it is not written, and its
/// `admission:`, `std`'s strategy where it is not written.
pub struct Tasks {
    limit: Option<usize>,
    admission: Option<Box<dyn Admission + Send>>,
}

/// **A `par_iter` walk handed to a step whose lambda pauses**
/// (ADR-async-v7 D25): its elements, and the `limit:` its tasks run under.
/// Each shape `par_iter()` lowers to is one, at both settings.
pub trait Fanned: IntoIterator {
    /// How many of its tasks may run at once; open where `limit:` is not
    /// written.
    fn task_limit(&self) -> Option<usize> {
        None
    }

    /// The instant after which no element starts; none where `within:` is
    /// not written.
    fn deadline(&self) -> Option<Instant> {
        None
    }

    /// The strategy written as `admission:`, taken: none where it is not
    /// written.
    fn take_admission(&mut self) -> Option<Box<dyn Admission + Send>> {
        None
    }

    /// **What its tasks run under** ([`Tasks`]), the strategy taken.
    fn tasks(&mut self) -> Tasks {
        Tasks {
            limit: self.task_limit(),
            admission: self.take_admission(),
        }
    }
}

impl<I: ParallelIterator> Fanned for Par<I> {
    fn task_limit(&self) -> Option<usize> {
        self.1.limit
    }

    fn deadline(&self) -> Option<Instant> {
        self.1.deadline
    }

    fn take_admission(&mut self) -> Option<Box<dyn Admission + Send>> {
        let mut held = self.1.admission.lock().unwrap_or_else(|e| e.into_inner());
        held.take()
    }
}

impl<I: Iterator> Fanned for InOrder<I> {
    fn task_limit(&self) -> Option<usize> {
        self.limit
    }

    fn deadline(&self) -> Option<Instant> {
        self.deadline
    }

    fn take_admission(&mut self) -> Option<Box<dyn Admission + Send>> {
        self.admission.take()
    }
}

impl<'a, T> Fanned for std::slice::Iter<'a, T> {}

impl<'a, T: 'a + Copy, I: Iterator<Item = &'a T>> Fanned for std::iter::Copied<I> {}

impl<'a, T: 'a + Clone, I: Iterator<Item = &'a T>> Fanned for std::iter::Cloned<I> {}

/// **A slot's waker** (#3511): rung, it puts its slot on the list of woken
/// slots once and wakes whoever polled the set last. A waker may ring on any
/// thread, so the list is behind a lock.
struct SlotWake {
    slot: usize,
    queued: AtomicBool,
    woken: Arc<WokenSlots>,
}

/// The slots whose waker rang since the set last looked, and the waker of
/// the task that polls the set.
#[derive(Default)]
struct WokenSlots {
    slots: Mutex<Vec<usize>>,
    parent: Mutex<Option<std::task::Waker>>,
}

fn held<T>(mutex: &Mutex<T>) -> crate::rt::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl std::task::Wake for SlotWake {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        // Already on the list: the set was woken when it was put there and
        // polls the slot after taking it off, so this wake is seen.
        if self.queued.swap(true, Atomic::AcqRel) {
            return;
        }
        held(&self.woken.slots).push(self.slot);
        let parent = held(&self.woken.parent).clone();
        if let Some(parent) = parent {
            parent.wake();
        }
    }
}

/// **The running tasks of a fan or a race, each polled only when it is due**
/// (#3511): a slot per running task with a waker of its own, so a round polls
/// the tasks whose waker rang, not every running one, and a step of n
/// elements costs polls in n whatever its `limit`. A task polls once where it
/// starts. `std`'s timers and I/O store no waker (`time::Sleeping`): as a
/// task that runs in place does (`task::group`, #3251), a slot keeps the time
/// its task asked for and whether it waits on I/O, and is due when that time
/// has come, at every round while it waits on I/O, and at every round after a
/// group crashed, so its cancel is seen. What the slots wait for is asked of
/// the executor again after each round, as if they were polled themselves.
/// A slot that ends is used again by the next start; a late wake of the task
/// that held it polls its successor once more, which a future allows.
struct Slots<K, F> {
    tasks: Vec<Option<(K, std::pin::Pin<Box<F>>)>>,
    wakers: Vec<(Arc<SlotWake>, std::task::Waker)>,
    /// The time each slot's task asked for at its last poll.
    until: Vec<Option<Instant>>,
    /// The round each slot was last polled in: a slot due twice polls once.
    polled: Vec<u64>,
    round: u64,
    free: Vec<usize>,
    due: Vec<usize>,
    taken: Vec<usize>,
    times: std::collections::BinaryHeap<std::cmp::Reverse<(Instant, usize)>>,
    io: Vec<usize>,
    woken: Arc<WokenSlots>,
    crashes: u64,
    running: usize,
}

impl<K, F: std::future::Future> Slots<K, F> {
    fn new() -> Self {
        Slots {
            tasks: Vec::new(),
            wakers: Vec::new(),
            until: Vec::new(),
            polled: Vec::new(),
            round: 0,
            free: Vec::new(),
            due: Vec::new(),
            taken: Vec::new(),
            times: std::collections::BinaryHeap::new(),
            io: Vec::new(),
            woken: Arc::default(),
            crashes: crate::task::crashes(),
            running: 0,
        }
    }

    fn len(&self) -> usize {
        self.running
    }

    fn is_empty(&self) -> bool {
        self.running == 0
    }

    /// A task starts: it is polled at the next [`Slots::poll_due`].
    fn push(&mut self, key: K, task: F) {
        let slot = match self.free.pop() {
            Some(slot) => slot,
            None => {
                let slot = self.tasks.len();
                let wake = Arc::new(SlotWake {
                    slot,
                    queued: AtomicBool::new(false),
                    woken: self.woken.clone(),
                });
                self.wakers
                    .push((wake.clone(), std::task::Waker::from(wake)));
                self.tasks.push(None);
                self.until.push(None);
                self.polled.push(0);
                slot
            }
        };
        self.tasks[slot] = Some((key, Box::pin(task)));
        self.until[slot] = None;
        self.running += 1;
        self.due.push(slot);
    }

    /// Drops every running task, which cancels it.
    fn clear(&mut self) {
        for (slot, task) in self.tasks.iter_mut().enumerate() {
            if task.take().is_some() {
                self.free.push(slot);
            }
        }
        self.running = 0;
        self.due.clear();
        self.times.clear();
        self.io.clear();
    }

    /// Polls the tasks that are due, each once, and hands each that ended to
    /// `ended`, which stops the round by returning `false`. Returns how many
    /// ended.
    fn poll_due(
        &mut self,
        cx: &mut std::task::Context<'_>,
        mut ended: impl FnMut(K, F::Output) -> bool,
    ) -> usize {
        {
            let mut parent = held(&self.woken.parent);
            if !parent.as_ref().is_some_and(|w| w.will_wake(cx.waker())) {
                *parent = Some(cx.waker().clone());
            }
        }
        self.round += 1;
        std::mem::swap(&mut self.taken, &mut *held(&self.woken.slots));
        self.due.append(&mut self.taken);
        self.due.append(&mut self.io);
        let now = Instant::now();
        while let Some(&std::cmp::Reverse((at, slot))) = self.times.peek() {
            if at > now {
                break;
            }
            self.times.pop();
            if self.until[slot] == Some(at) {
                self.due.push(slot);
            }
        }
        let crashes = crate::task::crashes();
        if crashes != self.crashes {
            self.crashes = crashes;
            self.due.extend(0..self.tasks.len());
        }
        // What the poller itself asked for before this round, told again
        // after it.
        let earlier = crate::rt::timer::taken();
        let mut untold = crate::rt::timer::took_untold();
        let mut count = 0;
        let mut at = 0;
        while at < self.due.len() {
            let slot = self.due[at];
            at += 1;
            if self.polled[slot] == self.round {
                continue;
            }
            let (wake, waker) = &self.wakers[slot];
            wake.queued.store(false, Atomic::Release);
            let Some((_, task)) = self.tasks[slot].as_mut() else {
                continue;
            };
            self.polled[slot] = self.round;
            let mut here = std::task::Context::from_waker(waker);
            let poll = task.as_mut().poll(&mut here);
            let until = crate::rt::timer::taken();
            let waits = crate::rt::timer::took_untold();
            match poll {
                std::task::Poll::Ready(value) => {
                    let key = self.tasks[slot].take().map(|(key, _)| key);
                    self.until[slot] = None;
                    count += 1;
                    self.running -= 1;
                    self.free.push(slot);
                    if let Some(key) = key
                        && !ended(key, value)
                    {
                        break;
                    }
                }
                std::task::Poll::Pending => {
                    self.until[slot] = until;
                    if let Some(until) = until {
                        self.times.push(std::cmp::Reverse((until, slot)));
                    }
                    if waits {
                        self.io.push(slot);
                        untold = true;
                    }
                }
            }
        }
        self.due.drain(..at);
        if let Some(earlier) = earlier {
            crate::rt::timer::wake_at(earlier);
        }
        if let Some(std::cmp::Reverse((soonest, _))) = self.times.peek() {
            crate::rt::timer::wake_at(*soonest);
        }
        if untold {
            crate::rt::timer::untold();
        }
        count
    }
}

/// **The tasks of a `par_iter` step whose lambda pauses, run to their ends**
/// (ADR-async-v7 D24, D25, D26; ADR-platform-layer-v1): one task per
/// element, polled on the thread that awaits the call until each has ended,
/// and their results in input order, whatever order they end in. The call is
/// their group (D4): it returns when every one has ended, and `user-pool`
/// changes the duration only (D25).
///
/// **Each start is admitted** (D15, D18, D37, D51): the tasks are counted
/// against the walk's `limit:` and asked of its strategy ([`Admitting`]), `std`'s `task::Adaptive` where
/// `admission:` is not written, so without `limit:` they start in its stages,
/// and the strategy is asked before an element starts as at any form's start.
/// An element runs in the block of the frame that awaits the call, so the
/// budget a decision gives is no task's and is not kept for the next.
///
/// The platform part of such a step, and the whole of it here: polling
/// futures is the language below's, and this is the one call that does it.
/// What the results are for (a `map`'s values, a `filter`'s choice, the
/// steps and the walk after them) is the state the compiler writes around
/// it (ADR-chain-loop-v2 D7, `emit_call_fan_entry`).
pub async fn fanned<T, U>(
    items: impl Iterator<Item = T>,
    tasks: Tasks,
    f: &impl AsyncFn(T) -> U,
) -> std::collections::VecDeque<U> {
    let admission: Box<dyn Admission + Send> = match tasks.admission {
        Some(strategy) => strategy,
        None => Box::new(Adaptive::new()),
    };
    let mut gate = Admitting::new(tasks.limit.unwrap_or(usize::MAX).max(1), admission);
    let mut items = items.peekable();
    let mut out: Vec<Option<U>> = Vec::new();
    let mut running = Slots::new();
    std::future::poll_fn(|cx| {
        loop {
            let mut pushed = 0;
            while items.peek().is_some() {
                let Some(started) = gate.start() else {
                    break;
                };
                crate::block::ungranted();
                if let Some(item) = items.next() {
                    running.push((out.len(), started), f(item));
                    out.push(None);
                    pushed += 1;
                }
            }
            let ended = running.poll_due(cx, |(slot, started), value| {
                out[slot] = Some(value);
                // Its place is given back, for the strategy (D51).
                gate.ended(started);
                true
            });
            // The tasks pushed were due, so polled once: each reached its
            // first pause or its end, for the strategy (D51).
            gate.halted_first(pushed);
            let more = items.peek().is_some();
            if running.is_empty() && !more {
                return std::task::Poll::Ready(());
            }
            // A task that ended makes room: start the next ones at once.
            if ended == 0 || !more {
                // A strategy that started none is asked again at the next
                // round: it delays a start, never withholds it (D51).
                if more {
                    gate.ask_again(cx);
                }
                return std::task::Poll::Pending;
            }
        }
    })
    .await;
    out.into_iter().flatten().collect()
}

/// How a race over a walk ended ([`race_first_ends`], [`race_first_ok`]).
enum Raced<V, L> {
    /// The first end the policy accepts.
    Won(V),
    /// Every element ended and none was accepted: their ends in element order.
    Lost(Vec<L>),
    /// The deadline ran out before an end was accepted.
    Late,
}

/// **The tasks of a race over a walk** (ADR-async-v7 D48, D25;
/// ADR-platform-layer-v1): one task per element, at most the walk's `limit`
/// at once, polled on the thread that awaits the call, as [`fanned`] does.
/// The first end `accept` takes as a value ends the race: the tasks still running are
/// dropped, which cancels them, and no element not yet started starts. Where
/// the walk has a deadline, its running out ends the race the same way.
/// The platform part of the race: polling futures is the language below's.
async fn raced<W: Fanned, R, V, L>(
    walk: W,
    f: &impl AsyncFn(W::Item) -> R,
    accept: impl Fn(R) -> Result<V, L>,
) -> Raced<V, L> {
    let cap = walk.task_limit().unwrap_or(usize::MAX).max(1);
    let deadline = walk.deadline();
    let mut items = walk.into_iter();
    let mut more = true;
    let mut lost: Vec<Option<L>> = Vec::new();
    let mut running = Slots::new();
    let mut late = deadline.map(|at| Box::pin(crate::time::sleep_until(at)));
    std::future::poll_fn(|cx| {
        loop {
            if let Some(sleep) = late.as_mut()
                && sleep.as_mut().poll(cx).is_ready()
            {
                running.clear();
                return std::task::Poll::Ready(Raced::Late);
            }
            while more && running.len() < cap {
                match items.next() {
                    Some(item) => {
                        running.push(lost.len(), f(item));
                        lost.push(None);
                    }
                    None => more = false,
                }
            }
            let mut won = None;
            let ended = running.poll_due(cx, |slot, value| match accept(value) {
                Ok(value) => {
                    won = Some(value);
                    false
                }
                Err(end) => {
                    lost[slot] = Some(end);
                    true
                }
            });
            if let Some(won) = won {
                running.clear();
                return std::task::Poll::Ready(Raced::Won(won));
            }
            if running.is_empty() && !more {
                let ends = std::mem::take(&mut lost).into_iter().flatten().collect();
                return std::task::Poll::Ready(Raced::Lost(ends));
            }
            // A task that ended makes room: start the next ones at once.
            if ended == 0 || !more {
                return std::task::Poll::Pending;
            }
        }
    })
    .await
}

/// **`xs.par_iter(race: task::Race::FirstEnds).map(f)`** (ADR-async-v7
/// D48): the first element to end gives its end, a failure included. Over no
/// elements nothing wins, and the race fails with `task::AllFailed` holding
/// no failure. A deadline that ran out first is said for [`ended`].
pub async fn race_first_ends<W: Fanned, R>(
    walk: W,
    f: impl AsyncFn(W::Item) -> R,
) -> Result<R, crate::task::AllFailed> {
    match raced(walk, &f, Ok::<R, std::convert::Infallible>).await {
        Raced::Won(value) => Ok(value),
        Raced::Lost(_) => Err(crate::task::AllFailed::of(Vec::<String>::new())),
        Raced::Late => {
            TIMED_OUT.with(|t| t.set(true));
            Err(crate::task::AllFailed::of(Vec::<String>::new()))
        }
    }
}

/// **`xs.par_iter(race: task::Race::FirstOk).map(f)`** (ADR-async-v7 D48):
/// the first element to end with a value gives it; a failure waits. Where
/// every element fails, and over no elements, the race fails with
/// `task::AllFailed`, the failures in the order of the elements.
pub async fn race_first_ok<W: Fanned, U, E: std::fmt::Display>(
    walk: W,
    f: impl AsyncFn(W::Item) -> Result<U, E>,
) -> Result<U, crate::task::AllFailed> {
    match raced(walk, &f, |end| end).await {
        Raced::Won(value) => Ok(value),
        Raced::Lost(failures) => Err(crate::task::AllFailed::of(failures)),
        Raced::Late => {
            TIMED_OUT.with(|t| t.set(true));
            Err(crate::task::AllFailed::of(Vec::<String>::new()))
        }
    }
}

impl<I> InOrder<I> {
    /// **`par_iter(stack_bytes: n)`** at `user-pool = 1`: the walk runs in
    /// order on this thread, so `n` is checked (below 64 KiB a panic) and
    /// does nothing else, as `limit:` there (ADR-host-primitives-v1 D2).
    #[track_caller]
    pub fn stacked(self, bytes: i64) -> InOrder<I> {
        stack_of(bytes);
        self
    }

    /// Whether an element may still start; the first that may not says so
    /// for [`ended`].
    fn live(&mut self) -> bool {
        if self.done {
            return false;
        }
        if self.deadline.is_some_and(|at| Instant::now() >= at) {
            self.done = true;
            TIMED_OUT.with(|t| t.set(true));
            return false;
        }
        true
    }
}

impl<'a, T: 'a, I: Iterator<Item = &'a T>> InOrder<I> {
    /// The elements copied, the walk's options kept: ahead of
    /// `Iterator::copied`, so a step whose lambda pauses still reads the
    /// `limit:` ([`Fanned`]).
    pub fn copied(self) -> InOrder<std::iter::Copied<I>>
    where
        T: Copy,
    {
        InOrder {
            walk: self.walk.copied(),
            deadline: self.deadline,
            done: self.done,
            limit: self.limit,
            admission: self.admission,
        }
    }

    /// The elements cloned, the walk's options kept, as [`InOrder::copied`].
    pub fn cloned(self) -> InOrder<std::iter::Cloned<I>>
    where
        T: Clone,
    {
        InOrder {
            walk: self.walk.cloned(),
            deadline: self.deadline,
            done: self.done,
            limit: self.limit,
            admission: self.admission,
        }
    }
}

impl<I: Iterator> Iterator for InOrder<I> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        if !self.live() {
            return None;
        }
        self.walk.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.walk.size_hint()
    }
}

impl<I: DoubleEndedIterator> DoubleEndedIterator for InOrder<I> {
    fn next_back(&mut self) -> Option<I::Item> {
        if !self.live() {
            return None;
        }
        self.walk.next_back()
    }
}

impl<I: ExactSizeIterator> ExactSizeIterator for InOrder<I> {}

/// **What the step that ends a walk with `within:` comes to**: its value, or
/// `task::TimedOut` where the deadline ran out first (ADR-async-v7 D27). The
/// lowering writes it around that step.
pub fn ended<T>(value: T) -> Result<T, crate::task::TimedOut> {
    if TIMED_OUT.with(|t| t.replace(false)) {
        return Err(crate::task::TimedOut);
    }
    Ok(value)
}

/// **A `for` over a walk with `within:`**: its elements, worked out first,
/// or `task::TimedOut` where the deadline ran out first.
pub fn listed<I: IntoIterator>(walk: I) -> Result<Vec<I::Item>, crate::task::TimedOut> {
    let all: Vec<I::Item> = walk.into_iter().collect();
    ended(all)
}

/// **Every failure of a `par_iter` walk is kept** (ADR-async-v7 D26, Part II
/// 12.6, #2681): the elements, each a value or a failure, in input order, as
/// the step that ends the walk gathered them (every element was run). The
/// values make the result where none failed; else the first failure in input
/// order is the call's, and each later one joins its `secondary` list, in
/// input order. The list of the others grows on the failure path alone (D28).
/// The lowering writes it around a `collect` of the walk, and around a
/// `for_each` gathered into `()`s; at `user-pool = 1` over the list's
/// own `iter()`, so both settings mean the same.
pub fn kept_failures<C: FromIterator<T>, T, E: crate::error::Joined>(
    items: impl IntoIterator<Item = Result<T, E>>,
) -> Result<C, E> {
    let items = items.into_iter();
    let mut first: Option<E> = None;
    let mut values: Vec<T> = Vec::with_capacity(items.size_hint().0);
    for item in items {
        match (item, &mut first) {
            (Ok(value), None) => values.push(value),
            (Ok(_), Some(_)) => {}
            (Err(error), None) => {
                values = Vec::new();
                first = Some(error);
            }
            (Err(error), Some(held)) => held.joined_by(error),
        }
    }
    match first {
        Some(error) => Err(error),
        None => Ok(values.into_iter().collect()),
    }
}

/// **A list of the elements of a `par_iter` walk, each a value or a
/// failure**, as the walk's `collect::<Vec<_>>()` made it: `std`'s `Vec`, or
/// the block types' [`List`](crate::block::List) where the program lowers to
/// them. [`kept_failures_listed`] takes its buffer over (#2768).
pub trait Results: Sized {
    /// What an element is where it did not fail.
    type Value;
    /// What an element is where it failed.
    type Failure: crate::error::Joined;
    /// The list of the values, of the same kind.
    type Values;
    /// The elements as `std`'s `Vec`, the buffer taken over where it can be.
    fn into_items(self) -> Vec<Result<Self::Value, Self::Failure>>;
    /// The values as the list of this kind, the buffer taken over.
    fn values(values: Vec<Self::Value>) -> Self::Values;
}

impl<T, E: crate::error::Joined> Results for Vec<Result<T, E>> {
    type Value = T;
    type Failure = E;
    type Values = Vec<T>;
    #[inline]
    fn into_items(self) -> Vec<Result<T, E>> {
        self
    }
    #[inline]
    fn values(values: Vec<T>) -> Vec<T> {
        values
    }
}

impl<T, E: crate::error::Joined> Results for crate::block::List<Result<T, E>> {
    type Value = T;
    type Failure = E;
    type Values = crate::block::List<T>;
    #[inline]
    fn into_items(self) -> Vec<Result<T, E>> {
        Vec::from(self)
    }
    #[inline]
    fn values(values: Vec<T>) -> crate::block::List<T> {
        crate::block::List::from(values)
    }
}

/// **[`kept_failures`] where the walk is collected into a list** (#2768,
/// ADR-async-v7 D28): the same values and failures, but where none failed the
/// list the walk's `collect` made becomes the result in its own buffer (a
/// `map` over `std`'s `vec::IntoIter` is collected in place), so the values
/// are neither pushed one by one into a new list nor copied into another.
/// It reads the list once up to the first failure; the failures are joined
/// on the failure path alone.
pub fn kept_failures_listed<L: Results>(items: L) -> Result<L::Values, L::Failure> {
    let items = items.into_items();
    match items.iter().position(Result::is_err) {
        None => Ok(L::values(
            items
                .into_iter()
                .map(|item| match item {
                    Ok(value) => value,
                    Err(_) => unreachable!("no element failed"),
                })
                .collect(),
        )),
        Some(at) => {
            let mut failures = items.into_iter().skip(at).filter_map(Result::err);
            let Some(mut first) = failures.next() else {
                unreachable!("element {at} failed")
            };
            for later in failures {
                crate::error::Joined::joined_by(&mut first, later);
            }
            Err(first)
        }
    }
}

thread_local! {
    /// **The block of the piece this worker runs** (ADR-async-v7 D28): made
    /// the first time an element that places in a block runs here, and kept,
    /// since every element leaves it as empty as it found it (ADR-327 D9,
    /// D10).
    static PIECE: std::cell::OnceCell<crate::block::Block> = const { std::cell::OnceCell::new() };
}

/// **A `par_iter` element that places in a block runs as a task for its
/// memory** (ADR-async-v7 D28, ADR-327 D13): in its piece's block, with a
/// task's budget, at both settings. What it hands back is built outside the
/// block (ADR-327 D9), so the block needs no reset between elements. A full
/// block unwinds that element alone (D19): its failure is
/// `task::OverBudget`, kept among the call's failures ([`kept_failures`],
/// D26), and the other elements go on; any other panic goes on unwinding.
/// The lowering writes it around such a lambda, which it makes hand back a
/// `Result`.
pub fn in_block<A, U, E: From<crate::error::Thrown<crate::task::OverBudget>>>(
    f: impl Fn(A) -> Result<U, E> + Sync + Send,
) -> impl Fn(A) -> Result<U, E> + Sync + Send {
    move |item| {
        PIECE.with(|piece| {
            let block = piece.get_or_init(crate::block::for_a_piece);
            let _entered = crate::block::enter(block);
            match crate::rt::caught(|| f(item)) {
                Ok(done) => done,
                Err(payload) if payload.is::<task_block::OverBudget>() => {
                    Err(E::from(crate::error::Thrown::from(crate::task::OverBudget)))
                }
                Err(payload) => std::panic::resume_unwind(payload),
            }
        })
    }
}

/// A walk over a list this module made, for the walks rayon has only over one.
pub type Listed<T> = rayon::vec::IntoIter<T>;

/// Two listed walks, paired.
pub type Zipped<T, U> = rayon::iter::Zip<Listed<T>, Listed<U>>;

/// The elements of `items`, walked on every core at once.
pub fn iter<T: Sync>(items: &[T]) -> Par<rayon::slice::Iter<'_, T>> {
    Par(items.par_iter(), Run::default())
}

/// **The size a piece of `Bytes` is cut near** where `piece:` is left out
/// (ADR-372 D3, D6): large enough that claiming one costs nothing beside
/// scanning it, small enough that a slow core holds back little.
pub const PIECE_BYTES: usize = 1 << 20;

/// Where the piece that is cut near `at` begins: just after the first `sep` at
/// or after `at`, the start for `0`, the end where no `sep` follows.
fn cut_after(bytes: &[u8], sep: u8, at: usize) -> usize {
    if at == 0 {
        return 0;
    }
    if at >= bytes.len() {
        return bytes.len();
    }
    memchr::memchr(sep, &bytes[at..]).map_or(bytes.len(), |found| at + found + 1)
}

/// **The pieces of `bytes` that each end just after a `sep`**
/// (`b.par_pieces(sep; piece:)`, ADR-372 D3, D4): piece `k` is cut near
/// `k * piece` and runs to where piece `k + 1` begins, so every byte is in
/// exactly one; a piece that a record longer than `piece` leaves empty is
/// none. Each piece is its own claim: a worker that is done takes the next
/// one while the work runs.
#[track_caller]
pub fn pieces<'a, B: AsRef<[u8]> + ?Sized>(
    bytes: &'a B,
    sep: u8,
    piece: Option<i64>,
) -> Par<impl ParallelIterator<Item = &'a [u8]> + 'a> {
    let bytes = bytes.as_ref();
    let size = piece.map_or(PIECE_BYTES, |n| at_least_one("piece", n));
    let count = bytes.len().div_ceil(size);
    Par(
        (0..count)
            .into_par_iter()
            .with_max_len(1)
            .map(move |k| piece_at(bytes, sep, size, k))
            .filter(|cut| !cut.is_empty()),
        Run::default(),
    )
}

/// [`pieces`] at `user-pool = 1` (ADR-372 D7): the same pieces, in
/// order, on this thread.
#[track_caller]
pub fn pieces_in_order<'a, B: AsRef<[u8]> + ?Sized>(
    bytes: &'a B,
    sep: u8,
    piece: Option<i64>,
) -> impl Iterator<Item = &'a [u8]> + 'a {
    let bytes = bytes.as_ref();
    let size = piece.map_or(PIECE_BYTES, |n| at_least_one("piece", n));
    let count = bytes.len().div_ceil(size);
    (0..count)
        .map(move |k| piece_at(bytes, sep, size, k))
        .filter(|cut| !cut.is_empty())
}

/// Piece `k` of `bytes` cut near every `size` bytes.
fn piece_at(bytes: &[u8], sep: u8, size: usize, k: usize) -> &[u8] {
    let start = cut_after(bytes, sep, k.saturating_mul(size));
    let end = cut_after(bytes, sep, (k + 1).saturating_mul(size));
    &bytes[start..end]
}

/// **A walk's lambda, its thread's text emptied after each call**
/// ([ADR-output-buffering-v1](../../../docs/specification/adr/adr-output-buffering-v1.md)
/// D3.6): an element's text goes out before the piece it is in hands back its
/// result, and none stays behind on a worker of the pool.
fn emptied<A, R>(f: impl Fn(A) -> R + Sync + Send) -> impl Fn(A) -> R + Sync + Send {
    move |item| {
        let out = f(item);
        crate::io::out_point();
        out
    }
}

impl<I> Par<I> {
    /// **`par_iter(stack_bytes: n)`** (ADR-host-primitives-v1 D2): the step
    /// that ends the walk runs on workers with stacks of `n` bytes; below
    /// 64 KiB a panic, naming it.
    #[track_caller]
    pub fn stacked(mut self, bytes: i64) -> Par<I> {
        self.1.stack = Some(stack_of(bytes));
        self
    }
}

impl<I: ParallelIterator> Par<I> {
    /// Each element through a function, on every core.
    pub fn map<U: Send, F: Fn(I::Item) -> U + Sync + Send>(
        self,
        f: F,
    ) -> Par<rayon::iter::Map<I, impl Fn(I::Item) -> U + Sync + Send>> {
        Par(self.0.map(emptied(f)), self.1)
    }

    /// Only the elements the function says yes to.
    pub fn filter<F: Fn(&I::Item) -> bool + Sync + Send>(
        self,
        f: F,
    ) -> Par<rayon::iter::Filter<I, impl Fn(&I::Item) -> bool + Sync + Send>> {
        let kept = move |item: &I::Item| {
            let keep = f(item);
            crate::io::out_point();
            keep
        };
        Par(self.0.filter(kept), self.1)
    }

    /// Each element through a function that keeps it, drops it or hands back
    /// something in its place: the lowering of a `filter` whose lambda can
    /// fail, which keeps the failure as an element (#2736, #2681).
    pub fn filter_map<U: Send, F: Fn(I::Item) -> Option<U> + Sync + Send>(
        self,
        f: F,
    ) -> Par<rayon::iter::FilterMap<I, impl Fn(I::Item) -> Option<U> + Sync + Send>> {
        Par(self.0.filter_map(emptied(f)), self.1)
    }

    /// Each element through a function, for what the function does.
    pub fn for_each<F: Fn(I::Item) + Sync + Send>(self, f: F) {
        let Par(walk, run) = self;
        let f = emptied(f);
        run.end(move || walk.for_each(f))
    }

    /// Views of values that copy, as the values (ADR-231 D1).
    pub fn copied<'a, T: Copy + Send + Sync + 'a>(self) -> Par<rayon::iter::Copied<I>>
    where
        I: ParallelIterator<Item = &'a T>,
    {
        Par(self.0.copied(), self.1)
    }

    /// Everything the walk produces, in the list's order, as what the place it
    /// goes declares - a list where nothing does (ADR-collections-v4 D35).
    pub fn collect<C: FromParallelIterator<I::Item> + Send>(self) -> C {
        let Par(walk, run) = self;
        run.end(move || walk.collect())
    }

    /// The elements as a list, for the walks rayon has only over one, and
    /// what the walk carries on.
    fn listed(self) -> (Vec<I::Item>, Run) {
        let Par(walk, run) = self;
        let all = run.limited(move || walk.collect());
        (all, run)
    }

    /// **Every element folded into accumulators that are merged into one**
    /// (`fold(init, step, merge; order:, limit:)`,
    /// [ADR-372](../../../docs/specification/adr/adr-372.md) D2, D4, D5).
    /// `init` makes each accumulator; over no elements the result is one it
    /// made. Pieces are claimed while the work runs: rayon splits a run when a
    /// worker is idle.
    ///
    /// * `Kept`: one accumulator per run that lies together, merged in input
    ///   order.
    /// * `Any`: one accumulator per worker thread, kept across every piece it
    ///   claims, merged in the order the slots are read.
    #[track_caller]
    pub fn fold_merged<A, M, S, G>(
        self,
        init: M,
        step: S,
        merge: G,
        order: Order,
        limit: Option<i64>,
    ) -> A
    where
        I: Send,
        A: Send,
        M: Fn() -> A + Sync + Send,
        S: Fn(A, I::Item) -> A + Sync + Send,
        G: Fn(A, A) -> A + Sync + Send,
    {
        // **A walk's own `limit:` caps its fold's** (ADR-async-v7 D15: a task
        // is under every limit around it).
        let limit = written_limit(limit);
        let Par(walk, run) = self;
        let limit = run.limit.into_iter().chain(limit).min();
        // **Each step and merge empties its thread's text** (D3.6 of
        // ADR-output-buffering-v1: a piece's text goes out before the fold
        // hands back its result).
        let init = move || {
            let acc = init();
            crate::io::out_point();
            acc
        };
        let step = move |acc, item| {
            let acc = step(acc, item);
            crate::io::out_point();
            acc
        };
        let merge = move |a, b| {
            let acc = merge(a, b);
            crate::io::out_point();
            acc
        };
        crate::io::out_point();
        let folded = on_workers(limit, move || match order {
            Order::Kept => walk
                .fold(&init, &step)
                .reduce_with(&merge)
                .unwrap_or_else(&init),
            Order::Any => {
                // **One slot per thread of the pool**: a thread takes its
                // accumulator back for each piece it claims, and puts it back
                // when the piece is done. A step that itself walks in parallel
                // may let the thread claim another piece in between; the
                // second accumulator is merged into the slot, which `Any`
                // allows.
                let threads = rayon::current_num_threads().max(1);
                let slots: Vec<Mutex<Option<A>>> = (0..threads).map(|_| Mutex::new(None)).collect();
                let slot = || {
                    let at = rayon::current_thread_index().unwrap_or(0) % threads;
                    slots[at]
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                };
                // No lock is held while `init` or `merge` runs: either may walk
                // in parallel itself and come back to this thread's slot.
                walk.fold(
                    || {
                        let taken = slot().take();
                        taken.unwrap_or_else(&init)
                    },
                    &step,
                )
                .for_each(|acc| {
                    let mut acc = acc;
                    loop {
                        let before = {
                            let mut held = slot();
                            match held.take() {
                                Some(before) => before,
                                None => {
                                    *held = Some(acc);
                                    break;
                                }
                            }
                        };
                        acc = merge(before, acc);
                    }
                });
                slots
                    .into_iter()
                    .filter_map(|held| {
                        held.into_inner()
                            .unwrap_or_else(|poisoned| poisoned.into_inner())
                    })
                    .reduce(&merge)
                    .unwrap_or_else(&init)
            }
        });
        run.settle();
        folded
    }

    /// How many elements the walk produces.
    pub fn count(self) -> usize {
        let Par(walk, run) = self;
        run.end(move || walk.count())
    }

    /// The elements added up, in pieces on every core (#3510).
    pub fn sum<S>(self) -> S
    where
        S: Send + std::iter::Sum<I::Item> + std::iter::Sum<S>,
    {
        let Par(walk, run) = self;
        run.end(move || walk.sum())
    }

    /// The element at a position, or nothing where there are fewer.
    pub fn nth(self, at: i64) -> Option<I::Item> {
        let (all, run) = self.listed();
        run.settle();
        let at = usize::try_from(at).ok()?;
        all.into_iter().nth(at)
    }

    /// Every element written one after another with this text between them.
    pub fn join(self, separator: &str) -> crate::block::Text
    where
        I::Item: std::fmt::Display,
    {
        let Par(walk, run) = self;
        let texts: Vec<String> = run.end(move || walk.map(|item| item.to_string()).collect());
        crate::block::Text::from(texts.join(separator))
    }

    /// The same elements, from the last to the first.
    pub fn rev(self) -> Par<rayon::iter::Rev<Listed<I::Item>>> {
        let (all, run) = self.listed();
        Par(all.into_par_iter().rev(), run)
    }

    /// The first `n` elements.
    pub fn take(self, n: usize) -> Par<rayon::iter::Take<Listed<I::Item>>> {
        let (all, run) = self.listed();
        Par(all.into_par_iter().take(n), run)
    }

    /// Everything after the first `n` elements.
    pub fn skip(self, n: usize) -> Par<rayon::iter::Skip<Listed<I::Item>>> {
        let (all, run) = self.listed();
        Par(all.into_par_iter().skip(n), run)
    }

    /// The first element, and then every `step`-th after it. A step of `0`
    /// aborts, as the language below's does.
    pub fn step_by(self, step: usize) -> Par<rayon::iter::StepBy<Listed<I::Item>>> {
        assert!(step != 0, "step_by: a step of 0 would never move");
        let (all, run) = self.listed();
        Par(all.into_par_iter().step_by(step), run)
    }

    /// Pairs, one element of each, until the shorter ends.
    pub fn zip<J: IntoIterator>(self, other: J) -> Par<Zipped<I::Item, J::Item>>
    where
        J::Item: Send,
    {
        let other: Vec<J::Item> = other.into_iter().collect();
        let (all, run) = self.listed();
        Par(all.into_par_iter().zip(other.into_par_iter()), run)
    }
}

/// **A `for` over one** works out every element on every core, and then runs
/// the loop's body over them in the list's order.
impl<I: ParallelIterator> IntoIterator for Par<I> {
    type Item = I::Item;
    type IntoIter = std::vec::IntoIter<I::Item>;
    fn into_iter(self) -> Self::IntoIter {
        let (all, run) = self.listed();
        run.settle();
        all.into_iter()
    }
}

/// **Walks of one item joined by a list, an `if` or a `match` are an
/// `Either` of them** (ADR-chain-loop-v2 D7, #2606): two lambdas are two
/// Rust types, so the emitter writes each of `n` walks as its place in
/// `Either<A, Either<B, ..>>` (`left`, `right`), which rayon walks on every
/// core and the language below's `Iterator` walks at `user-code: no`, where
/// a `par_iter` is the list's `iter()`.
pub trait OneOf: Sized {
    /// The walk as the left of a pair.
    type Left<R>;
    /// The walk as the right of a pair.
    type Right<L>;
    /// The walk as the left of a pair.
    fn one_of_left<R>(self) -> Self::Left<R>;
    /// The walk as the right of a pair.
    fn one_of_right<L>(self) -> Self::Right<L>;
}

impl<I> OneOf for Par<I> {
    type Left<R> = Par<rayon::iter::Either<I, R>>;
    type Right<L> = Par<rayon::iter::Either<L, I>>;
    fn one_of_left<R>(self) -> Self::Left<R> {
        Par(rayon::iter::Either::Left(self.0), self.1)
    }
    fn one_of_right<L>(self) -> Self::Right<L> {
        Par(rayon::iter::Either::Right(self.0), self.1)
    }
}

impl<I: Iterator> OneOf for I {
    type Left<R> = rayon::iter::Either<I, R>;
    type Right<L> = rayon::iter::Either<L, I>;
    fn one_of_left<R>(self) -> Self::Left<R> {
        rayon::iter::Either::Left(self)
    }
    fn one_of_right<L>(self) -> Self::Right<L> {
        rayon::iter::Either::Right(self)
    }
}

/// A walk as the left of a pair of walks (`OneOf`, #2606).
pub fn left<W: OneOf, R>(walk: W) -> W::Left<R> {
    walk.one_of_left()
}

/// A walk as the right of a pair of walks (`OneOf`, #2606).
pub fn right<W: OneOf, L>(walk: W) -> W::Right<L> {
    walk.one_of_right()
}
