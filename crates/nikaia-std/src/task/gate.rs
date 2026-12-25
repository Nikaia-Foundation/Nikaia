//! **How many tasks of one form run at once** ([ADR-async-v7](../../../../docs/specification/adr/adr-async-v7.md)
//! D15, D18): the gate of an `async(limit: n, admission: s) { … }`.
//!
//! The main line starts the tasks of a group in written order. Where the gate
//! of the group has no free place, the next task is queued, unstarted, and
//! the main line goes on (D37); where it next pauses or waits, the running
//! tasks are polled and the queued ones start as places free, in written
//! order ([`Waiting`]). A statement task queues as any other does. A place is free where fewer than `n` hold one and the
//! strategy ([`Admission`]) lets one more start; where none runs, one starts
//! whatever the strategy says, so a group always ends. A task is under every
//! gate around it, in its function and in the tasks whose bodies started it,
//! and holds a place in each until it ends, is cancelled or crashes
//! ([`Frame`]); while it waits for its own children it gives its places back
//! and takes them again before it goes on (D38).

use crate::rt::Moment;
use crate::rt::sync::Mutex;
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, Ordering};
use std::time::Duration;

use super::{Admission, Decision, Load};

/// **`limit: n` as the gate takes it**: a value below `1` panics where the
/// group starts, naming the option (D15), as a fold's does (ADR-372 D6).
#[track_caller]
pub fn limit(n: i64) -> usize {
    if n < 1 {
        crate::abort::panic(format!("`limit:` is {n}, and it has to be at least 1"));
    }
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// **`admission: s` as the gate takes it** (D18): sendable, since a task
/// moved to the pool carries the gates around it and asks their strategies
/// on a worker thread (D45).
pub fn admitted(strategy: impl Admission + Send + 'static) -> Box<dyn Admission + Send> {
    Box::new(strategy)
}

/// **`admission: s` on a form that starts one task whose task never
/// pauses** (D15, D18): the strategy is asked where the task starts, and the
/// task runs there to its end whatever it says, as every task that never
/// pauses does (D20 at `user-pool = 1`): none of its form runs then.
pub fn asked(mut strategy: Box<dyn Admission>) {
    crate::block::granted(strategy.decide(load_of(0, 1)).budget);
}

/// **`admission: s` on `async(detached) fn { … }`** (D15, D18), which may
/// run on another thread.
pub fn admitted_sent(strategy: impl Admission + Send + 'static) -> Box<dyn Admission + Send> {
    Box::new(strategy)
}

/// **A detached task waits, unstarted, until its strategy admits it** (D15,
/// D18, D37): awaited first in its body, the strategy asked on each beat of
/// the runtime until it lets the task start, or after the time its decision
/// names (D51 rule 5). Its block is in place already, empty, and takes the
/// decision's budget before the body runs (ADR-327 D15).
pub async fn admission_first(mut strategy: Box<dyn Admission + Send>) {
    let mut since = crate::rt::now();
    let mut again: Option<Moment> = None;
    std::future::poll_fn(|cx| {
        let now = crate::rt::now();
        if let Some(at) = again
            && now < at
        {
            ask_again(cx, again);
            return std::task::Poll::Pending;
        }
        let mut load = load_of(0, 1);
        load.elapsed = now.saturating_duration_since(since);
        since = now;
        let decision = decided(load, |load| strategy.decide(load));
        if decision.start > 0 {
            crate::block::budget_running(decision.budget);
            return std::task::Poll::Ready(());
        }
        again = decision.again.and_then(|wait| now.checked_add(wait));
        ask_again(cx, again);
        std::task::Poll::Pending
    })
    .await
}

/// **A strategy that started none is asked again** (ADR-async-v7 D51 rule
/// 5): at `at`, the time its decision named, the clock armed for it as a
/// `sleep` arms it ([`crate::rt::timer`]); without one, at the next round.
fn ask_again(cx: &std::task::Context<'_>, at: Option<Moment>) {
    match at {
        Some(at) => crate::rt::wake_at(cx, at),
        None => cx.waker().wake_by_ref(),
    }
}

/// The load a strategy is shown: `running` and `waiting` tasks of its form,
/// the descriptors and the memory, as admission keeps them ([`kept`]).
pub(crate) fn load_of(running: i64, waiting: i64) -> Load {
    let machine = kept();
    Load {
        running,
        waiting,
        descriptors_in_use: machine.descriptors_in_use,
        descriptors_allowed: machine.descriptors_allowed,
        memory_reported: machine.memory_reported,
        memory_held: i64::try_from(crate::block::held()).unwrap_or(i64::MAX),
        ended: 0,
        elapsed: Duration::ZERO,
        shortest: Duration::ZERO,
        started: 0,
        halted_first: 0,
    }
}

/// **The figures of the machine a strategy reads**: the descriptors in use
/// and allowed and the memory the system reports.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Machine {
    descriptors_in_use: i64,
    descriptors_allowed: i64,
    memory_reported: i64,
}

/// **Asks between two reads of the machine** (#3520): each read costs the
/// system calls of `/proc` and `/sys`, about 40k instructions, which a
/// start paid every time; read once per this many asks, and before a
/// refusal ([`fresh_for_refusal`]), a start costs a few hundred.
const READ_EVERY: u32 = 1024;

/// The figures last read ([`read_machine`]), and the asks since that read:
/// `0` before the first, `1` right after one.
static KEPT_IN_USE: AtomicI64 = AtomicI64::new(0);
static KEPT_ALLOWED: AtomicI64 = AtomicI64::new(0);
static KEPT_MEMORY: AtomicI64 = AtomicI64::new(0);
static KEPT_ASKS: AtomicU32 = AtomicU32::new(0);

/// **The machine as admission keeps it** (#3520): read at the first ask and
/// once per [`READ_EVERY`] asks after; between reads, the figures of the last
/// one. Two threads that ask at once may both read; the figures stay the
/// machine's either way.
fn kept() -> Machine {
    let asks = KEPT_ASKS.fetch_add(1, Ordering::Relaxed);
    if asks == 0 || asks >= READ_EVERY {
        return read_machine();
    }
    Machine {
        descriptors_in_use: KEPT_IN_USE.load(Ordering::Relaxed),
        descriptors_allowed: KEPT_ALLOWED.load(Ordering::Relaxed),
        memory_reported: KEPT_MEMORY.load(Ordering::Relaxed),
    }
}

/// The machine read now, and kept for the asks that follow.
fn read_machine() -> Machine {
    let machine = Machine {
        descriptors_in_use: descriptors_in_use(),
        descriptors_allowed: descriptors_allowed(),
        memory_reported: memory_reported(),
    };
    KEPT_IN_USE.store(machine.descriptors_in_use, Ordering::Relaxed);
    KEPT_ALLOWED.store(machine.descriptors_allowed, Ordering::Relaxed);
    KEPT_MEMORY.store(machine.memory_reported, Ordering::Relaxed);
    KEPT_ASKS.store(1, Ordering::Relaxed);
    machine
}

