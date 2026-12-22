//! `std`'s runtime: started before `main`, and the one surface I/O goes
//! through.
//!
//! This module is
//! [ADR-303](../../../../docs/specification/adr/adr-303.md) D3-D5, and
//! it is deliberately *here* rather than in the compiler. ADR-292 gave
//! the reason when it put the statement overlap behind
//! [`crate::task::both`]: the next change of mechanism must be a `std` change
//! and not a compiler change. Nothing about `io_uring`, `epoll`, a thread
//! count or a configuration key appears in a `.nika` file or in the emitted
//! Rust - a program says `fs::read_to_string(p)` and what happens underneath
//! is this file's business (Part I 8.1, Part III 15.x).
//!
//! ## D4 — it is running before the first statement the user wrote
//!
//! An I/O thread that is already running costs nothing per operation; one
//! started per pair of operations costs a wake-up per pair, which is the whole
//! of ADR-292's finding. So the emitted `fn main` starts this and then
//! calls the program:
//!
//! ```rust,ignore
//! fn main() {
//!     let runtime = nikaia_std::rt::start(nikaia_std::rt::UserCode::Sequential);
//!     let outcome = nikaia_main();
//!     runtime.finish();
//!     outcome
//! }
//! ```
//!
//! What starts is what [ADR-037](../../../../docs/specification/adr/adr-037.md)
//! D2 allows. At `user-pool = 1`: the I/O workers, and everything the
//! user wrote on the main thread. At `yes`: a pool for user code as well. The
//! asymmetry is D2's own - the compiler's threads were never bounded by that
//! switch, and the I/O thread is one of the compiler's ([ADR-016](../../../../docs/specification/adr/adr-016.md) D3).
//!
//! ## D3 — the two halves of I/O, behind one surface
//!
//! * **Files complete.** [`uring`] hands the read to the kernel and collects
//!   it; no thread performs it and none is woken for it.
//! * **Sockets signal readiness.** [`worker`]'s poller says when a descriptor
//!   can be read or written without blocking, and the caller does the transfer.
//! * **The fallback is the blocking path on an I/O worker**, for the machine
//!   that has no completion queue: an older kernel, a sandbox that forbids the
//!   syscalls, a target that never had them.
//!
//! **Which one is chosen is decided when the program starts, never when it is
//! compiled.** A binary built on a machine with `io_uring` runs on one without
//! it. The only compile-time gates are on `io_uring`'s *bindings*, which do not
//! exist off Linux at all, and on the `async-io` feature, which the build-time
//! bundle turns off (#2152): without it there is no ring and no poller, and a
//! file takes the blocking path. On Linux with it the choice is
//! [`Method::Auto`] probing the kernel, or an operator pinning it (D5).

pub mod config;
/// The executor (ADR-055 D3): what drives a program that can pause.
pub mod exec;
pub mod exit;
/// The executor on `wasm32-unknown`, driven from the host's event loop (#4292).
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub mod hosted;
pub mod library;
pub mod pool;
pub(crate) mod sync;
pub mod timer;
pub mod worker;

#[cfg(all(target_os = "linux", feature = "async-io"))]
use file_ring as uring;

pub use config::{Config, Method};
pub use worker::Interest;

#[cfg(feature = "async-io")]
pub(crate) mod readiness;

/// **The readiness waits still outstanding**: none where `std` was built
/// without the poller (`async-io`, #2152), since nothing could arm one, and
/// none where nothing waited yet: asking opens no poller (ADR-threads-v3 D9,
/// a program that never waits on a socket links none).
fn readiness_outstanding() -> usize {
    readiness_outstanding_if_started()
}

/// [`readiness_outstanding`], without starting the poller to ask.
fn readiness_outstanding_if_started() -> usize {
    #[cfg(feature = "async-io")]
    return readiness::outstanding_if_started();
    #[cfg(not(feature = "async-io"))]
    return 0;
}

/// The readiness waits left when `deadline` passed: none without the poller.
fn readiness_drain(deadline: std::time::Duration) -> usize {
    #[cfg(feature = "async-io")]
    return readiness::drain_if_started(deadline);
    #[cfg(not(feature = "async-io"))]
    {
        let _ = deadline;
        0
    }
}

use crate::rt::sync::{Condvar, Mutex};
use std::path::Path;
use std::sync::OnceLock;

/// Whether the program's own code may run concurrently
/// ([ADR-037](../../../../docs/specification/adr/adr-037.md) D2), as the
/// runtime sees it.
///
/// The emitted `main` says which, because the *compiler* is what knows: it is
/// a build switch, not an operating property, and it is deliberately not one
/// of D5's four settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UserCode {
    /// `user-pool = 1`. Nothing the user wrote ever runs concurrently,
    /// so no pool for user code starts. The I/O workers still do: they are the
    /// compiler's.
    #[default]
    Sequential,
    /// a `user-pool` above 1. A pool for user code starts with the runtime.
    Concurrent,
}

/// Which mechanism this process actually got, after detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Files {
    /// The kernel completes the read (D3's first half).
    Completion,
    /// The blocking path on an I/O worker (D3's fallback).
    Blocking,
}

impl Files {
    pub fn as_str(self) -> &'static str {
        match self {
            Files::Completion => "completion",
            Files::Blocking => "blocking",
        }
    }
}

/// The runtime. One per process, started before `main`.
pub struct Runtime {
    config: Config,
    user_code: UserCode,
    files: Files,
    workers: worker::Workers,
    #[cfg(all(target_os = "linux", feature = "async-io"))]
    ring: Option<Mutex<uring::Ring>>,
    /// **The bell a worker rings to wake a park on `ring`**
    /// ([ADR-121](../../../docs/specification/adr/adr-121.md) D1), or `None`
    /// where this runtime has no ring.
    ///
    /// Beside the lock and not inside it, because the thread that rings cannot
    /// take the lock the thread it is waking is holding - `uring::ring_the_bell`
    /// says that at length. Per runtime and not per process: a test that builds
    /// a second `Runtime` gets a second ring with a bell of its own, and
    /// publishing that one as *the* bell left the process's own park deaf. Found
    /// by `the_compilers_pair_answers_the_same_either_way` hanging.
    #[cfg(all(target_os = "linux", feature = "async-io"))]
    bell: Option<uring::Bell>,
    /// How many threads wait for the ring's lock to submit or poll
    /// (`with_ring`): a park lets them have it first (#693).
    #[cfg(all(target_os = "linux", feature = "async-io"))]
    wanting: std::sync::atomic::AtomicUsize,
    /// How many parks wait on the bell because somebody else has the ring
    /// (`park_in_ring`): whoever lets the ring go tells them.
    #[cfg(all(target_os = "linux", feature = "async-io"))]
    parkers: std::sync::atomic::AtomicUsize,
    /// The executor for user tasks, at a `user-pool` above 1 with more
    /// than one worker, and not otherwise
    /// ([ADR-threads-v3](../../../../docs/specification/adr/adr-threads-v3.md)
    /// D2, D6).
    ///
    /// **Started at the first spawn that needs it** ([`Runtime::pool_for_tasks`]),
    /// so a program that never spawns starts no worker. At one worker it never
    /// starts: the program's own thread is the executor, and a task goes on its
    /// queue in the order a run at `no` gives it.
    ///
    /// Empty at `Sequential` is not an optimisation. It is ADR-037 D2 as a
    /// thread count: there is no vehicle, so nothing the user wrote *can* run
    /// concurrently, whatever a later mistake in the emitter asks for.
    ///
    /// **Not `rayon`'s pool**, which is what stood here while the vehicle was a
    /// closure pair: a pool of closures cannot hold a future that pauses
    /// ([`pool`] says why at length). The worker count is the same one.
    user_pool: OnceLock<std::sync::Arc<pool::Pool>>,
    /// How many workers run user code (`pool_size` in `run_config.nika`): the
    /// size the pool starts at, and one where it never starts. Worked out
    /// when first asked, not at the start: at `user-pool = 0` it reads the
    /// CPU affinity and quota, which a program that never spawns never needs
    /// (ADR-303 D4 as amended, supervisor, 2026-12-06).
    pool_size: OnceLock<usize>,
}

static RUNTIME: OnceLock<Runtime> = OnceLock::new();

/// **The bell an I/O worker rings when it has finished something**, and the
/// count of rings so far.
///
/// The completion path has the ring itself to wait on - one
/// `io_uring_enter` covers every operation in flight. The fallback has one
/// private reply channel per operation and no way at all to wait for
/// *whichever finishes first*, which is what an executor's park hook needs.
///
/// So a worker bumps the count and wakes whoever is parked, and the hook waits
/// for the count to move past the value the caller read **before** it polled.
/// That ordering is the whole of the correctness: a worker that finishes
/// between the poll and the park has already bumped the count, so the park
/// returns at once instead of waiting for a ring that will never come again.
///
/// It is a generation and not a queue: each future reads its own reply channel,
/// and all this has to say is *"something changed, poll again"*.
static FINISHED: Mutex<i64> = Mutex::new(0);
static BELL: Condvar = Condvar::new();

/// Rung by an I/O worker, after the operation and before it takes the next one.
///
/// **Both bells, always**
/// ([ADR-121](../../../docs/specification/adr/adr-121.md) D1). The condvar
/// above is what a thread parked off the ring waits on, and the `eventfd` on
/// the ring is what a thread parked *in* `io_uring_enter` waits on - a process
/// can have waiters of both kinds at the same instant, and which park a given
/// thread took is not a question this can ask. The second costs one write to a
/// descriptor nobody may be polling, which is the price of never having to ask.
pub(crate) fn ring_the_bell() {
    {
        let mut count = FINISHED.lock().unwrap_or_else(|e| e.into_inner());
        *count += 1;
        // Every parked thread, because any of them may be the one waiting for
        // this operation - and at `user-pool = 1` there is exactly one.
        BELL.notify_all();
    }
    // **After the count**, and outside the lock it is under. Both orderings
    // matter: a park woken by this looks at a world the worker has already
    // finished changing, and `Ring::park`'s own check of the count is what
    // makes a ring that arrives between a poll and a park impossible to lose.
    //
    // `get` and not `handle`: this runs on a thread the runtime started, so the
    // runtime exists - and a worker that somehow rings while the `OnceLock` is
    // still being filled has nothing parked on a ring to wake.
    #[cfg(all(target_os = "linux", feature = "async-io"))]
    if let Some(runtime) = RUNTIME.get()
        && let Some(bell) = &runtime.bell
    {
        bell.ring();
    }
}