/// **A refusal is made on a fresh read** (#3520): where a decision on `load`,
/// shown the kept figures, started none, the machine is read again; where
/// its figures differ from the kept ones, the load to ask again on, else
/// `None` and the refusal stands. A load read at this very ask is fresh
/// already. The task counts of the load went to the first ask, so the second
/// is shown none of them (the time since the first is all but none).
fn fresh_for_refusal(load: &Load) -> Option<Load> {
    if KEPT_ASKS.load(Ordering::Relaxed) <= 1 {
        return None;
    }
    let machine = read_machine();
    let shown = Machine {
        descriptors_in_use: load.descriptors_in_use,
        descriptors_allowed: load.descriptors_allowed,
        memory_reported: load.memory_reported,
    };
    if machine == shown {
        return None;
    }
    Some(Load {
        descriptors_in_use: machine.descriptors_in_use,
        descriptors_allowed: machine.descriptors_allowed,
        memory_reported: machine.memory_reported,
        ended: 0,
        elapsed: Duration::ZERO,
        shortest: Duration::ZERO,
        started: 0,
        halted_first: 0,
        ..*load
    })
}

/// **A strategy's decision, a refusal made on a fresh read** (#3520).
fn decided(load: Load, mut decide: impl FnMut(Load) -> Decision) -> Decision {
    let decision = decide(load);
    if decision.start > 0 {
        return decision;
    }
    match fresh_for_refusal(&load) {
        Some(fresh) => decide(fresh),
        None => decision,
    }
}

/// **How admission reads the machine, where the program installed it**
/// (ADR-threads-v3 D9): [`load_of`], set by [`install`]
/// (`rt::install_admission`), which the generated `main` calls where the
/// program can start a task. Reached through this pointer alone, so a
/// program that installs none reads no descriptor or memory figure.
static ADMISSION: std::sync::OnceLock<fn(i64, i64) -> Load> = std::sync::OnceLock::new();

/// Install admission's view of the machine (ADR-threads-v3 D9).
pub(crate) fn install() {
    let _ = ADMISSION.set(load_of);
}

/// **The load `main`'s budget is decided on** (ADR-327 D14, D15): the
/// machine's, where admission is installed; else no figure of the system,
/// so the budget is the runtime's own (supervisor on #3711, 2026-12-13:
/// main's own budget reads no `Load` where admission is not installed).
pub(crate) fn load_of_the_program(running: i64, waiting: i64) -> Load {
    if let Some(load) = ADMISSION.get() {
        return load(running, waiting);
    }
    Load {
        running,
        waiting,
        descriptors_in_use: 0,
        descriptors_allowed: 0,
        memory_reported: 0,
        memory_held: i64::try_from(crate::block::held()).unwrap_or(i64::MAX),
        ended: 0,
        elapsed: Duration::ZERO,
        shortest: Duration::ZERO,
        started: 0,
        halted_first: 0,
    }
}

/// **The rest of a task, as a gate polls it**: `true` where it ended.
pub trait Pollable {
    fn poll_here(&self, cx: &mut std::task::Context<'_>) -> bool;
    /// Whether it started and has not ended yet.
    fn running(&self) -> bool;
    /// Whether it waits, unstarted, for a place (D37).
    fn queued(&self) -> bool;
    /// Whether it ended: its gate keeps it no longer (#3237).
    fn ended(&self) -> bool;
    /// Start it, a place being free: it runs to its first pause. `true`
    /// where it ended there.
    fn begin(&self, cx: &mut std::task::Context<'_>) -> bool;
    /// Whether it was given its task: one not yet (a deferred task before
    /// `start()`) may be queued without its gate being told (#3251).
    fn began(&self) -> bool;
    /// It joins the gate's list of due tasks as its `id`-th task (#3251).
    fn register(&self, line: &Rc<super::group::Due>, id: u64);
}

impl Pollable for super::group::Rested<'_> {
    fn poll_here(&self, cx: &mut std::task::Context<'_>) -> bool {
        self.is_running() && self.poll_in_place(cx)
    }

    fn running(&self) -> bool {
        self.is_running()
    }

    fn queued(&self) -> bool {
        self.is_queued()
    }

    fn ended(&self) -> bool {
        self.is_ended()
    }

    fn began(&self) -> bool {
        self.has_begun()
    }

    fn register(&self, line: &Rc<super::group::Due>, id: u64) {
        Rested::register(self, line, id);
    }

    fn begin(&self, cx: &mut std::task::Context<'_>) -> bool {
        Rested::begin(self, cx)
    }
}

use super::group::Rested;

/// **The gate of one `async { … }`** (D15, D18, D37): the places, how many
/// are held, and the strategy. The tasks hold a place through it
/// ([`Gate::occupy`], [`Frame`]); it keeps nothing of theirs. Shared: the
/// tasks a task's body starts, in another function, are under it too (D15).
///
/// **Its count is plain or atomic** (D18): atomic ([`Gate::sent`]) where the
/// compiler moves a task under it to the pool (D45), since its places are
/// then taken and given back on whichever thread a task starts or ends;
/// plain ([`Gate::new`]) where no task under it moves. A moved task whose
/// frame holds a plain gate stays in place ([`super::moved`]).
#[derive(Clone)]
pub struct Gate {
    inner: Counted,
}

#[derive(Clone)]
enum Counted {
    Plain(Rc<PlainGate>),
    Sent(Arc<SentGate>),
}

/// A gate whose tasks all stay on its thread.
type PlainGate = GateInner<RefCell<GateState>, RefCell<Box<dyn Admission>>>;

/// A gate a task under it moves with (D18, D45).
type SentGate = GateInner<Mutex<GateState>, Mutex<Box<dyn Admission + Send>>>;

struct GateInner<S, A> {
    limit: usize,
    admission: A,
    state: S,
}

struct GateState {
    /// Tasks holding a place.
    running: usize,
    /// Starts the last decision left.
    allowance: i64,
    /// The budget the last decision gives each of them (ADR-327 D15).
    budget: i64,
    /// What waits for a place to free: woken where one does.
    wanting: Vec<std::task::Waker>,
    /// **What the strategy reads of the tasks** since the last decision
    /// (ADR-async-v7 D51): how many ended, the shortest time one took
    /// from its start to its end, how many started and how many reached
    /// their first halt, their first pause or their end.
    ended: i64,
    shortest: Option<Duration>,
    started: i64,
    halted_first: i64,
    /// Where the last decision's time starts: the clock as the gate read it
    /// at that decision, or at the first task's start before any; `elapsed`
    /// runs from here to the next decision, which reads the clock (D51).
    since: Option<Moment>,
    /// The starts the last decision gave, which bound D49's queue (D51).
    granted: i64,
    /// Whether the last decision started none: the task that asked is asked
    /// again at the next round, so a strategy delays a start and never
    /// withholds it (D51).
    withheld: bool,
    /// **When a decision that started none asked to be asked again** (D51
    /// rule 5): not asked before, unless a task of the gate ends first.
    again_at: Option<Moment>,
}

impl GateState {
    fn new() -> Self {
        GateState {
            running: 0,
            allowance: 0,
            budget: 0,
            wanting: Vec::new(),
            ended: 0,
            shortest: None,
            started: 0,
            halted_first: 0,
            since: None,
            granted: 0,
            withheld: false,
            again_at: None,
        }
    }

    /// A task of the gate started at `at`.
    fn started(&mut self, at: Moment) {
        self.started = self.started.saturating_add(1);
        self.since.get_or_insert(at);
    }

    /// A task of the gate reached its first pause or its end (D51).
    fn halted_first(&mut self) {
        self.halted_first = self.halted_first.saturating_add(1);
    }

    /// A task of the gate that started at `from` ended at `at`.
    fn ended(&mut self, from: Moment, at: Moment) {
        let took = at.saturating_duration_since(from);
        self.ended = self.ended.saturating_add(1);
        self.again_at = None;
        self.shortest = Some(self.shortest.map_or(took, |s| s.min(took)));
        self.since.get_or_insert(from);
    }

    /// **The load a decision is shown** (D18, D51): the tasks running
    /// and `waiting`, and what started, halted first and ended since the
    /// last decision, which this one takes, so the next counts from here.
    /// The decision reads the clock once.
    fn load(&mut self, waiting: i64) -> Load {
        let mut load = load_of(self.running as i64, waiting);
        load.ended = std::mem::take(&mut self.ended);
        load.shortest = self.shortest.take().unwrap_or(Duration::ZERO);
        load.started = std::mem::take(&mut self.started);
        load.halted_first = std::mem::take(&mut self.halted_first);
        let now = crate::rt::now();
        if let Some(since) = self.since {
            load.elapsed = now.saturating_duration_since(since);
        }
        self.since = Some(now);
        load
    }
}

thread_local! {
    /// **The places an atomic gate gave a task about to start** (D15, D18):
    /// taken with the check that found room, so two threads never both find
    /// the last place free; the task's [`Frame`] takes them over where it
    /// starts, and a start that ends without it gives them back
    /// ([`release_reserved`]).
    static RESERVED: crate::rt::Kept<RefCell<Vec<Gate>>> =
        const { crate::rt::kept(RefCell::new(Vec::new())) };
}

/// **A start ended**: the places reserved on this thread that its task did
/// not take over are given back (its group was cancelled before it ran).
pub(crate) fn release_reserved() {
    let gates: Vec<Gate> = RESERVED.with(|reserved| std::mem::take(&mut *reserved.borrow_mut()));
    for gate in gates {
        gate.give_place();
    }
}

impl Gate {
    /// A gate whose count is plain: no task under it moves (D18).
    pub fn new(limit: usize, admission: Box<dyn Admission>) -> Self {
        Gate {
            inner: Counted::Plain(Rc::new(GateInner {
                limit,
                admission: RefCell::new(admission),
                state: RefCell::new(GateState::new()),
            })),
        }
    }

    /// **A gate whose count is atomic** (D18): the compiler moves a task
    /// under it to the pool (D45).
    pub fn sent(limit: usize, admission: Box<dyn Admission + Send>) -> Self {
        Gate {
            inner: Counted::Sent(Arc::new(GateInner {
                limit,
                admission: Mutex::new(admission),
                state: Mutex::new(GateState::new()),
            })),
        }
    }

    /// Whether its count is atomic, so a moved task may carry it.
    pub(crate) fn crosses(&self) -> bool {
        matches!(self.inner, Counted::Sent(_))
    }

    /// Its `limit:`, `usize::MAX` where the form writes none.
    fn limit(&self) -> usize {
        match &self.inner {
            Counted::Plain(gate) => gate.limit,
            Counted::Sent(gate) => gate.limit,
        }
    }

    fn same(&self, other: &Gate) -> bool {
        match (&self.inner, &other.inner) {
            (Counted::Plain(a), Counted::Plain(b)) => Rc::ptr_eq(a, b),
            (Counted::Sent(a), Counted::Sent(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }

    fn with_state<R>(&self, f: impl FnOnce(&mut GateState) -> R) -> R {
        match &self.inner {
            Counted::Plain(gate) => f(&mut gate.state.borrow_mut()),
            Counted::Sent(gate) => f(&mut held(&gate.state)),
        }
    }

    fn take_place(&self) {
        self.with_state(|state| state.running += 1);
    }

    /// **The place a task starting now holds**: the one reserved for it
    /// where the count is atomic, else one taken now.
    fn claim(&self) {
        if self.crosses() {
            let reserved = RESERVED.with(|reserved| {
                let mut reserved = reserved.borrow_mut();
                let at = reserved.iter().rposition(|gate| gate.same(self))?;
                reserved.remove(at);
                Some(())
            });
            if reserved.is_some() {
                return;
            }
        }
        self.take_place();
    }

    /// A place freed: what waits for one is woken.
    fn give_place(&self) {
        self.give_place_ended(None);
    }

    /// **A task of the gate started now**, at `at`: the clock read once for
    /// every gate it starts under (D51).
    fn started(&self, at: Moment) {
        self.with_state(|state| state.started(at));
    }

    /// **A task ended**: `ended` holds its start and end, counted for the
    /// strategy (D51); its place, where `give` says it holds one, is freed.
    fn task_ended(&self, from: Moment, at: Moment, give: bool) {
        if give {
            self.give_place_ended(Some((from, at)));
        } else {
            self.with_state(|state| state.ended(from, at));
        }
    }

    fn give_place_ended(&self, ended: Option<(Moment, Moment)>) {
        let wanting = self.with_state(|state| {
            if let Some((from, at)) = ended {
                state.ended(from, at);
            }
            state.running = state.running.saturating_sub(1);
            std::mem::take(&mut state.wanting)
        });
        for waker in wanting {
            waker.wake();
        }
    }

    /// **Wake `cx` where a place frees**, or where the strategy started
    /// none, at the time its decision named or else at the next round: it is
    /// asked again then, since it may delay a start and never withhold it
    /// (D51).
    fn want(&self, cx: &std::task::Context<'_>) {
        let (withheld, at) = self.with_state(|state| {
            if !state.wanting.iter().any(|w| w.will_wake(cx.waker())) {
                state.wanting.push(cx.waker().clone());
            }
            (state.withheld, state.again_at)
        });
        if withheld {
            ask_again(cx, at);
        }
    }

    /// **A task of the gate reached its first pause or its end**, counted
    /// for the strategy (D51).
    fn halted_first(&self) {
        self.with_state(GateState::halted_first);
    }

    /// **The starts the last decision gave** (D49, D51), `0` before one.
    fn granted(&self) -> i64 {
        self.with_state(|state| state.granted)
    }

    /// Whether the next task may start now, `waiting` of them wanting to:
    /// fewer than `limit` hold a place and the strategy lets one more start,
    /// or none holds one ([`room_in_all`]). A start it allows is counted.
    pub fn room(&self) -> bool {
        self.room_for(1)
    }

    fn room_for(&self, waiting: i64) -> bool {
        room_in_all(std::slice::from_ref(self), waiting)
    }

    /// **The place a task holds** from its start to its end, its cancel or
    /// its crash; taken where the task starts.
    pub fn occupy(&self) -> Placed<'_> {
        self.claim();
        let started = crate::rt::now();
        self.started(started);
        Placed {
            gate: self,
            started,
        }
    }

    /// **A place waited for** by a task of `async(race, limit: n)`
    /// ([ADR-async-v7](../../../../docs/specification/adr/adr-async-v7.md)
    /// D44, D15): the task waits, unstarted, until the gate has room, and
    /// holds the place until it ends or loses.
    pub async fn place(&self) -> Placed<'_> {
        std::future::poll_fn(|cx| {
            if self.room() {
                return std::task::Poll::Ready(());
            }
            self.want(cx);
            std::task::Poll::Pending
        })
        .await;
        self.occupy()
    }
}

/// The state of one gate, held while its room is checked.
enum Held<'a> {
    Plain(std::cell::RefMut<'a, GateState>),
    Sent(crate::rt::sync::MutexGuard<'a, GateState>),
}

impl Held<'_> {
    fn state(&mut self) -> &mut GateState {
        match self {
            Held::Plain(state) => state,
            Held::Sent(state) => state,
        }
    }
}

/// **A place in every gate of `gates`**, `waiting` tasks wanting one, as
/// one step (D15, D18): the states of all are held, atomic ones taken in the
/// order of their addresses so two threads never wait on each other, and
/// checked in the gates' order, the first without room ending the check.
/// Where all have room, each atomic gate's place is reserved for the task
/// about to start ([`Gate::claim`]); a plain gate's is taken where the task
/// starts. Where none runs, one starts whatever the strategy says, so it is
/// not asked: a group whose tasks run one after the other never counts
/// descriptors. It has the budget of the gate's last decision, or the
/// program's before the first (ADR-327 D15).
fn room_in_all(gates: &[Gate], waiting: i64) -> bool {
    let mut order: Vec<usize> = (0..gates.len()).collect();
    order.sort_by_key(|&at| match &gates[at].inner {
        Counted::Plain(_) => 0,
        Counted::Sent(gate) => Arc::as_ptr(gate) as usize,
    });
    let mut states: Vec<Option<Held<'_>>> = (0..gates.len()).map(|_| None).collect();
    for at in order {
        states[at] = Some(match &gates[at].inner {
            Counted::Plain(gate) => Held::Plain(gate.state.borrow_mut()),
            Counted::Sent(gate) => Held::Sent(held(&gate.state)),
        });
    }
    for (gate, state) in gates.iter().zip(states.iter_mut()) {
        let Some(state) = state.as_mut() else {
            return false;
        };
        let state = state.state();
        let room = match &gate.inner {
            Counted::Plain(inner) => room_in(state, inner.limit, waiting, |load| {
                inner.admission.borrow_mut().decide(load)
            }),
            Counted::Sent(inner) => room_in(state, inner.limit, waiting, |load| {
                held(&inner.admission).decide(load)
            }),
        };
        if !room {
            return false;
        }
    }
    for (gate, state) in gates.iter().zip(states.iter_mut()) {
        if let (Counted::Sent(_), Some(state)) = (&gate.inner, state.as_mut()) {
            state.state().running += 1;
            RESERVED.with(|reserved| reserved.borrow_mut().push(gate.clone()));
        }
    }
    true
}

/// The room of one gate, its state held: `decide` asks its strategy.
fn room_in(
    state: &mut GateState,
    limit: usize,
    waiting: i64,
    decide: impl FnMut(Load) -> Decision,
) -> bool {
    state.withheld = false;
    if state.running >= limit {
        return false;
    }
    if state.running == 0 {
        if state.budget > 0 {
            crate::block::granted(state.budget);
        }
        return true;
    }
    if state.allowance <= 0 {
        // Not asked again before the time its last decision named (D51
        // rule 5), unless a task of the gate ended since.
        if let Some(at) = state.again_at
            && crate::rt::now() < at
        {
            state.withheld = true;
            return false;
        }
        let decision = decided(state.load(waiting), decide);
        state.again_at = None;
        if decision.start <= 0 {
            state.again_at = decision
                .again
                .and_then(|wait| state.since.and_then(|asked| asked.checked_add(wait)));
        }
        state.allowance = decision.start;
        state.granted = decision.start;
        state.budget = decision.budget.max(1);
    }
    if state.allowance > 0 {
        state.allowance -= 1;
        crate::block::granted(state.budget);
        return true;
    }
    state.withheld = true;
    false
}

/// **One owner's admission** (D15, D18, D51): a gate's count and strategy
/// held by the one future that starts and polls the tasks itself, a
/// `par_iter` step's ([`crate::par::fanned`]), so nothing is shared and it
/// moves with that future. It is asked as a gate is ([`room_in`]).
pub struct Admitting {
    limit: usize,
    admission: Box<dyn Admission + Send>,
    state: GateState,
}

impl Admitting {
    /// At most `limit` at once, each start as `admission` decides.
    pub fn new(limit: usize, admission: Box<dyn Admission + Send>) -> Self {
        Admitting {
            limit,
            admission,
            state: GateState::new(),
        }
    }