/// Start the runtime, and hand back the guard whose `finish` drains it.
///
/// Called by the emitted `fn main` before the program's first statement (D4).
/// Calling it twice is not an error and does not start a second runtime - a
/// library's test harness and a generated `main` may both reach for it, and
/// the process has one runtime either way.
pub fn start(user_code: UserCode) -> Started {
    // No generated `main` chose the parts (a C library's `init`, a test
    // harness): every part, fail closed (ADR-threads-v3 D9). A module for
    // wasm32-unknown-unknown has no thread and no clock to wait on: its
    // entry points touch only memory, so every operation is answered on the
    // calling thread (ADR-284 D36).
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    install_io();
    install_admission();
    if user_code == UserCode::Concurrent {
        install_pool();
    }
    let _ = RUNTIME.get_or_init(|| Runtime::build(user_code, settings()));
    Started::new()
}

/// The runtime, starting it if `main` was not one this compiler emitted.
///
/// A `std` function must work in a unit test and in a `build.rs`, neither of
/// which has a generated `main`. That is a *fallback* and not the design: the
/// first operation in such a process pays the start, which is exactly the cost
/// D4 exists to remove.
pub fn handle() -> &'static Runtime {
    // **The compiler and `std`'s own tests have no generated `main`** to
    // install the parts, and keep them all (ADR-threads-v3 D9). A program's
    // `std` is built without `parts-on-first-use`, so this links nothing
    // into it.
    #[cfg(any(test, feature = "parts-on-first-use"))]
    if RUNTIME.get().is_none() {
        install_io();
        install_admission();
    }
    RUNTIME.get_or_init(|| {
        let user_code = ON_DEMAND.get().copied().unwrap_or_default();
        Runtime::build(user_code, settings())
    })
}

/// The runtime where it has started, without starting it.
pub(crate) fn started() -> Option<&'static Runtime> {
    RUNTIME.get()
}

/// **The runtime parts a program installs** (ADR-threads-v3 D9): the
/// generated `main` calls these for exactly the parts the ledger's `reaches`
/// of `main` names, before the runtime starts. Each is reached only through
/// what it installs, so a program that installs none links none of it (no
/// thread start, no `eventfd`, no descriptor count).
///
/// The I/O threads and the completion ring. Without them a file or stdin
/// operation runs on the calling thread (ADR-263 D1, the idle runtime's case
/// with nothing else ever in flight).
pub fn install_io() {
    worker::install();
    #[cfg(all(target_os = "linux", feature = "async-io"))]
    let _ = RING.set(uring::Ring::open);
}

/// The pool for user tasks, at a `user-pool` above 1 (ADR-threads-v3 D2).
/// Without it every task runs on the program's own thread (D6).
#[cfg(not(kani))]
pub fn install_pool() {
    let _ = POOL.set(Installed {
        start: pool::Pool::start,
        may_run_on,
    });
}

/// **No pool under `cfg(kani)`** (ADR-proof-kani-v1 D4 amendment 5, the
/// platform layer's `cfg(kani)` arm): Kani starts no OS thread, so every task
/// is polled on the harness's thread, as without the pool (ADR-threads-v3 D6).
#[cfg(kani)]
pub fn install_pool() {}

/// The threads the process may run on (`available_parallelism` counts its
/// CPU affinity and quota), asked only where the pool is installed, and once:
/// the quota is read from three files (#4552).
fn may_run_on() -> usize {
    static ASKED: OnceLock<usize> = OnceLock::new();
    *ASKED.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
}

/// What [`install_pool`] installs: how the pool starts and how it asks the
/// machine for its size.
struct Installed {
    start: fn(usize) -> std::sync::Arc<pool::Pool>,
    may_run_on: fn() -> usize,
}

/// Admission's view of the machine (ADR-327 D14, D15): the descriptors in
/// use and allowed. Without it `main`'s budget is decided from the memory
/// alone, which is all the budget reads.
pub fn install_admission() {
    crate::task::gate::install();
}

/// How the ring opens, where [`install_io`] installed it.
#[cfg(all(target_os = "linux", feature = "async-io"))]
static RING: OnceLock<fn() -> std::io::Result<uring::Ring>> = OnceLock::new();

/// How the pool starts, where [`install_pool`] installed it.
static POOL: OnceLock<Installed> = OnceLock::new();

/// What [`on_demand`] recorded, for the start [`handle`] does when something
/// first asks for the runtime.
static ON_DEMAND: OnceLock<UserCode> = OnceLock::new();

/// **The runtime of a `main` that cannot pause, started when it is first
/// needed** ([ADR-270](../../../docs/specification/adr/adr-270.md) D8 step 1).
///
/// ADR-303 D4 starts the runtime before the first statement so that an
/// operation inside the program costs no thread start - which is worth it for a
/// program that pauses. One whose `main` cannot pause has no operation that
/// needs the I/O workers, and starting them anyway put a second thread in the
/// process: the allocator then takes its locks on every allocation, which cost
/// the solver's kernels two per cent against the same loops in Rust
/// (`docs/solver-workload.md` §8). Here nothing starts until [`handle`] is
/// asked, which such a program normally never does.
///
/// **Every emitted `main` now starts so** (ADR-303 D4 as amended, supervisor,
/// 2026-12-06): the runtime is built at the first operation that asks for
/// it, its I/O threads at the first operation queued to them, and `main`'s
/// budget is decided when its block first needs one; a program that does
/// neither pays for none of it.
pub fn on_demand(user_code: UserCode) -> Started {
    let _ = ON_DEMAND.set(user_code);
    Started::new()
}

/// **How many threads run user code** (ADR-372 D1): the pool's, where the
/// runtime has started; otherwise what it would start with - one at
/// `user-pool = 1`, `user-pool` at `yes`, `0` there being the threads
/// the process may run on (`available_parallelism` counts its CPU affinity and
/// quota). Asking does not start the runtime: a `main` that cannot pause
/// starts nothing it does not need (ADR-270 D8). At least one.
pub fn user_cores() -> usize {
    static ASKED: OnceLock<usize> = OnceLock::new();
    if let Some(runtime) = RUNTIME.get() {
        return runtime.cores();
    }
    *ASKED.get_or_init(|| {
        let user_code = ON_DEMAND.get().copied().unwrap_or_default();
        match user_code {
            UserCode::Sequential => 1,
            UserCode::Concurrent => pool_size(user_code, &settings()),
        }
    })
}

/// The size `user-pool` names for the pool a walk over a list runs on
/// (`par::sized`): `None` where it is `0`, the threads the process may run
/// on, which rayon asks for itself, and where the program installed no pool
/// (`std`'s own tests).
pub(crate) fn walk_threads() -> Option<usize> {
    POOL.get()?;
    if settings().user_pool == 0 {
        return None;
    }
    Some(user_cores())
}

/// Whether this target runs threads at all: a bare-metal target and
/// `wasm32-unknown` do not, and there `user-pool` is one
/// ([ADR-threads-v3](../../../../docs/specification/adr/adr-threads-v3.md) D7).
const THREADS: bool = !cfg!(any(
    target_os = "none",
    all(target_arch = "wasm32", target_os = "unknown")
));

/// The pool's size for `config`, chosen by `pool_size` in `run_config.nika`;
/// what is left here touches the machine: the threads the process may run on
/// (`available_parallelism` counts its CPU affinity and quota), and whether
/// the target has threads.
fn pool_size(user_code: UserCode, config: &Config) -> usize {
    // **No pool installed, no pool** (ADR-threads-v3 D9): every task runs on
    // the program's own thread, as at `user-pool = 1`.
    let installed = POOL.get();
    let concurrent = user_code == UserCode::Concurrent && installed.is_some();
    // Asked only where `0` asks for it: the count reads the affinity mask and
    // the cgroup quota.
    let may_run_on = match installed {
        Some(installed) if concurrent && THREADS && config.user_pool == 0 => {
            (installed.may_run_on)()
        }
        _ => 1,
    };
    let size = crate::runtime::run_config::pool_size(
        config.user_pool,
        concurrent,
        THREADS,
        i64::try_from(may_run_on).unwrap_or(i64::MAX),
    );
    usize::try_from(size).unwrap_or(1).max(1)
}

/// The runtime configuration, read once: the runtime's start, [`user_cores`]
/// and [`walk_threads`] each need it, in any order.
fn settings() -> Config {
    static READ: OnceLock<Config> = OnceLock::new();
    *READ.get_or_init(|| config::load().unwrap_or_else(report))
}

/// A configuration file that does not parse is the operator's to fix, and a
/// program that silently ran on the defaults instead would hide it. The
/// program still starts - refusing to start over a tuning file would be worse
/// - and the reason is on standard error, once.
fn report(why: String) -> Config {
    eprintln!("nikaia: {why}");
    eprintln!("nikaia: the runtime is starting on its default settings");
    crate::runtime::run_config::config_default()
}

/// **Runs `body` and catches a panic that leaves it** (ADR-platform-layer-v1:
/// the unwind is a platform primitive, no decision in it). Every place the
/// runtime and the emitted code catch a panic goes through here.
///
/// Under `cfg(kani)` the body runs directly and its value is `Ok`
/// (ADR-proof-kani-v1 D4, D8, #4167): Kani compiles no `catch_unwind`, and it
/// reports any panic in the body as a failed check, so the `Err` arm is
/// unreachable in a passing proof and the check is only stricter. Without
/// `cfg(kani)` this is `catch_unwind` (D1).
#[cfg(not(kani))]
#[inline(always)]
pub fn caught<T>(body: impl FnOnce() -> T) -> std::thread::Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(body))
}