    /// **Whether the next task may start now**, as [`Gate::room`]: where it
    /// may, it is counted as running, started now, and the start returned
    /// for [`Admitting::ended`].
    pub fn start(&mut self) -> Option<Moment> {
        let admission = &mut self.admission;
        if !room_in(&mut self.state, self.limit, 1, |load| {
            admission.decide(load)
        }) {
            return None;
        }
        self.state.running += 1;
        let at = crate::rt::now();
        self.state.started(at);
        Some(at)
    }

    /// **Where the last ask started none, `cx` is woken to ask again** at
    /// the time the decision named, or else at the next round (D51).
    pub fn ask_again(&self, cx: &std::task::Context<'_>) {
        if self.state.withheld {
            ask_again(cx, self.state.again_at);
        }
    }

    /// **`n` tasks reached their first pause or their end**, counted for the
    /// strategy (D51).
    pub fn halted_first(&mut self, n: usize) {
        for _ in 0..n {
            self.state.halted_first();
        }
    }

    /// **A task that started at `from` ended now**: its place is free, and
    /// the strategy sees it (D51).
    pub fn ended(&mut self, from: Moment) {
        self.state.ended(from, crate::rt::now());
        self.state.running = self.state.running.saturating_sub(1);
    }
}

/// **A place held**: given back where the task ends, is cancelled or
/// crashes.
pub struct Placed<'a> {
    gate: &'a Gate,
    /// Where the task started, for the strategy (D51).
    started: Moment,
}

impl Drop for Placed<'_> {
    fn drop(&mut self) {
        self.gate.task_ended(self.started, crate::rt::now(), true);
    }
}

/// **The places one pausing task holds** (D15, D38): one in each gate around
/// it, taken where it starts and given back where it ends, is cancelled or
/// crashes; given back while it waits for its own children, and taken again,
/// as a waiting task takes its place, before it goes on. While the task is
/// polled it is the current frame, so a group its body starts, in whatever
/// function, puts its tasks under these gates too.
///
/// **A task moved to the pool carries its frame** (D45): it is the current
/// frame on whichever worker polls the task, so a group the task or any
/// callee starts there is under these gates too. Shared with the thread
/// that started the task, it is an `Arc`; a moved task carries it only where
/// every gate of it counts atomically ([`Frame::carried`]).
pub struct Frame {
    gates: Vec<Gate>,
    holds: AtomicBool,
    /// Where the task started, for its gates' strategies (D51).
    started: Moment,
}

thread_local! {
    static CURRENT: crate::rt::Kept<RefCell<Option<Arc<Frame>>>> =
        const { crate::rt::kept(RefCell::new(None)) };
}

impl Frame {
    // A frame holding a plain gate never leaves its thread (`carried`).
    #[allow(clippy::arc_with_non_send_sync)]
    fn holding(gates: Vec<Gate>) -> Arc<Frame> {
        let started = crate::rt::now();
        for gate in &gates {
            gate.claim();
            gate.started(started);
        }
        Arc::new(Frame {
            gates,
            holds: AtomicBool::new(true),
            started,
        })
    }

    /// The frame of the task being polled, if any.
    fn current() -> Option<Arc<Frame>> {
        CURRENT.with(|current| current.borrow().clone())
    }

    /// **What a task moving to the pool carries** (D45, D18): the frame of
    /// the task being polled, `Some(None)` where there is none; `None` where
    /// a gate of it counts plainly, since no task under it was to move, and
    /// the task stays in place.
    pub(crate) fn carried() -> Option<Option<Arc<Frame>>> {
        match Frame::current() {
            Some(frame) if !frame.gates.iter().all(Gate::crosses) => None,
            frame => Some(frame),
        }
    }

    /// **It waits for its children** (D38): its places are free meanwhile.
    fn give_back(&self) {
        if self.holds.swap(false, Ordering::AcqRel) {
            for gate in &self.gates {
                gate.give_place();
            }
        }
    }

    fn holds(&self) -> bool {
        self.holds.load(Ordering::Acquire)
    }

    /// **Its children ended**: it takes its places again where every gate
    /// has room, and is woken where one frees otherwise.
    fn take_again(&self, cx: &std::task::Context<'_>) -> bool {
        if self.holds() {
            return true;
        }
        if !room_in_all(&self.gates, 1) {
            for gate in &self.gates {
                gate.want(cx);
            }
            return false;
        }
        for gate in &self.gates {
            gate.claim();
        }
        self.holds.store(true, Ordering::Release);
        true
    }
}

impl Drop for Frame {
    /// **The task ended**, was cancelled or crashed: each gate counts it
    /// (D51), and gets its place back where it still holds one.
    fn drop(&mut self) {
        let held = self.holds.swap(false, Ordering::AcqRel);
        let at = crate::rt::now();
        for gate in &self.gates {
            gate.task_ended(self.started, at, held);
        }
    }
}

/// **While a task is polled, its frame is the current one**: moved from its
/// `home` into the thread's cell and back, so a poll counts no reference.
pub(crate) struct Entered<'a> {
    home: &'a mut Option<Arc<Frame>>,
    before: Option<Arc<Frame>>,
}

impl<'a> Entered<'a> {
    pub(crate) fn enter(home: &'a mut Option<Arc<Frame>>) -> Entered<'a> {
        let before = CURRENT.with(|current| current.replace(home.take()));
        Entered { home, before }
    }
}

impl Drop for Entered<'_> {
    fn drop(&mut self) {
        let before = self.before.take();
        *self.home = CURRENT.with(|current| current.replace(before));
    }
}

/// **A pausing task under `gates`** (D15, D38): it holds a place in each
/// from its first poll to its end, and is the current frame while polled.
///
/// Its first poll's return is its first halt, its first pause or its end,
/// which each gate counts for its strategy (D51).
pub(crate) async fn placed<F: std::future::Future>(gates: Vec<Gate>, body: F) -> F::Output {
    let mut frame = Some(Frame::holding(gates));
    let mut body = std::pin::pin!(body);
    let mut first = true;
    std::future::poll_fn(|cx| {
        let polled = {
            let _entered = Entered::enter(&mut frame);
            body.as_mut().poll(cx)
        };
        if std::mem::take(&mut first)
            && let Some(frame) = &frame
        {
            for gate in &frame.gates {
                gate.halted_first();
            }
        }
        polled
    })
    .await
}

/// **What starts the waiting tasks of a group** (D37): asked wherever its
/// main line waits.
pub trait Line {
    /// Poll the running tasks, and start the waiting ones a place frees for,
    /// first in first out.
    fn pump(&self, cx: &mut std::task::Context<'_>);

    /// **Whether a task of the group is left** that has not ended, here or
    /// on a line around it: what a stand-in runs while the line blocks
    /// (ADR-blocking-calls-v1 D1, #4483).
    fn live(&self) -> bool {
        false
    }

    /// The waker of the task the line was last pumped in, here or on a line
    /// around it.
    fn waker(&self) -> Option<std::task::Waker> {
        None
    }
}

/// **The tasks of a gated group, as its main line sees them** (D15, D18,
/// D37): the cells of their rests, held weakly, in written order, those that
/// run and those that wait, unstarted, for a place. Declared inside the
/// group's function right after its gate, and used on its main line only.
///
/// A task over the limit, or one the strategy does not admit yet, is queued
/// in its own cell and the main line goes on. Where the main line waits -
/// a `join`, the end of a block, a statement task's start
/// ([`Waiting::during`]) or any other pause ([`Waiting::pumping`]) - the
/// running tasks are polled, and the waiting ones start as places free, in
/// written order. A group inside another gated one of the same function is
/// under both gates ([`Waiting::nested`]); one inside a task's body is under
/// the gates of that task too, and the task gives its places back while
/// its main line waits for its children (D38).
pub struct Waiting<'x> {
    gates: Vec<Gate>,
    outer: Option<&'x (dyn Line + 'x)>,
    /// The task whose body this group is in, if it holds places (D38).
    parent: Option<Arc<Frame>>,
    /// Its tasks in written order, by their number less `first`: one gone
    /// is `None` (#3251).
    members: RefCell<std::collections::VecDeque<Option<Member<'x>>>>,
    /// The number of the first task in `members`.
    first: std::cell::Cell<u64>,
    /// **Its tasks that are due** (#3251): told by their wakers, their times
    /// and their I/O, so a wake of the main line polls these and walks no
    /// other task.
    due: Rc<super::group::Due>,
    /// Whether a task may wait for a place (D37), or may come to without
    /// its gate being told (a deferred task before `start()`): then each
    /// pump walks every task, as a start in written order needs.
    pending: std::cell::Cell<bool>,
    /// The crash count the last walk of every task saw (#3251).
    crashes: std::cell::Cell<u64>,
    /// **The strategy of the task started last** (`admission:` on a form
    /// that starts one task, D15, D18), where it did not admit it yet: the
    /// task's [`Waiting::keep`] takes it.
    admitting: RefCell<Option<Box<dyn Admission>>>,
    /// **Where the time a task's own strategy is shown starts** (D51,
    /// #3709): the group's open, then each decision of such a strategy;
    /// `elapsed` runs from here to the next, which reads the clock.
    since: std::cell::Cell<Moment>,
    /// **When a task's own strategy that started none asked to be asked
    /// again** (D51 rule 5): not asked before, unless a task of the group
    /// ends first.
    own_again: std::cell::Cell<Option<Moment>>,
    /// **The waker of the task the line was last pumped in**: a stand-in
    /// that pumps the line while it blocks (#4483) polls its tasks with it,
    /// so their wakes reach the line as at its own pause.
    waker: RefCell<Option<std::task::Waker>>,
}

/// **A task of the group**: the cell of its rest, and the strategy of its
/// own `admission:` that has not admitted it yet, if any (D15, D18).
struct Member<'x> {
    cell: Weak<dyn Pollable + 'x>,
    admission: Rc<RefCell<Option<Box<dyn Admission>>>>,
}

/// The strategy of one task, as the gate asks it.
type Own = Rc<RefCell<Option<Box<dyn Admission>>>>;

impl<'x> Waiting<'x> {
    /// The tasks of the group whose gate is `gate`, under the gates of the
    /// task whose body starts the group, if any (D15).
    pub fn new(gate: &Gate) -> Self {
        let parent = Frame::current();
        let mut gates = parent
            .as_ref()
            .map_or_else(Vec::new, |frame| frame.gates.clone());
        gates.push(gate.clone());
        Waiting {
            gates,
            outer: None,
            parent,
            members: RefCell::new(std::collections::VecDeque::new()),
            first: std::cell::Cell::new(0),
            due: Rc::default(),
            pending: std::cell::Cell::new(false),
            crashes: std::cell::Cell::new(super::group::crashes()),
            admitting: RefCell::new(None),
            since: std::cell::Cell::new(crate::rt::now()),
            own_again: std::cell::Cell::new(None),
            waker: RefCell::new(None),
        }
    }