/// **Runs `body`; a panic in it is Kani's failed check** (ADR-proof-kani-v1
/// D4, D8): the `cfg(kani)` arm of the primitive above.
#[cfg(kani)]
#[inline(always)]
pub fn caught<T>(body: impl FnOnce() -> T) -> std::thread::Result<T> {
    Ok(body())
}

/// **A `thread_local!`'s value, with no destructor under `cfg(kani)`**
/// (ADR-proof-kani-v1 D4 amendment): Kani cannot compile the registration
/// of a thread-local's destructor (it reaches `catch_unwind`), and a harness
/// never ends its thread. Without `cfg(kani)` it is the value itself (D1).
#[cfg(not(kani))]
pub(crate) type Kept<T> = T;
/// The `cfg(kani)` arm of [`Kept`].
#[cfg(kani)]
pub(crate) type Kept<T> = std::mem::ManuallyDrop<T>;

/// **`value` as a thread-local keeps it** ([`Kept`]).
#[cfg(not(kani))]
#[inline(always)]
pub(crate) const fn kept<T>(value: T) -> Kept<T> {
    value
}
/// The `cfg(kani)` arm of [`kept`].
#[cfg(kani)]
#[inline(always)]
pub(crate) const fn kept<T>(value: T) -> Kept<T> {
    std::mem::ManuallyDrop::new(value)
}

/// **A moment of the task gate's clock** (ADR-proof-kani-v1 D4 amendment 6,
/// ADR-platform-layer-v1: the clock is a platform primitive, no decision in
/// it). Without `cfg(kani)` it is `std::time::Instant` itself (D1: the Rust
/// stays the same).
#[cfg(not(kani))]
pub type Moment = std::time::Instant;

/// The `cfg(kani)` arm of [`Moment`]: nanoseconds of a per-thread count
/// ([`now`]). It offers only what the gate uses of `Instant`.
#[cfg(kani)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Moment(u64);

#[cfg(kani)]
impl Moment {
    /// The time from `earlier` to `self`, zero where `earlier` is later.
    pub fn saturating_duration_since(self, earlier: Moment) -> std::time::Duration {
        std::time::Duration::from_nanos(self.0.saturating_sub(earlier.0))
    }

    /// `self` plus `span`, `None` past the count's end.
    pub fn checked_add(self, span: std::time::Duration) -> Option<Moment> {
        let nanos = u64::try_from(span.as_nanos()).ok()?;
        self.0.checked_add(nanos).map(Moment)
    }
}

/// **The task gate's clock now** (amendment 6). Without `cfg(kani)` it is
/// `Instant::now()` (D1).
#[cfg(not(kani))]
#[inline(always)]
pub fn now() -> Moment {
    std::time::Instant::now()
}