    /// **The tasks of the same group started further down its body**, in
    /// the function the emitted code runs that rest of the body in, so a
    /// `throw`, a `?` or a `return` there waits for the tasks above it
    /// (ADR-async-v7 D21, #3103): under the same gates as `outer`, whose
    /// tasks it runs on while it waits; its own cells may die before
    /// `outer`'s.
    pub fn within<'y: 'x>(outer: &'x Waiting<'y>) -> Self {
        Waiting {
            gates: outer.gates.clone(),
            outer: Some(outer),
            parent: outer.parent.clone(),
            members: RefCell::new(std::collections::VecDeque::new()),
            first: std::cell::Cell::new(0),
            due: Rc::default(),
            pending: std::cell::Cell::new(false),
            crashes: std::cell::Cell::new(super::group::crashes()),
            admitting: RefCell::new(None),
            since: std::cell::Cell::new(crate::rt::now()),
            own_again: std::cell::Cell::new(None),
            waker: RefCell::new(None),
        }
    }

    /// The tasks of a group inside the gated group of `outer`, in the same
    /// function: each needs a place in every gate around it (D15).
    pub fn nested<'y: 'x>(outer: &'x Waiting<'y>, gate: &Gate) -> Self {
        let mut gates = outer.gates.clone();
        gates.push(gate.clone());
        Waiting {
            gates,
            outer: Some(outer),
            parent: outer.parent.clone(),
            members: RefCell::new(std::collections::VecDeque::new()),
            first: std::cell::Cell::new(0),
            due: Rc::default(),
            pending: std::cell::Cell::new(false),
            crashes: std::cell::Cell::new(super::group::crashes()),
            admitting: RefCell::new(None),
            since: std::cell::Cell::new(crate::rt::now()),
            own_again: std::cell::Cell::new(None),
            waker: RefCell::new(None),
        }
    }

    /// The gates a task of this group needs a place in.
    pub(crate) fn gates(&self) -> Vec<Gate> {
        self.gates.clone()
    }

    /// Whether a place is free in every gate, `waiting` tasks wanting one.
    fn room(&self, waiting: i64) -> bool {
        room_in_all(&self.gates, waiting)
    }

    /// **Its tasks that may still run** (#3237): one that ended, or whose
    /// cell is gone, is dropped, so neither a start nor a pump of the main
    /// line walks the tasks that are done, which made a group's cost grow
    /// with the square of its tasks.
    fn prune(&self) {
        self.members.borrow_mut().iter_mut().for_each(|kept| {
            if kept
                .as_ref()
                .is_some_and(|member| member.cell.upgrade().is_none_or(|cell| cell.ended()))
            {
                *kept = None;
                // A task that ended is news for a strategy waiting to be
                // asked again (D51 rule 5).
                self.own_again.set(None);
            }
        });
        self.trim();
    }

    /// The tasks gone at the front are let go: the numbers stay.
    fn trim(&self) {
        let mut members = self.members.borrow_mut();
        while members.front().is_some_and(Option::is_none) {
            members.pop_front();
            self.first.set(self.first.get() + 1);
        }
    }

    /// The task numbered `id`, if it is kept still.
    fn member(&self, id: u64) -> Option<Rc<dyn Pollable + 'x>> {
        let at = usize::try_from(id.checked_sub(self.first.get())?).ok()?;
        self.members.borrow().get(at)?.as_ref()?.cell.upgrade()
    }

    /// The task numbered `id` is let go.
    fn forget(&self, id: u64) {
        if let Some(at) = id
            .checked_sub(self.first.get())
            .and_then(|at| usize::try_from(at).ok())
            && let Some(kept) = self.members.borrow_mut().get_mut(at)
        {
            *kept = None;
        }
        self.trim();
    }

    /// Its tasks that wait for a place; none, without a walk, where none
    /// may (#3251).
    fn queued_members(&self) -> i64 {
        if !self.pending.get() {
            return 0;
        }
        self.prune();
        self.members
            .borrow()
            .iter()
            .flatten()
            .filter_map(|member| member.cell.upgrade())
            .filter(|member| member.queued())
            .count() as i64
    }

    fn running_members(&self) -> i64 {
        self.members
            .borrow()
            .iter()
            .flatten()
            .filter_map(|member| member.cell.upgrade())
            .filter(|member| member.running())
            .count() as i64
    }

    /// **Whether the next task, with a strategy of its own, waits for a
    /// place** (`admission:` on a form that starts one task, D15, D18, D37):
    /// as [`Waiting::queues`], and its own strategy is asked first; one that
    /// does not admit it yet is kept for the task's [`Waiting::keep`], and
    /// asked again where the main line next pauses or waits.
    pub fn queues_admitted(&self, mut admission: Box<dyn Admission>) -> bool {
        let waiting = self.queued_members();
        if waiting > 0 {
            *self.admitting.borrow_mut() = Some(admission);
            return true;
        }
        let decision = admission.decide(self.own_load(waiting + 1));
        if decision.start <= 0 {
            self.own_asks_again(decision);
            *self.admitting.borrow_mut() = Some(admission);
            return true;
        }
        let queued = !self.room(waiting + 1);
        // The task's own strategy sizes its block, not the gate's.
        crate::block::granted(decision.budget);
        queued
    }

    /// **A deferred task's own strategy** (`admission:` on
    /// `async(deferred)`, D12, D18): not asked now, the task not being
    /// started; kept for its [`Waiting::keep`], and asked where the main line
    /// pauses or waits once `start()` queued it.
    pub fn admit_later(&self, admission: Box<dyn Admission>) {
        *self.admitting.borrow_mut() = Some(admission);
    }

    /// **The load a task's own strategy is shown** (D18, D51): its group's
    /// running tasks, `waiting`, and the time since the group opened or
    /// since the last decision of such a strategy, which this one takes.
    fn own_load(&self, waiting: i64) -> Load {
        let mut load = load_of(self.running_members(), waiting);
        let now = crate::rt::now();
        load.elapsed = now.saturating_duration_since(self.since.replace(now));
        load
    }

    /// Whether the task's own strategy admits it, `waiting` wanting to start;
    /// `forced` where the main line waits and none of the group runs, so it
    /// starts whatever the strategy says, as a group's task does (D15).
    fn own_admits(&self, own: &Own, waiting: i64, forced: bool) -> bool {
        let mut own = own.borrow_mut();
        let Some(strategy) = own.as_mut() else {
            return true;
        };
        if !forced
            && let Some(at) = self.own_again.get()
            && crate::rt::now() < at
        {
            return false;
        }
        let decision = strategy.decide(self.own_load(waiting));
        if forced || decision.start > 0 {
            *own = None;
            self.own_again.set(None);
            crate::block::granted(decision.budget);
            return true;
        }
        self.own_asks_again(decision);
        false
    }

    /// **A task's own strategy started none**: it is asked again after the
    /// time its decision named, from this ask, or at the next round where
    /// it named none (D51 rule 5).
    fn own_asks_again(&self, decision: Decision) {
        let asked = self.since.get();
        self.own_again
            .set(decision.again.and_then(|wait| asked.checked_add(wait)));
    }

    /// **Whether the next task waits for a place** (D37): one before it waits
    /// still, so written order keeps it waiting, or a gate has no room. Asked
    /// where it starts; a start it allows is counted.
    pub fn queues(&self) -> bool {
        let waiting = self.queued_members();
        waiting > 0 || !self.room(waiting + 1)
    }

    /// **The main line waits here for `wait`**, a `join` or the end of a
    /// block, and the group's tasks run meanwhile: the running ones are
    /// polled, the waiting ones start as places free (D37). Inside a task's
    /// body the task gives its places back while it waits, and takes them
    /// again before it goes on (D38).
    pub async fn during<F: std::future::Future>(&self, wait: F) -> F::Output {
        let mut wait = std::pin::pin!(wait);
        let mut ended = None;
        std::future::poll_fn(|cx| {
            // Its tasks run on while it waits to take its places again: one
            // of them may hold the place it waits for.
            self.pump_waiting(cx, true);
            if ended.is_none() {
                match wait.as_mut().poll(cx) {
                    std::task::Poll::Ready(value) => ended = Some(value),
                    std::task::Poll::Pending => {
                        let Some(parent) = self.parent.as_ref().filter(|frame| frame.holds())
                        else {
                            return std::task::Poll::Pending;
                        };
                        parent.give_back();
                        self.pump_waiting(cx, true);
                        match wait.as_mut().poll(cx) {
                            std::task::Poll::Ready(value) => ended = Some(value),
                            std::task::Poll::Pending => return std::task::Poll::Pending,
                        }
                    }
                }
            }
            if let Some(parent) = &self.parent
                && !parent.take_again(cx)
            {
                return std::task::Poll::Pending;
            }
            match ended.take() {
                Some(value) => std::task::Poll::Ready(value),
                None => std::task::Poll::Pending,
            }
        })
        .await
    }

    /// **A loop pauses here before it starts the group's next task**
    /// (ADR-async-v7 D49): while the group holds as many unstarted tasks as
    /// its form may run at once - its own gate's `limit:`, else the starts
    /// the strategy's last decision gave (its current stage, D51), at least
    /// `task::cores()` - the main line waits as at a `join`: the running
    /// tasks are polled, the waiting ones start as places free (D37).
    pub async fn queue_room(&self) {
        self.during(std::future::poll_fn(|_| {
            if self.queued_members() < self.queue_bound() {
                return std::task::Poll::Ready(());
            }
            std::task::Poll::Pending
        }))
        .await;
    }

    /// The most unstarted tasks a group a loop adds to holds (D49).
    fn queue_bound(&self) -> i64 {
        let limit = self.gates.last().map_or(usize::MAX, Gate::limit);
        if limit != usize::MAX {
            return i64::try_from(limit).unwrap_or(i64::MAX);
        }
        let stage = self.gates.last().map_or(0, Gate::granted);
        stage.max(super::cores()).max(1)
    }

    /// **A failure that leaves the group early waits for its tasks first**
    /// (ADR-async-v7 D21, "Early exit waits; it does not cancel", #2981):
    /// where `end`, the outcome of a join on the main line, is a failure,
    /// every task of the group still running or waiting for a place is run
    /// to its end before the failure leaves. Dropped live at the exit, a task
    /// was cancelled at its pause and its failure lost; ended, it hands its
    /// failure to the group as an unread one, joined to this one.
    pub async fn settled<T, E>(&self, end: Result<T, E>) -> Result<T, E> {
        if end.is_err() {
            std::future::poll_fn(|cx| {
                self.pump_waiting(cx, true);
                let live = self
                    .members
                    .borrow()
                    .iter()
                    .flatten()
                    .filter_map(|member| member.cell.upgrade())
                    .any(|cell| cell.queued() || cell.running());
                if live {
                    return std::task::Poll::Pending;
                }
                std::task::Poll::Ready(())
            })
            .await;
        }
        end
    }

    /// **The main line of the group runs here**: wherever it pauses, the
    /// group's running tasks are polled and the waiting ones start as places
    /// free (D37), as where it waits for one of them.
    pub async fn pumping<F: std::future::Future>(&self, body: F) -> F::Output {
        let mut body = std::pin::pin!(body);
        std::future::poll_fn(|cx| {
            let polled = body.as_mut().poll(cx);
            if polled.is_pending() {
                self.pump(cx);
            }
            polled
        })
        .await
    }

    /// **A task started under the gate**, at once or waiting for a place: its
    /// rest is kept, to poll it, or start it, where the main line waits.
    pub fn keep<'h: 'x, T: 'h, E: 'h>(
        &self,
        handle: super::ChildHandle<'h, T, E>,
    ) -> super::ChildHandle<'h, T, E> {
        self.keep_cell(handle.pollable());
        handle
    }

    /// The cell of a task started under the gate joins its members.
    fn keep_cell(&self, cell: Weak<dyn Pollable + 'x>) {
        let admission = Rc::new(RefCell::new(self.admitting.borrow_mut().take()));
        let id = self.first.get() + self.members.borrow().len() as u64;
        if let Some(kept) = cell.upgrade() {
            kept.register(&self.due, id);
            if kept.queued() || !kept.began() {
                self.pending.set(true);
            }
        }
        self.members
            .borrow_mut()
            .push_back(Some(Member { cell, admission }));
    }
}

impl<'x> Waiting<'x> {
    /// **A task a loop started under the gate** (ADR-async-v7 D49): as
    /// [`Waiting::keep`], from its cell, which the pass then hands to the
    /// group's [`super::Rests`], so it outlives the handle.
    pub fn keep_rest<'b: 'x>(&self, rest: &super::Rest<'b>) {
        self.keep_cell(rest.cell());
    }
}

impl Line for Waiting<'_> {
    fn pump(&self, cx: &mut std::task::Context<'_>) {
        self.pump_waiting(cx, false);
    }

    fn live(&self) -> bool {
        self.outer.is_some_and(|outer| outer.live())
            || self
                .members
                .borrow()
                .iter()
                .flatten()
                .filter_map(|member| member.cell.upgrade())
                .any(|cell| !cell.ended())
    }

    fn waker(&self) -> Option<std::task::Waker> {
        self.waker
            .borrow()
            .clone()
            .or_else(|| self.outer.and_then(|outer| outer.waker()))
    }
}

/// **The line pumped by the stand-in** while it blocks
/// (ADR-blocking-calls-v1 D1, #4483): as at a pause of the line, with the
/// waker of its task, or, where the line was not pumped yet, one that rings
/// the bell the stand-in waits on.
impl stand_in::Pump for Waiting<'_> {
    fn pump(&self) -> bool {
        let waker = Line::waker(self).unwrap_or_else(|| std::task::Waker::from(Arc::new(Bell)));
        self.pump_waiting(&mut std::task::Context::from_waker(&waker), false);
        Line::live(self)
    }
}

/// A waker that rings the bell, which a thread waiting for any wake hears.
struct Bell;

impl std::task::Wake for Bell {
    fn wake(self: Arc<Self>) {
        crate::rt::ring_the_bell();
    }
}