#[cfg(kani)]
thread_local! {
    /// The last moment [`now`] handed out on this thread.
    static KANI_CLOCK: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The `cfg(kani)` arm of [`now`]: Kani has no `clock_gettime`, so each read
/// advances this thread's count by an arbitrary non-negative step
/// (`kani::any`, saturating). Time never runs backwards, as `Instant`
/// promises, and every pace is open: the gate is checked for each one.
#[cfg(kani)]
pub fn now() -> Moment {
    let step: u64 = kani::any();
    KANI_CLOCK.with(|clock| {
        let at = clock.get().saturating_add(step);
        clock.set(at);
        Moment(at)
    })
}

/// **`cx` is polled again no later than `at`** (amendment 6): without
/// `cfg(kani)` the clock is armed as a `sleep` arms it ([`timer::wake_at`]).
#[cfg(not(kani))]
#[inline(always)]
pub(crate) fn wake_at(_cx: &std::task::Context<'_>, at: Moment) {
    timer::wake_at(at);
}

/// The `cfg(kani)` arm of [`wake_at`]: the timer counts in `Instant`s, so
/// `cx` is woken for the next round, and the clock's open step may reach
/// `at` by then or not.
#[cfg(kani)]
pub(crate) fn wake_at(cx: &std::task::Context<'_>, _at: Moment) {
    cx.waker().wake_by_ref();
}

/// **`main`'s body, and standard output emptied when a panic leaves it**
/// (ADR-output-buffering-v1 D3.5, "on every end"; ADR-platform-layer-v1:
/// the unwind is a platform primitive, no decision in it).
///
/// The panic hook empties the buffer before the unwind (D3.3), but what the
/// unwind's drops print comes after it, and [`Started::finish`] is not
/// reached. So the emitted `main` runs its body here: on a panic the buffer is
/// emptied as a step of this path, not a `Drop` (ADR-348 D2), and the panic
/// goes on as it would have.
pub fn main_body<T>(body: impl FnOnce() -> T) -> T {
    match caught(body) {
        Ok(outcome) => outcome,
        Err(panic) => {
            crate::io::out_point();
            // **A full block in `main` ends the program as a panic in `main`
            // does, with the message of `task::OverBudget`** (ADR-327 D14):
            // `task_block::full` unwinds past the panic hook, so the sentence
            // the hook would have written is written here.
            if let Some(over) = panic.downcast_ref::<task_block::OverBudget>() {
                eprintln!("the program stopped: {over}");
            }
            std::panic::resume_unwind(panic)
        }
    }
}

/// What [`start`] hands back: the drain, as a value a generated `main` holds.
///
/// Not a `Drop` guard, deliberately. ADR-297 D6's drain has an outcome - it
/// names every resource that did not finish - and a destructor is the wrong
/// place for something that reports.
#[must_use = "the runtime is drained by calling `finish`"]
pub struct Started {
    /// **`main`'s block** ([ADR-327](../../../docs/specification/adr/adr-327.md)
    /// D14, D15): `main` is the root task and allocates from a block of its
    /// own, with the budget of the first decision, taken before `main` runs.
    /// The entry puts it in place around `__nikaia_main` with
    /// [`Started::root`]. Here it is created, empty: a block takes its memory
    /// only when something is first placed in it. What `main` hands back is
    /// built outside (D9), so the block may go with this value.
    root: crate::block::Block,
}

impl Started {
    /// The runtime's handle, with `main`'s block sized and not yet taken.
    fn new() -> Started {
        Started {
            root: crate::block::for_main(),
        }
    }

    /// **`main`'s block** (D14), for [`crate::block::enter`] around `main`.
    pub fn root(&self) -> &crate::block::Block {
        &self.root
    }

    /// Drain, bounded by the configured deadline, and warn about what did not
    /// finish (ADR-297 D6).
    ///
    /// Then the errors of detached tasks go to standard error, and the first
    /// fatal one's code ends the process (ADR-346 D6); an expired drain still
    /// ends with `70`.
    pub fn finish(self) {
        // What `main` held is gone; the drain frees again (ADR-348 D1).
        exit::drain_begins();
        let deadline = RUNTIME.get().map(|runtime| runtime.config.cleanup_deadline);
        let left = self.drain();
        // **Standard output's buffer, emptied as a step of this path**
        // (ADR-output-buffering-v1 D3.5; ADR-348 D2: no `Drop`), before the
        // detached tasks' errors go to standard error.
        crate::io::out_ended();
        let code = crate::task::report_detached();
        if let Some(deadline) = deadline
            && left > 0
        {
            expired(left, deadline);
        }
        if let Some(code) = code {
            std::process::exit(code);
        }
    }

    /// **Drain, bounded by the configured deadline, and count what did not
    /// finish** rather than ending the process: a library's `shutdown` answers
    /// `E_CLEANUP` with it, because the host survives
    /// ([ADR-284](../../../docs/specification/adr/adr-284.md) D10).
    pub fn drain(self) -> usize {
        let left = self.drained();
        // A library's `shutdown` is an end too (ADR-output-buffering-v1
        // D3.5): what it printed reaches its reader; a failure is kept.
        crate::io::out_point();
        left
    }

    /// [`Started::drain`]'s drain itself.
    fn drained(self) -> usize {
        // A runtime that was never started has nothing to drain (`on_demand`).
        let Some(runtime) = RUNTIME.get() else {
            return 0;
        };
        let deadline = runtime.config.cleanup_deadline;
        if deadline.is_zero() {
            // "0" disables draining, which is ADR-297 D6's own word for it.
            return 0;
        }
        let left = runtime.workers.drain(deadline);
        // **And the readiness registrations**, which the worker drain used to
        // cover because a readiness wait *was* a worker operation. What is
        // waited for here is a wait that may never answer — a socket nobody
        // writes to — and the deadline is exactly what bounds it (ADR-297 D6).
        // Counted, not waited for a second deadline's worth: what is left of
        // the first one is what is left.
        left + readiness_drain(deadline)
    }
}

/// **A cleanup that did not finish is a failure of the program**
/// ([ADR-297](../../../docs/specification/adr/adr-297.md) D7, D8).
///
/// **Exit 70**, which is `EX_SOFTWARE` from `sysexits.h` — the Unix convention
/// for *the program could not complete its work correctly*, which is what
/// happened. It is fixed, documented, and distinct from a panic's status (an
/// abort is `134` on Linux) so that a script can tell the two apart. A program
/// whose cleanups all finished exits as it would have anyway, and one built
/// with `cleanup-deadline = "0"` expires nothing (D3).
///
/// **Through the panic path**, which is D2 and is why this raises one rather
/// than printing: the message has to reach the program's **panic hook**, so
/// that whatever collects crash reports collects this. Standard output is
/// never written to — it belongs to the program's output and may be the very
/// file somebody is waiting for.
///
/// **What `panic = "abort"` costs is the status and not the message.** There
/// the process is gone before this returns, with the abort's own status; the
/// hook has already run and said what happened. The exit code is the one thing
/// a build for that profile cannot have, and it is named here rather than left
/// to be discovered.
///
/// **A cleanup is named** where one was cut off
/// ([ADR-297](../../../docs/specification/adr/adr-297.md) D5,
/// [`cleanups_expired`]); what is left after every cleanup finished is I/O
/// nobody waits for by name, and that is counted.
fn expired(left: usize, deadline: std::time::Duration) {
    ended_by_the_deadline(format!(
        "nikaia: {left} pending I/O operation(s) did not finish within the {}s cleanup \
         deadline and were abandoned",
        deadline.as_secs_f64()
    ));
}

/// **The cleanups an expired deadline cut off, each by name** (ADR-297 D5,
/// ADR-297 D8): the same status and the same path as [`expired`].
pub(crate) fn cleanups_expired(cut: &[String], deadline: std::time::Duration) {
    let named: Vec<String> = cut
        .iter()
        .map(|what| {
            format!(
                "nikaia: the cleanup of {what} did not finish within the {}s cleanup \
                 deadline and was abandoned",
                deadline.as_secs_f64()
            )
        })
        .collect();
    ended_by_the_deadline(named.join("\n"));
}

fn ended_by_the_deadline(said: String) {
    // The hook runs on the way out of this, which is the whole reason for the
    // panic: it is the program's own, and a crash-report collector's if one is
    // installed.
    let _ = caught(move || panic!("{said}"));
    std::process::exit(EXIT_CLEANUP_EXPIRED);
}

/// `EX_SOFTWARE` from `sysexits.h`
/// ([ADR-297](../../../docs/specification/adr/adr-297.md) D7).
pub const EXIT_CLEANUP_EXPIRED: i32 = 70;

impl Runtime {
    pub(crate) fn build(user_code: UserCode, config: Config) -> Runtime {
        let workers = worker::Workers::start(config.io_workers as usize);

        #[cfg(all(target_os = "linux", feature = "async-io"))]
        let ring = match (config.io_method, RING.get()) {
            // **No ring installed** (ADR-threads-v3 D9): the blocking path,
            // run on the calling thread, a pinned `uring` too: nothing else
            // is ever in flight to overlap with.
            (_, None) => None,
            // **Run-time detection.** `IoUring::new` is the probe: an older
            // kernel answers `ENOSYS` and a sandbox that forbids the syscall
            // answers `EPERM`, and either way the program runs on the
            // blocking path rather than failing to start.
            (Method::Auto, Some(open)) => open().ok().map(Mutex::new),
            (Method::Uring, Some(open)) => match open() {
                Ok(ring) => Some(Mutex::new(ring)),
                // Pinned, and not available: a failure to start. The whole
                // point of pinning a mechanism is to find out whether it is
                // there, so falling back silently would defeat it (D5).
                Err(e) => panic!(
                    "nikaia: `io-method = \"uring\"` was pinned in {} and this machine \
                     has no io_uring ({e}); `auto` falls back, `uring` does not",
                    config::FILE
                ),
            },
            (Method::Blocking, Some(_)) => None,
        };

        #[cfg(all(target_os = "linux", feature = "async-io"))]
        let files = if ring.is_some() {
            Files::Completion
        } else {
            Files::Blocking
        };
        #[cfg(not(all(target_os = "linux", feature = "async-io")))]
        let files = Files::Blocking;

        // Read out of the ring before the lock closes over it: a `write` may
        // not wait for a park (D1), so the number lives beside the lock.
        #[cfg(all(target_os = "linux", feature = "async-io"))]
        let bell = ring
            .as_ref()
            .map(|ring| ring.lock().unwrap_or_else(|e| e.into_inner()).bell());

        Runtime {
            config,
            user_code,
            files,
            workers,
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            ring,
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            bell,
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            wanting: std::sync::atomic::AtomicUsize::new(0),
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            parkers: std::sync::atomic::AtomicUsize::new(0),
            user_pool: OnceLock::new(),
            pool_size: OnceLock::new(),
        }
    }

    /// The four settings this process started on.
    pub fn config(&self) -> Config {
        self.config
    }

    /// Which mechanism files actually got, after detection.
    pub fn files(&self) -> Files {
        self.files
    }

    /// What `user-pool` said.
    pub fn user_code(&self) -> UserCode {
        self.user_code
    }

    /// How many workers run user code, worked out the first time it is asked.
    fn pool_size(&self) -> usize {
        *self
            .pool_size
            .get_or_init(|| pool_size(self.user_code, &self.config))
    }

    /// The executor for user tasks **where it has started**: asking does not
    /// start it. What the drain, the park and the idle read ask, since a pool
    /// that has not started holds no task.
    pub fn user_pool(&self) -> Option<&std::sync::Arc<pool::Pool>> {
        self.user_pool.get()
    }

    /// The executor a spawn puts its task on, started here the first time
    /// one needs it (ADR-threads-v3 D2): at a `user-pool` above 1 with more
    /// than one worker. `None` is the program's own thread (D6).
    pub fn pool_for_tasks(&self) -> Option<&std::sync::Arc<pool::Pool>> {
        // The pool starts only where the program installed it
        // (ADR-threads-v3 D9).
        let start = POOL.get()?.start;
        if self.user_code != UserCode::Concurrent || self.pool_size() <= 1 {
            return None;
        }
        Some(self.user_pool.get_or_init(|| start(self.pool_size())))
    }

    /// How many threads run user code (ADR-372 D1, ADR-threads-v3 D2): the
    /// pool's where it started, which may have got fewer threads than it asked
    /// for, else the size it starts at. At least one.
    pub fn cores(&self) -> usize {
        match self.user_pool() {
            Some(pool) => pool.threads().max(1),
            None => self.pool_size(),
        }
    }

    /// How many I/O operations are queued and unanswered.
    pub fn pending(&self) -> usize {
        // **And the readiness registrations**, which used to be worker
        // operations and are counted here for the reason they were counted
        // there: the park asks *is anything outstanding* before it sleeps, and
        // ADR-297 D6's drain asks it before it lets a program go. What changed
        // in 0.0.165 is the mechanism and not the answer ([`readiness`]).
        self.workers.pending() + readiness_outstanding()
    }

    /// One line naming what started and how, for `--runtime` and for a bug
    /// report that has to say which path it was on.
    pub fn describe(&self) -> String {
        format!(
            "io-workers={} io-method={} (chose {}) user-pool={} cleanup-deadline={:?} user-code={}",
            self.config.io_workers,
            crate::runtime::run_config::method_spelled(&self.config.io_method),
            self.files.as_str(),
            match (self.user_pool(), self.pool_size()) {
                (Some(pool), _) => pool.threads().to_string(),
                (None, 1) => "none".to_string(),
                (None, size) => format!("{size} (not started)"),
            },
            self.config.cleanup_deadline,
            match self.user_code {
                UserCode::Sequential => "sequential",
                UserCode::Concurrent => "concurrent",
            }
        )
    }

    #[cfg(all(target_os = "linux", feature = "async-io"))]
    fn with_ring<T>(&self, f: impl FnOnce(&mut uring::Ring) -> T) -> Option<T> {
        let ring = self.ring.as_ref()?;
        // A panic inside a file operation poisons this lock and must not lose
        // the ring: the buffers the kernel holds live in it, and dropping them
        // is the one thing `uring`'s soundness rule forbids. Recovering is
        // sound because the *next* operation reconciles the ring before it
        // submits anything.
        let held = match ring.try_lock() {
            Ok(held) => held,
            Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
            // **Somebody holds the ring, and may be parked in it**: at `yes`
            // the pool's pilot waits in `io_uring_enter` with this lock held
            // for up to a slice. A task on another worker that wants to submit
            // would wait that slice out, so it rings the bell first and the
            // park returns (#693). A holder that was not parked finds the
            // bell's completion on its next park, which then costs one turn.
            Err(std::sync::TryLockError::WouldBlock) => {
                use std::sync::atomic::Ordering;
                self.wanting.fetch_add(1, Ordering::SeqCst);
                if let Some(bell) = &self.bell {
                    bell.ring();
                }
                let held = ring.lock().unwrap_or_else(|e| e.into_inner());
                self.wanting.fetch_sub(1, Ordering::SeqCst);
                held
            }
        };
        Some(self.with_held(held, f))
    }

    /// **Park in the ring, or on the bell while another thread has it** (#693).
    ///
    /// Two threads can want to park at once - at `yes` the pool's pilot, and
    /// `main` while no task is on the pool - and only one can be inside
    /// `io_uring_enter`. The other waits on the bell rather than for the lock:
    /// whatever wakes the one inside moves the count too (an answer it reaps is
    /// counted in [`Runtime::with_held`], a worker's ring counts itself), so
    /// the one outside hears every wake it would have heard in the ring. A park
    /// also stands back for a thread that wants the ring to submit: the lock is
    /// not fair, and a parker looping straight back into the ring took it again
    /// before the waiting thread was scheduled.
    ///
    /// **`FINISHED` is held while the ring is tried**, and `with_held` takes it
    /// to tell the parkers after it has let the ring go, so a ring let go
    /// between the try and the wait still wakes this wait.
    #[cfg(all(target_os = "linux", feature = "async-io"))]
    fn park_in_ring(&self, since: i64, limit: Option<std::time::Duration>) -> bool {
        use std::sync::atomic::Ordering;
        let ring = self
            .ring
            .as_ref()
            .expect("`Files::Completion` means there is a ring");
        let until = limit.map(|limit| std::time::Instant::now() + limit);
        let mut count = FINISHED.lock().unwrap_or_else(|e| e.into_inner());
        self.parkers.fetch_add(1, Ordering::SeqCst);
        let held = loop {
            if *count > since {
                self.parkers.fetch_sub(1, Ordering::SeqCst);
                return true;
            }
            if self.wanting.load(Ordering::SeqCst) == 0 {
                match ring.try_lock() {
                    Ok(held) => break held,
                    Err(std::sync::TryLockError::Poisoned(e)) => break e.into_inner(),
                    Err(std::sync::TryLockError::WouldBlock) => {}
                }
            }
            count = match until {
                None => BELL.wait(count).unwrap_or_else(|e| e.into_inner()),
                Some(until) => {
                    let left = until.saturating_duration_since(std::time::Instant::now());
                    if left.is_zero() {
                        self.parkers.fetch_sub(1, Ordering::SeqCst);
                        return false;
                    }
                    BELL.wait_timeout(count, left)
                        .unwrap_or_else(|e| e.into_inner())
                        .0
                }
            };
        };
        self.parkers.fetch_sub(1, Ordering::SeqCst);
        drop(count);
        let left = until.map(|until| until.saturating_duration_since(std::time::Instant::now()));
        self.with_held(held, |ring| {
            ring.park(since, self.pending() > 0, left, io::generation)
        })
    }

    /// Run `f` on the ring already held, count what it reaped, and let the
    /// ring go.
    #[cfg(all(target_os = "linux", feature = "async-io"))]
    fn with_held<T>(
        &self,
        mut held: crate::rt::sync::MutexGuard<'_, uring::Ring>,
        f: impl FnOnce(&mut uring::Ring) -> T,
    ) -> T {
        let before = held.answered();
        let out = f(&mut held);
        // **An answer this call reaped may be another thread's**, and that
        // thread learns of it here or not at all. The ring is shared: a poll
        // or a park on one thread takes every completion off the queue, so a
        // thread whose read finished while somebody else held the ring finds
        // its slot answered and nothing else changed - no count moved, no bell
        // rang - and a park it enters next waits for a completion that has
        // already come. Where its read needs another turn, which only its own
        // poll submits, that wait is for ever while any other operation is
        // outstanding, with the ring's lock held and every thread behind it.
        // Found as the arm64 CI job hanging in
        // `many_threads_reading_and_writing_at_once_each_get_their_own_answer`
        // (0.0.259).
        //
        // **Counted while the ring is still held**, which is what makes it
        // impossible to miss: [`io::park_for`] reads the count under this same
        // lock before it waits, so a park that follows this call sees it moved
        // and returns, and one that came before it is the one that reaped.
        if held.answered() != before {
            let mut count = FINISHED.lock().unwrap_or_else(|e| e.into_inner());
            *count += 1;
            BELL.notify_all();
        }
        drop(held);
        // A park waiting for the ring can have it now.
        if self.parkers.load(std::sync::atomic::Ordering::SeqCst) > 0 {
            let _count = FINISHED.lock().unwrap_or_else(|e| e.into_inner());
            BELL.notify_all();
        }
        out
    }
}

/// I/O, as the one surface D3 asks for.
///
/// Every function here is what a Nikaia program reaches through `std::fs` and
/// `std::net`. Which mechanism serves it is decided inside, at startup, and a
/// caller cannot tell - which is what makes a change of mechanism a `std`
/// change.
pub mod io {
    #[cfg(feature = "async-io")]
    use super::Interest;
    use super::{Files, Path, handle, worker};
    use crate::fs::{Named, Opening};

    /// To read, without waiting in `open` for a FIFO's writer (#2137): what
    /// opens is read here or on the ring where it is a regular file, and
    /// opened again on a worker, where waiting is allowed, where it is not.
    const READ_AT_ONCE: Opening = Opening {
        nonblock: true,
        ..Opening::READ
    };
    use std::io::{Error, Result};

    /// The invariant ADR-037 D2 rests on, checked rather than assumed.
    ///
    /// The I/O thread is the compiler's, so `std`'s user-facing functions are
    /// never *on* it: one of them being called from a worker would mean a
    /// worker had been handed something other than an [`worker::Op`], which
    /// the type system already forbids. A `debug_assert` is the belt for the
    /// braces.
    fn off_the_io_thread() {
        debug_assert!(
            !worker::on_io_worker(),
            "a `std` I/O call reached an I/O worker; the worker's inbox takes \
             operations, never code (ADR-037 D2)"
        );
    }

    /// A whole file, as bytes.
    pub fn read(path: &Path) -> Result<Vec<u8>> {
        off_the_io_thread();
        let mut both = read_all(&[path]);
        both.pop().expect("one path, one answer")
    }

    /// Two files, **both in flight at once**, answered in the order they were
    /// asked for.
    ///
    /// This is the shape ADR-292 predicted and could not measure: two
    /// operations that meet on nothing, neither waiting for the other, and no
    /// thread started or woken for the pair. `benches/overlap/src/bin/runtime.rs`
    /// is what puts the number on it.
    ///
    /// It is `std`'s own function over `std`'s own operations, which is why it
    /// exists at `user-pool = 1`: nothing the *user* wrote runs
    /// concurrently here, and the two reads are `std`'s
    /// ([ADR-037](../../../../docs/specification/adr/adr-037.md) D2).
    pub fn read_both(a: &Path, b: &Path) -> (Result<Vec<u8>>, Result<Vec<u8>>) {
        off_the_io_thread();
        let mut both = read_all(&[a, b]);
        let second = both.pop().expect("two paths, two answers");
        let first = both.pop().expect("two paths, two answers");
        (first, second)
    }

    /// Every path, all of them in flight at once. The one place the mechanism
    /// is chosen.
    fn read_all(paths: &[&Path]) -> Vec<Result<Vec<u8>>> {
        let runtime = handle();
        match runtime.files() {
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            Files::Completion => runtime
                .with_ring(|ring| ring.read_many(paths))
                .expect("`Files::Completion` means there is a ring"),
            #[cfg(not(all(target_os = "linux", feature = "async-io")))]
            Files::Completion => unreachable!("no completion queue off Linux"),
            Files::Blocking => blocking_read_all(paths),
        }
    }

    /// D3's fallback, for the machine with no completion queue.
    ///
    /// **The last operation of a batch runs on the calling thread**, and the
    /// rest go to the I/O workers, which are already running - so a pair of
    /// reads is *one* message rather than two, and a lone read is none at all.
    ///
    /// That split is the measurement, not a micro-optimisation. A caller that
    /// is going to block until the answer arrives gains nothing from handing
    /// its own work to another thread and waiting for it: it pays a wake-up
    /// and buys no overlap. Where a *pair* is asked for, the second operation
    /// has something to overlap with and the wake-up buys something - and that
    /// wake-up is exactly the cost ADR-292 measured and could not remove,
    /// which is why D3 does not put files here when the kernel can complete
    /// them instead.
    fn blocking_read_all(paths: &[&Path]) -> Vec<Result<Vec<u8>>> {
        let runtime = handle();
        let (queued, here) = paths.split_at(paths.len().saturating_sub(1));

        let mut waiting = Vec::with_capacity(queued.len());
        for path in queued {
            let (reply, answer) = std::sync::mpsc::channel();
            let sent = runtime.workers.send(worker::Op::Read {
                named: Named::from(*path).to_owned(),
                reply,
            });
            waiting.push(sent.then_some(answer));
        }

        // Started last and finished first: the operations already in flight
        // are the ones being overlapped with.
        let mine = here.first().map(std::fs::read);

        let mut out: Vec<Result<Vec<u8>>> = waiting
            .into_iter()
            .map(|answer| match answer {
                Some(answer) => answer
                    .recv()
                    .unwrap_or_else(|_| Err(Error::other("the runtime's I/O worker went away"))),
                None => Err(Error::other("the runtime has already been drained")),
            })
            .collect();
        out.extend(mine);
        out
    }

    /// A whole file, written.
    ///
    /// **The copy happens where the kernel needs it and nowhere else.** On the
    /// completion path the buffer handed over has to outlive the submission, so
    /// `std` gives the ring a `Vec` it owns outright - that is `rt::uring`'s
    /// soundness rule and not a convenience, and there is no borrowed buffer to
    /// keep alive because there is no borrowed buffer. On the blocking path the
    /// caller is blocked for the whole of the write, so the bytes are written
    /// straight out of the caller's own slice and nothing is copied.
    pub fn write(path: &Path, bytes: &[u8], append: bool, create: bool) -> Result<()> {
        off_the_io_thread();
        let runtime = handle();
        match runtime.files() {
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            Files::Completion => runtime
                .with_ring(|ring| ring.write(path, bytes.to_vec(), append, create))
                .expect("`Files::Completion` means there is a ring"),
            #[cfg(not(all(target_os = "linux", feature = "async-io")))]
            Files::Completion => unreachable!("no completion queue off Linux"),
            // One operation, and the caller is going to wait for it: a worker
            // would cost a wake-up and buy no overlap.
            Files::Blocking => worker::blocking_write(path.into(), bytes, append, create),
        }
    }

    /// **A file operation in flight**, whichever mechanism is serving it.
    ///
    /// D3's one surface, as a value: a caller polls this and cannot tell
    /// whether the kernel is doing the read or an I/O worker is. That is the
    /// same claim `read` above makes for a caller that waits, and it is the
    /// claim [ADR-055](../../../../docs/specification/adr/adr-055.md) §6 step 3
    /// needs for one that suspends instead.
    pub enum InFlight {
        /// A slot on the ring.
        #[cfg(all(target_os = "linux", feature = "async-io"))]
        Ring(usize),
        /// An I/O worker's reply, on its own channel.
        Worker(std::sync::mpsc::Receiver<Result<Vec<u8>>>),
        /// Finished before it was ever polled - a path that does not exist
        /// fails at the `open`, and a write on the fallback runs on the calling
        /// thread.
        ///
        /// `None` once it has been taken, which is what makes polling it twice
        /// an error rather than a second answer.
        Done(Option<Result<Vec<u8>>>),
        /// Asked of the host, on `wasm32-unknown`: its id in
        /// [`super::hosted`]'s table, answered by the `.js` (#4338).
        #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
        Host(i32),
    }

    impl Drop for InFlight {
        /// **A slot given back without its answer being taken.**
        ///
        /// A future dropped before it finished - a `catch` that diverted, a
        /// task nobody polled again - still holds a ring slot, and the ring
        /// cannot tell that from one somebody is about to come back for. So the
        /// handle says so itself: `abandon` stops the slot being anybody's, and
        /// the next operation reclaims it once the kernel's completions for its
        /// buffer are in (`uring::Job::owned`, rule 2).
        ///
        /// The buffer is *not* freed here, and that is the soundness rule
        /// rather than an omission.
        fn drop(&mut self) {
            #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
            if let InFlight::Host(id) = self {
                super::hosted::forget(*id);
            }
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            if let InFlight::Ring(slot) = self {
                let slot = *slot;
                handle().with_ring(|ring| ring.abandon(slot));
                InFlight::let_go();
            }
        }
    }

    /// **How many ring slots a future is holding**, for D2 of
    /// [ADR-263](../../../../docs/specification/adr/adr-263.md): the ring's
    /// own operations are outstanding work that [`super::Runtime::pending`]
    /// does not count, because the ring is not a worker.
    ///
    /// Raised where a slot becomes an [`InFlight::Ring`], lowered where that
    /// value gives it up - answered in [`poll`], or dropped unanswered. An
    /// abandoned slot the kernel has not finished with leaves the count at the
    /// drop: nobody is waiting for its answer, which is what D2 asks about.
    static RING_HELD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    impl InFlight {
        #[cfg(all(target_os = "linux", feature = "async-io"))]
        fn held(slot: usize) -> InFlight {
            RING_HELD.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            InFlight::Ring(slot)
        }

        #[cfg(all(target_os = "linux", feature = "async-io"))]
        fn let_go() {
            RING_HELD.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        }
    }

    /// **The runtime has nothing else in flight**
    /// ([ADR-263](../../../../docs/specification/adr/adr-263.md) D2), asked by
    /// the thread about to make a file operation.
    ///
    /// Every part answers *no* when in doubt, which costs a read the hand-off
    /// and never costs an overlap anything:
    ///
    /// * **`main` is the one future being polled**, with no task of this
    ///   thread's queue started ([`super::exec::main_alone`]). A task, and
    ///   every thread of the pool, reads through the runtime.
    /// * **No branch of an `overlap` or a `select`** is being polled
    ///   ([`crate::task::inside_a_block`]). A block's branches are no tasks,
    ///   and its first branch would otherwise read to the end before its second
    ///   began.
    /// * **No task lives on the pool** (a `user-pool` above 1).
    /// * **No operation is outstanding** on a worker, the readiness poller or
    ///   the ring, and **no timer is armed**.
    ///
    /// **Nothing can make it false between this and the read.** A task is
    /// started by `spawn`, which is code the program wrote, or by `block_on`
    /// itself (`cleanup`'s orphans) - and with `main` alone and no task alive,
    /// the only code of the program running is the caller, which is about to
    /// block. The workers, the poller and the clock only answer operations
    /// already counted here, and there are none. `block_on`'s own park makes
    /// the same argument for taking the I/O itself when the pool is empty.
    ///
    /// **A runtime not started yet** has no worker, no ring and no pool, so
    /// nothing of its own is in flight: the read is decided without
    /// starting it (ADR-270 D8, ADR-threads-v3 D9), and a program that reads
    /// only regular files never builds it.
    fn idle(runtime: Option<&super::Runtime>) -> bool {
        super::exec::main_alone()
            && !crate::task::inside_a_block()
            && !super::timer::armed()
            && RING_HELD.load(std::sync::atomic::Ordering::Acquire) == 0
            && super::readiness_outstanding_if_started() == 0
            && runtime.is_none_or(|runtime| {
                runtime.workers.pending() == 0
                    && runtime.user_pool().is_none_or(|pool| pool.live() == 0)
            })
    }

    /// A whole **regular file**, read on this thread - or `None` for anything
    /// else (a pipe, a device, a socket), which the runtime reads as before
    /// (D1). A file whose `stat` size is only a hint, as in `/proc`, is read to
    /// its end all the same: the size sets the first allocation and not where
    /// the read stops.
    ///
    /// The `open` and the `stat` are the ring's own first two steps
    /// (`file_ring::Ring::begin_read`), made on this thread there too, so a path
    /// that does not open fails with the same error either way.
    ///
    /// **Opened `O_NONBLOCK`** (#2137): the read side of a FIFO with no writer
    /// would otherwise wait in `open` for one, on this thread, before the
    /// `stat` below could send it to the runtime - and this thread is the one
    /// running the program. On a regular file the flag changes nothing and
    /// costs no call; a FIFO's descriptor is handed back, and the runtime
    /// reads it where waiting is allowed (#3398: never closed and opened
    /// again, see [`worker::Op::ReadOpened`]).
    fn read_here(named: Named<'_>, mut bytes: Vec<u8>) -> Here {
        let file = match named.open(READ_AT_ONCE) {
            Ok(file) => file,
            Err(e) => return Here::Read(Err(e)),
        };
        let size = match file.metadata() {
            Ok(meta) if meta.is_file() => meta.len() as usize,
            Ok(_) => return Here::Elsewhere(file),
            Err(e) => return Here::Read(Err(e)),
        };
        // One byte past the size, as the ring asks for: the read that finds the
        // end costs a turn rather than a reallocation (ADR-263 D3).
        bytes.clear();
        bytes.reserve_exact(size + 1);
        Here::Read(read_rest(&file, &mut bytes).map(|()| bytes))
    }

    /// What [`read_here`] came to: the read, or the descriptor of a file
    /// that is not a regular one, still open, for the runtime to read.
    enum Here {
        Read(Result<Vec<u8>>),
        Elsewhere(std::fs::File),
    }

    /// **The file read to its end into `bytes`, whose room the size asked
    /// above already holds**: `File::read_to_end` would ask the size again
    /// (a second `statx` and an `lseek` a file, #3197's suite profile) before
    /// the same reads, and a `Take` has no size to ask, so its reads go
    /// straight into the spare room.
    fn read_rest(file: &std::fs::File, bytes: &mut Vec<u8>) -> Result<()> {
        use std::io::Read;
        file.take(u64::MAX).read_to_end(bytes).map(|_| ())
    }

    /// The same for a write: opened as the ring opens it, and written here if
    /// what opened is a regular file.
    #[cfg(all(target_os = "linux", feature = "async-io"))]
    fn write_here(
        named: Named<'_>,
        bytes: &[u8],
        append: bool,
        create: bool,
    ) -> Option<Result<Vec<u8>>> {
        use std::io::Write;

        let mut file = match named.open(Opening::writing(append, create)) {
            Ok(file) => file,
            Err(e) => return Some(Err(e)),
        };
        match file.metadata() {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => return None,
            Err(e) => return Some(Err(e)),
        }
        Some(file.write_all(bytes).map(|()| Vec::new()))
    }

    /// Start reading `path` whole, and hand back the operation.
    ///
    /// Nothing here waits. The mechanism is chosen exactly where `read_all`
    /// chooses it, and for the same reason: the choice is `std`'s, once, at
    /// startup.
    pub fn begin_read<'a>(named: impl Into<Named<'a>>) -> InFlight {
        begin_read_with(named.into(), Vec::new())
    }

    /// [`begin_read`], into `bytes` where the file is read on this thread
    /// (#2859): a buffer a loop freed is read into again. Elsewhere `bytes`
    /// is dropped and the read is [`begin_read`]'s.
    pub fn begin_read_into<'a>(named: impl Into<Named<'a>>, bytes: Vec<u8>) -> InFlight {
        begin_read_with(named.into(), bytes)
    }

    /// The two above. **A path is opened once** (#3398): the descriptor that
    /// found a file is not a regular one goes to the worker as it is, since
    /// closing it and opening the path again leaves a FIFO without a reader
    /// for a moment - long enough for a writer to come, write, close and take
    /// its bytes with it.
    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    fn begin_read_with(named: Named<'_>, bytes: Vec<u8>) -> InFlight {
        off_the_io_thread();
        // **ADR-263 D1**: on an idle runtime a regular file is read here.
        let opened = match idle(super::started()) {
            true => match read_here(named, bytes) {
                Here::Read(done) => return InFlight::Done(Some(done)),
                Here::Elsewhere(file) => Some(file),
            },
            false => None,
        };
        let runtime = handle();
        #[cfg(all(target_os = "linux", feature = "async-io"))]
        let opened = match opened {
            None if runtime.files() == Files::Completion => {
                let file = match named.open(READ_AT_ONCE) {
                    Ok(file) => file,
                    Err(e) => return InFlight::Done(Some(Err(e))),
                };
                match runtime
                    .with_ring(|ring| ring.begin_read(file))
                    .expect("`Files::Completion` means there is a ring")
                {
                    Ok(Ok(slot)) => return InFlight::held(slot),
                    // The `open` or the `stat` failed, which is a path walk and
                    // not a transfer: there was never anything on the ring.
                    Err(e) => return InFlight::Done(Some(Err(e))),
                    // Not a regular file (a FIFO, a device): read on a worker,
                    // which may wait there for a writer (#2137).
                    Ok(Err(file)) => Some(file),
                }
            }
            opened => opened,
        };
        #[cfg(not(all(target_os = "linux", feature = "async-io")))]
        if runtime.files() == Files::Completion {
            unreachable!("no completion queue off Linux");
        }
        let (reply, answer) = std::sync::mpsc::channel();
        let op = match opened {
            #[cfg(target_os = "linux")]
            Some(file) => worker::Op::ReadOpened { file, reply },
            // Off Linux a FIFO's `poll` before any writer is not specified to
            // wait, so the path is opened again there, waiting in `open`.
            _ => worker::Op::Read {
                named: named.to_owned(),
                reply,
            },
        };
        match runtime.workers.send(op) {
            true => InFlight::Worker(answer),
            false => InFlight::Done(Some(Err(Error::other(
                "the runtime has already been drained",
            )))),
        }
    }

    /// **On `wasm32-unknown` the host reads** (#4338): the name checked
    /// against its root here, then asked of the `.js` through `env.nikaia_io`;
    /// `bytes`, a buffer to read into elsewhere, is not needed.
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    fn begin_read_with(named: Named<'_>, bytes: Vec<u8>) -> InFlight {
        drop(bytes);
        hosted(named, host_io::READ, &[], 0)
    }

    /// **On `wasm32-unknown` the host writes** (#4338), as `begin_read_with`
    /// reads there: `append` and `create` go to the `.js` as flags.
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    pub fn begin_write<'a>(
        named: impl Into<Named<'a>>,
        bytes: &[u8],
        append: bool,
        create: bool,
    ) -> InFlight {
        let flags = match append {
            true => host_io::APPEND,
            false => 0,
        } | match create {
            true => host_io::CREATE,
            false => 0,
        };
        hosted(named.into(), host_io::WRITE, bytes, flags)
    }

    /// **A read or a write asked of the host**: the name checked against its
    /// root by component ([`Named::hosted`]), which is `Outside` before
    /// anything is asked; the root's depth rides in `flags` from bit 8, so
    /// the `.js` makes the root's directories on a write and no others.
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    fn hosted(named: Named<'_>, kind: i32, data: &[u8], flags: i32) -> InFlight {
        match named.hosted() {
            Ok((path, depth)) => {
                let flags = flags | (depth.min(0x7f_ffff) as i32) << 8;
                InFlight::Host(super::hosted::submit(kind, &path, data, flags))
            }
            Err(e) => InFlight::Done(Some(Err(e))),
        }
    }

    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    /// Start writing `bytes` to `path`, and hand back the operation.
    ///
    /// **On the fallback this is not in flight at all**, and that is D3's own
    /// split rather than a shortcut: `worker::blocking_write`'s comment says a
    /// caller that is going to wait for its own write gains nothing from
    /// handing it to another thread, and there is no `Op` for one. So on that
    /// path the write happens here and the operation is already `Done` - which
    /// a caller cannot tell apart from a very fast completion.
    pub fn begin_write<'a>(
        named: impl Into<Named<'a>>,
        bytes: &[u8],
        append: bool,
        create: bool,
    ) -> InFlight {
        let named = named.into();
        off_the_io_thread();
        let runtime = handle();
        // **ADR-263 D1**, on the path that has a ring to skip: the fallback
        // below already writes on this thread.
        #[cfg(all(target_os = "linux", feature = "async-io"))]
        if runtime.files() == Files::Completion
            && idle(Some(runtime))
            && let Some(done) = write_here(named, bytes, append, create)
        {
            return InFlight::Done(Some(done));
        }
        match runtime.files() {
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            Files::Completion => {
                let file = match named.open(Opening::writing(append, create)) {
                    Ok(file) => file,
                    Err(e) => return InFlight::Done(Some(Err(e))),
                };
                InFlight::held(
                    runtime
                        .with_ring(|ring| ring.begin_write(file, bytes.to_vec()))
                        .expect("`Files::Completion` means there is a ring"),
                )
            }
            #[cfg(not(all(target_os = "linux", feature = "async-io")))]
            Files::Completion => unreachable!("no completion queue off Linux"),
            Files::Blocking => InFlight::Done(Some(
                worker::blocking_write(named, bytes, append, create).map(|()| Vec::new()),
            )),
        }
    }

    /// Whether the operation has finished, and what it came to if it has.
    ///
    /// **Never blocks.** A future polls this and returns `Pending` on a `None`,
    /// having first read [`generation`] so that a completion arriving between
    /// the two cannot be missed.
    pub fn poll(operation: &mut InFlight) -> Option<Result<Vec<u8>>> {
        match operation {
            #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
            InFlight::Host(id) => {
                let done = super::hosted::taken(*id)?;
                // Taken, so `Drop` has nothing left to forget.
                *operation = InFlight::Done(None);
                Some(done)
            }
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            InFlight::Ring(slot) => {
                let slot = *slot;
                let done = handle()
                    .with_ring(|ring| ring.poll_slot(slot))
                    .expect("`Files::Completion` means there is a ring");
                if done.is_some() {
                    // **The slot is not ours any more**, so `Drop` must not
                    // give it back: `poll_slot` cleared it when it handed the
                    // answer over, and by the time this value is dropped the
                    // index may already belong to another operation - giving
                    // *that* one's slot away is the defect `Job::owned` exists
                    // to prevent.
                    //
                    // **Replaced without being dropped.** A plain assignment
                    // drops the old `Ring(slot)`, which is exactly the `Drop`
                    // this comment forbids, run after the lock was released:
                    // another thread had taken the slot in between, lost it
                    // to `abandon`, and was answered *the runtime lost a file
                    // operation's slot*
                    // (`fs::tests::many_threads_reading_and_writing_at_once_each_get_their_own_answer`).
                    // The old value is an index and nothing else, so
                    // forgetting it leaks nothing.
                    std::mem::forget(std::mem::replace(operation, InFlight::Done(None)));
                    InFlight::let_go();
                }
                done
            }
            InFlight::Worker(answer) => match answer.try_recv() {
                Ok(done) => Some(done),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    Some(Err(Error::other("the runtime's I/O worker went away")))
                }
            },
            InFlight::Done(done) => Some(done.take().unwrap_or_else(|| {
                Err(Error::other(
                    "a file operation was asked for its answer twice",
                ))
            })),
        }
    }

    /// **A file operation, as something that can be awaited.**
    ///
    /// The whole of what makes a `std` read a suspension point: it polls the
    /// operation, and where the operation has not finished it returns
    /// `Pending` **with the waker recorded by the executor rather than here**.
    /// That is not a shortcut - the executor is the only thing on this thread
    /// that parks, and it parks in the I/O (`exec::block_on`), so it is already
    /// awake when the answer arrives and re-arms what it is holding. A waker
    /// stored here would be a second mechanism for the same wake.
    pub struct Reading {
        operation: InFlight,
    }

    impl std::future::Future for Reading {
        type Output = Result<Vec<u8>>;

        fn poll(
            self: std::pin::Pin<&mut Self>,
            context: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Self::Output> {
            match poll(&mut self.get_mut().operation) {
                Some(done) => std::task::Poll::Ready(done),
                None => {
                    // **No waker is stored and none is rung**, which is the one
                    // place this executor differs from a general one. What this
                    // waits for is the I/O, the executor is the only thing on
                    // this thread that parks, and it parks *in* the I/O
                    // (`exec::block_on`) - so when the answer arrives the
                    // executor is already awake and re-arms everything it is
                    // holding. Ringing the waker here instead would be a spin:
                    // a ready task with an unfinished read, polled round after
                    // round, and never a park to wait in.
                    let _ = context;
                    crate::rt::timer::untold();
                    std::task::Poll::Pending
                }
            }
        }
    }

    /// Read `path` whole, as a future.
    pub fn reading(named: Named<'_>) -> Reading {
        Reading {
            operation: begin_read(named),
        }
    }

    /// Read `path` whole into `bytes`, as a future ([`begin_read_into`]).
    pub fn reading_into(named: Named<'_>, bytes: Vec<u8>) -> Reading {
        Reading {
            operation: begin_read_into(named, bytes),
        }
    }

    /// Write `bytes` to `path`, as a future.
    pub fn writing(named: Named<'_>, bytes: &[u8], append: bool, create: bool) -> Reading {
        Reading {
            operation: begin_write(named, bytes, append, create),
        }
    }

    /// The count of I/O completions the runtime has seen, read **before** a
    /// poll so that [`park`] cannot wait for a ring that has already been rung.
    pub fn generation() -> i64 {
        *super::FINISHED.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// **Wait for the bell**, which is what a thread that is *not* driving the
    /// I/O has to wait on.
    ///
    /// At a `user-pool` above 1 the pool's pilot owns the I/O park
    /// ([`crate::rt::pool`] says why exactly one thread may), so the main
    /// thread cannot take it — and on the completion path it must not try:
    /// a thread inside `io_uring_enter` is woken by the kernel and by nothing
    /// else, so a task on another thread filling the slot `main` is joining
    /// would never reach it.
    ///
    /// What everything that could wake `main` has in common is that it rings
    /// this bell: an I/O worker after an operation, a completion reaped from
    /// the ring (`Runtime::with_ring` counts it), a `Slot` being filled, a task finishing. So this is the one
    /// wait, and `false` means the bound ran out with nothing having moved.
    pub fn wait_for_bell(since: i64, limit: Option<std::time::Duration>) -> bool {
        // A thread about to park empties standard output (ADR-output-buffering-v1 D3.1).
        crate::io::out_point();
        let mut count = super::FINISHED.lock().unwrap_or_else(|e| e.into_inner());
        match limit {
            None => {
                while *count <= since {
                    count = super::BELL.wait(count).unwrap_or_else(|e| e.into_inner());
                }
                true
            }
            Some(limit) => {
                let until = std::time::Instant::now() + limit;
                while *count <= since {
                    let left = until.saturating_duration_since(std::time::Instant::now());
                    if left.is_zero() {
                        return false;
                    }
                    let (held, timed_out) = super::BELL
                        .wait_timeout(count, left)
                        .unwrap_or_else(|e| e.into_inner());
                    count = held;
                    if timed_out.timed_out() && *count <= since {
                        return false;
                    }
                }
                true
            }
        }
    }

    /// **Wait for the I/O to move**, and nothing else. The executor's park hook.
    ///
    /// `since` is what [`generation`] answered before the poll that found
    /// nothing to do. `false` means there is nothing outstanding to wait for,
    /// which tells the executor that waiting would be waiting forever - and a
    /// hang is the worst way to report a defect (§6 step 1).
    pub fn park(since: i64) -> bool {
        park_for(since, None)
    }

    /// The same, giving up after `limit` if one is given.
    ///
    /// **The drain at the end of a program is what wants a bound**
    /// ([ADR-297](../../../../docs/specification/adr/adr-297.md) D6): the
    /// executor waits for the tasks nobody joined, and a task that never
    /// finishes must not become a program that never exits.
    ///
    /// **Honest limit, and it is D5's own.** The timer here is checked *between*
    /// parks rather than driven independently, because a single-threaded
    /// executor has no second thread to drive one from — so a park already
    /// entered runs to its own end. On the fallback that end is bounded, because
    /// the wait takes the remaining time; on the completion path it is the
    /// kernel posting the completion for work it has already accepted. What D5
    /// names as the thing a deadline cannot cover — FFI that blocks the thread
    /// rather than pausing — is unchanged by this.
    pub fn park_for(since: i64, limit: Option<std::time::Duration>) -> bool {
        // A thread about to park empties standard output (ADR-output-buffering-v1 D3.1).
        crate::io::out_point();
        let runtime = handle();
        match runtime.files() {
            #[cfg(all(target_os = "linux", feature = "async-io"))]
            // **A worker operation is something to wait for here too**
            // ([ADR-121](../../../docs/specification/adr/adr-121.md) D1): the
            // bell is armed on the ring, so a worker's reply posts a completion
            // and the park returns. What the ring cannot know is that there is
            // one coming, because D2 keeps the bell out of its job count - so
            // the worker count is read here and handed down.
            Files::Completion => runtime.park_in_ring(since, limit),
            #[cfg(not(all(target_os = "linux", feature = "async-io")))]
            Files::Completion => unreachable!("no completion queue off Linux"),
            Files::Blocking => {
                let mut count = super::FINISHED.lock().unwrap_or_else(|e| e.into_inner());
                // **The count is read before `pending()`, and that ordering is
                // the correctness** — the same sentence `exec::block_on` writes
                // above its own read, one layer down, and the layer where it
                // was missing.
                //
                // An operation answered *between* the caller's poll and this
                // call has already left `pending`, so asking *"is anything
                // outstanding?"* first answers **no** about a reply that is
                // sitting in a channel nobody has looked at since. The caller
                // then hears *nothing can move* and either spins out its
                // `cleanup-deadline` (`block_on`'s drain: *1 background task(s)
                // did not finish*) or panics about a waker nobody arranged —
                // both about a task whose answer had already arrived.
                //
                // Measured before this: `a_future_fed_from_a_worker_finishes_under_block_on`
                // went red about two runs in five of its binary.
                if *count > since {
                    return true;
                }
                if runtime.pending() == 0 {
                    return false;
                }
                match limit {
                    None => {
                        while *count <= since {
                            count = super::BELL.wait(count).unwrap_or_else(|e| e.into_inner());
                        }
                        true
                    }
                    Some(limit) => {
                        let until = std::time::Instant::now() + limit;
                        while *count <= since {
                            let left = until.saturating_duration_since(std::time::Instant::now());
                            if left.is_zero() {
                                return false;
                            }
                            let (held, timed_out) = super::BELL
                                .wait_timeout(count, left)
                                .unwrap_or_else(|e| e.into_inner());
                            count = held;
                            if timed_out.timed_out() && *count <= since {
                                return false;
                            }
                        }
                        true
                    }
                }
            }
        }
    }

    /// Wait until a socket can be read or written without blocking.
    ///
    /// D3's other half: a socket is *not* a file. `epoll` answers a socket
    /// exactly and answers a file uselessly, which is why the two halves have
    /// different mechanisms behind this one surface. `Ok(false)` is the
    /// timeout expiring, which a deadline has to be able to tell from a
    /// failure.
    ///
    /// The wait happens on an I/O worker, which is already running - so
    /// waiting costs a message rather than a thread.
    #[cfg(feature = "async-io")]
    pub fn wait(
        socket: &impl std::os::fd::AsFd,
        interest: Interest,
        timeout: Option<std::time::Duration>,
    ) -> Result<bool> {
        off_the_io_thread();
        super::readiness::arm(socket, interest, timeout).blocking()
    }

    /// **The same wait, as something that can be awaited**
    /// ([ADR-121](../../../docs/specification/adr/adr-121.md) D4).
    ///
    /// This is what the record is for. The wait is a **registration** on the
    /// process's one poller, armed here on the calling thread
    /// ([ADR-303](../../../docs/specification/adr/adr-303.md) D8); no worker
    /// holds it. The poller's thread answers, and rings the bell that - since
    /// ADR-121 D1 - *both* parks hear (ADR-303 D11), so a `Pending` from here is
    /// one the executor can sleep on whichever mechanism the process got. The
    /// registration counts as outstanding until it is answered or dropped
    /// (ADR-303 D10).
    ///
    /// The slot keeps the poll's waker, for an executor that honours one; the
    /// bell is what reaches this one, for the reason [`Reading`] gives at
    /// length: the executor is the only thing on this thread that parks, and it
    /// parks in the I/O.
    ///
    /// The descriptor the poller holds is a **duplicate** of this one
    /// ([`super::readiness`] says why), so it stays open for exactly as long as
    /// it is registered, whatever the caller does with its own; and a `Waiting`
    /// dropped before its answer deletes the registration and closes the
    /// duplicate (ADR-303 D12).
    #[cfg(feature = "async-io")]
    pub fn waiting(
        socket: &impl std::os::fd::AsFd,
        interest: Interest,
        timeout: Option<std::time::Duration>,
    ) -> Waiting {
        off_the_io_thread();
        super::readiness::arm(socket, interest, timeout)
    }

    /// **All of standard input, as a future**
    /// ([ADR-121](../../../docs/specification/adr/adr-121.md) D4).
    ///
    /// The read itself is the blocking one standard input always had, moved onto
    /// an I/O worker: D4 asks for *no second read shape and no ring path for a
    /// stream that has no size to `stat`*. What is new is not the read but the
    /// **park**. A worker's reply wakes the executor on either mechanism now, so
    /// the thread the program runs on is given up here instead of held.
    pub fn stdin_whole() -> Replied<Vec<u8>> {
        off_the_io_thread();
        let runtime = handle();
        let (reply, answer) = std::sync::mpsc::channel();
        let queued = runtime.workers.send(worker::Op::Stdin { reply });
        Replied {
            answer: match queued {
                true => Ok(answer),
                false => Err(Error::other("the runtime has already been drained")),
            },
        }
    }

    /// **Blocking work on a thread of its own, as a future**
    /// ([ADR-243](../../../docs/specification/adr/adr-243.md) D3): what
    /// `process::run` waits on. The park is [`stdin_whole`]'s, and the thread
    /// is not an I/O worker's, so a child that runs for a minute holds up no
    /// read.
    pub fn beside<T: Send + 'static>(
        work: impl FnOnce() -> Result<T> + Send + 'static,
    ) -> Replied<T> {
        off_the_io_thread();
        let runtime = handle();
        Replied {
            answer: runtime
                .workers
                .beside(work)
                .ok_or_else(|| Error::other("no thread could be started for the wait")),
        }
    }

    /// **The next chunk of standard input, as something that can be awaited**
    /// ([ADR-172](../../../docs/specification/adr/adr-172.md) D4).
    ///
    /// The same shape as [`stdin_whole`] with a size on it: a stream a program
    /// walks a line at a time is read a buffer at a time, and the line endings
    /// are found by the caller. The read goes into `into` at `at`, a buffer
    /// the caller reuses: it comes back with the answer, its length as it was
    /// or grown to `at + want`, and only what it grew by was zeroed (#4143).
    pub fn stdin_at(into: Vec<u8>, at: usize, want: usize) -> Replied<(Vec<u8>, usize)> {
        off_the_io_thread();
        let runtime = handle();
        let (reply, answer) = std::sync::mpsc::channel();
        let queued = runtime.workers.send(worker::Op::StdinAt {
            into,
            at,
            want,
            reply,
        });
        Replied {
            answer: match queued {
                true => Ok(answer),
                false => Err(Error::other("the runtime has already been drained")),
            },
        }
    }

    /// **The next chunk of standard input, read into `into`**, as something
    /// that can be awaited (ADR-stream-buffers-v1 D1, D5): [`stdin_at`]
    /// with the buffer the caller reuses and a reply channel it keeps, so a
    /// read allocates neither. The answer is the buffer, grown by what came,
    /// and how many bytes that was; zero is the end of the stream.
    pub fn stdin_into<'a>(
        into: Vec<u8>,
        want: usize,
        reply: &std::sync::mpsc::SyncSender<(Vec<u8>, Result<usize>)>,
        answer: &'a std::sync::mpsc::Receiver<(Vec<u8>, Result<usize>)>,
    ) -> Answered<'a> {
        off_the_io_thread();
        let runtime = handle();
        let queued = runtime.workers.send(worker::Op::StdinInto {
            into,
            want,
            reply: reply.clone(),
        });
        Answered {
            answer: queued.then_some(answer),
        }
    }

    /// What [`stdin_into`] hands back: a reply on a channel the caller keeps.
    pub struct Answered<'a> {
        /// The channel, or nothing where the runtime was already drained.
        answer: Option<&'a std::sync::mpsc::Receiver<(Vec<u8>, Result<usize>)>>,
    }

    impl std::future::Future for Answered<'_> {
        type Output = (Vec<u8>, Result<usize>);

        fn poll(
            self: std::pin::Pin<&mut Self>,
            context: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Self::Output> {
            use std::task::Poll;

            let _ = context;
            let Some(answer) = self.answer else {
                return Poll::Ready((
                    Vec::new(),
                    Err(Error::other("the runtime has already been drained")),
                ));
            };
            match answer.try_recv() {
                Ok(done) => Poll::Ready(done),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    crate::rt::timer::untold();
                    Poll::Pending
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => Poll::Ready((
                    Vec::new(),
                    Err(Error::other("the runtime's I/O worker went away")),
                )),
            }
        }
    }

    /// What [`waiting`] hands back.
    ///
    /// **A registration and not a worker's reply since 0.0.165**
    /// ([`super::readiness`]): a readiness wait used to occupy an I/O worker
    /// for its whole duration, and `io-workers` is `1` by default — so a wait
    /// that had not answered blocked every other wait in the process.
    #[cfg(feature = "async-io")]
    pub type Waiting = super::readiness::Armed;

    /// **A worker's reply, as something that can be awaited**
    /// ([ADR-121](../../../docs/specification/adr/adr-121.md) D4).
    ///
    /// One shape for every worker operation, because they differ only in what
    /// comes back: the reply is a channel, the poll is a `try_recv`, and the
    /// wake is the bell the worker rings when it is done.
    pub struct Replied<T> {
        /// The reply channel, or the reason there is none - a runtime already
        /// drained, which is an answer and not a wait.
        answer: Result<std::sync::mpsc::Receiver<Result<T>>>,
    }

    impl<T> std::future::Future for Replied<T> {
        type Output = Result<T>;

        fn poll(
            self: std::pin::Pin<&mut Self>,
            context: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Self::Output> {
            use std::task::Poll;

            let _ = context;
            let answer = match self.get_mut().answer.as_mut() {
                Ok(answer) => answer,
                // The `Err` is taken by value on the first poll and the channel
                // that is not there cannot be polled again - a second poll of a
                // finished future is the caller's mistake either way, and this
                // is the message it gets rather than a hang.
                Err(e) => return Poll::Ready(Err(Error::other(e.to_string()))),
            };
            match answer.try_recv() {
                Ok(done) => Poll::Ready(done),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    crate::rt::timer::untold();
                    Poll::Pending
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    Poll::Ready(Err(Error::other("the runtime's I/O worker went away")))
                }
            }
        }
    }
}