impl Waiting<'_> {
    /// [`Line::pump`]; `waits` where the main line waits here (a `join`,
    /// the end of a block), so a task whose own strategy has not admitted
    /// it starts where none of the group runs (D15, D37).
    fn pump_waiting(&self, cx: &mut std::task::Context<'_>, waits: bool) {
        {
            let mut waker = self.waker.borrow_mut();
            if !waker.as_ref().is_some_and(|w| w.will_wake(cx.waker())) {
                *waker = Some(cx.waker().clone());
            }
        }
        if let Some(outer) = self.outer {
            outer.pump(cx);
        }
        if !self.pending.get() && self.crashes.get() == super::group::crashes() {
            self.pump_due(cx);
            return;
        }
        self.crashes.set(super::group::crashes());
        self.pump_every(cx, waits);
        // Once no task waits for a place, nor may without its gate being
        // told, a pump polls the due ones only.
        let pending = self
            .members
            .borrow()
            .iter()
            .flatten()
            .filter_map(|member| member.cell.upgrade())
            .any(|cell| cell.queued() || !cell.began());
        self.pending.set(pending);
    }

    /// **The due tasks are polled, and no other** (#3251): those whose waker
    /// rang, whose time came, or that wait on I/O, in written order.
    fn pump_due(&self, cx: &mut std::task::Context<'_>) {
        let line: &super::group::Due = &self.due;
        // One pass: a task its poll woke again (a yield) is polled where the
        // main line is next, its waker having woken it.
        let mut due = std::mem::take(&mut *held(&line.woken.ids));
        {
            let mut times = line.times.borrow_mut();
            if times.peek().is_some() {
                let now = std::time::Instant::now();
                while let Some(std::cmp::Reverse((until, id))) = times.peek().copied()
                    && until <= now
                {
                    times.pop();
                    due.push(id);
                }
            }
        }
        due.append(&mut line.io.borrow_mut());
        sort_due(&mut due);
        due.dedup();
        for id in due {
            match self.member(id) {
                Some(cell) if cell.running() => {
                    if cell.poll_here(cx) {
                        self.forget(id);
                    }
                }
                Some(cell) if !cell.ended() => {}
                _ => self.forget(id),
            }
        }
        // The tasks not polled ask for their time, and their I/O, here.
        if let Some(std::cmp::Reverse((until, _))) = line.times.borrow().peek() {
            crate::rt::timer::wake_at(*until);
        }
        if !line.io.borrow().is_empty() {
            crate::rt::timer::untold();
        }
    }

    /// **Every task is walked**: the running ones polled where due, the
    /// waiting ones started as places free, first in first out (D37).
    fn pump_every(&self, cx: &mut std::task::Context<'_>, waits: bool) {
        loop {
            self.prune();
            let members: Vec<_> = self
                .members
                .borrow()
                .iter()
                .flatten()
                .filter_map(|member| {
                    member
                        .cell
                        .upgrade()
                        .map(|cell| (cell, member.admission.clone()))
                })
                .collect();
            let mut waiting = members.iter().filter(|(member, _)| member.queued()).count() as i64;
            let forced = waits && !members.iter().any(|(member, _)| member.running());
            let mut progressed = false;
            let mut blocked = false;
            for (member, own) in &members {
                if member.queued() {
                    // First in first out: none starts before one written
                    // earlier that still waits. One its own strategy does
                    // not admit yet is asked again where the main line
                    // next pauses or waits.
                    if blocked {
                        continue;
                    }
                    if !self.own_admits(own, waiting, forced) {
                        // Asked again at the time it named, or at the next
                        // round: a strategy delays a start, never withholds
                        // it (D51).
                        ask_again(cx, self.own_again.get());
                        blocked = true;
                        continue;
                    }
                    if !self.room(waiting) {
                        for gate in &self.gates {
                            gate.want(cx);
                        }
                        blocked = true;
                        continue;
                    }
                    waiting -= 1;
                    member.begin(cx);
                    // A task its group cancelled before it ran took no
                    // place over.
                    release_reserved();
                    progressed = true;
                } else if member.running() && member.poll_here(cx) {
                    progressed = true;
                }
            }
            drop(members);
            if !progressed {
                return;
            }
        }
    }
}

/// **A pause of a gated group's main line** (D37): `f().on_line(&line)`
/// awaits `f()` while the group's running tasks are polled and its waiting
/// ones start as places free.
pub trait OnLine: std::future::Future + Sized {
    #[allow(async_fn_in_trait)]
    async fn on_line(self, line: &Waiting<'_>) -> Self::Output {
        line.pumping(self).await
    }

    /// **A wait for a child of the group** (D38, #3396): `x.join()` awaited
    /// as [`Waiting::during`] does, so a task whose body runs the group
    /// gives its places back while it waits and takes them again after.
    #[allow(async_fn_in_trait)]
    async fn waited_on(self, line: &Waiting<'_>) -> Self::Output {
        line.during(self).await
    }
}

impl<F: std::future::Future> OnLine for F {}

/// **A failure of a paused main-line call waits for the group's tasks first**
/// (ADR-async-v7 D21, #3267): `f().on_line(&line).await.settled_on(&line)`
/// is [`Waiting::settled`] written after the outcome, so the `?` that
/// follows leaves only once the tasks still running have ended and handed
/// their failures to the group.
pub trait SettledOn: Sized {
    #[allow(async_fn_in_trait)]
    async fn settled_on(self, line: &Waiting<'_>) -> Self;
}

impl<T, E> SettledOn for Result<T, E> {
    async fn settled_on(self, line: &Waiting<'_>) -> Self {
        line.settled(self).await
    }
}

/// The descriptors the process holds; `0` where the system does not say.
fn descriptors_in_use() -> i64 {
    std::fs::read_dir("/proc/self/fd").map_or(0, |entries| entries.count() as i64)
}

/// The descriptors the process may hold, its soft limit; `0` where the
/// system does not say.
fn descriptors_allowed() -> i64 {
    let Ok(limits) = std::fs::read_to_string("/proc/self/limits") else {
        return 0;
    };
    limits
        .lines()
        .find(|line| line.starts_with("Max open files"))
        .and_then(|line| line.split_whitespace().nth(3))
        .and_then(|soft| soft.parse().ok())
        .unwrap_or(0)
}

/// **The memory the system reports** (ADR-327 D15): the cgroup's limit where
/// one is set (v2, then v1), else the memory available; `0` where the system
/// does not say.
pub(crate) fn memory_reported() -> i64 {
    let read = |path: &str| std::fs::read_to_string(path).ok();
    let limit = read("/sys/fs/cgroup/memory.max")
        .or_else(|| read("/sys/fs/cgroup/memory/memory.limit_in_bytes"))
        .and_then(|text| text.trim().parse::<i64>().ok())
        // v1 writes a limit near `i64::MAX` where none is set.
        .filter(|&limit| limit > 0 && limit < i64::MAX / 2);
    if let Some(limit) = limit {
        return limit;
    }
    read("/proc/meminfo")
        .and_then(|info| {
            info.lines()
                .find(|line| line.starts_with("MemAvailable:"))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|kib| kib.parse::<i64>().ok())
        })
        .map_or(0, |kib| kib.saturating_mul(1024))
}

fn held<T>(mutex: &crate::rt::sync::Mutex<T>) -> crate::rt::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// **The due ids in ascending order**, before `dedup` in `pump_due`.
#[cfg(not(kani))]
fn sort_due(due: &mut [u64]) {
    due.sort_unstable();
}

/// **The due ids in ascending order, by a plain insertion sort under
/// `cfg(kani)`** (ADR-proof-kani-v1 D4 amendment 11 item 2, a platform arm per
/// ADR-platform-layer-v1): `sort_unstable`'s smallsort, quicksort and heapsort
/// paths cost CBMC the verdict (#4560). Equal `u64`s need no stability, so the
/// order is the same; the loop is unwound to the run's bound (D5).
#[cfg(kani)]
fn sort_due(due: &mut [u64]) {
    for i in 1..due.len() {
        let mut j = i;
        while j > 0 && due[j - 1] > due[j] {
            due.swap(j - 1, j);
            j -= 1;
        }
    }
}
