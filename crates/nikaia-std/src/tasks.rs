//! The one place a Nikaia program runs two things at once.
//!
//! The emitter names what is in this module and nothing else, so which vehicle
//! carries a task is this file's decision rather than a shape baked into
//! every generated program (ADR-292).
//!
//! **Two things a program can ask for, and they are different questions:**
//!
//! * [`TaskHandle`] is an `async(detached)` task - one piece of work the executor owns, joined
//!   later or not at all ([ADR-055](../../../docs/specification/adr/adr-055.md)
//!   D5).
//! * `race2`..`race8` are a `select { … }` block - every branch in flight,
//!   and the **first** to finish is the one that is kept
//!   ([ADR-292](../../../docs/specification/adr/adr-292.md) D12). The pair D4
//!   names, one module apart from nothing.
//!
//! Both take **futures**, because a branch **is** one: an `async` block that
//! borrows what is around it and is started once, where a closure would add a
//! call and take nothing away. *Not* because the language below has no `async`
//! closure - it has one, measured
//! ([ADR-277](../../../docs/specification/adr/adr-277.md) D13), and this line
//! used to say otherwise. What ran on the pool
//! instead — `both`, the closure pair ADR-292 D6 chose for a group the
//! *compiler* put together — went with the automatic grouping itself
//! (ADR-292 D1).

// This file is `std::task` through a `#[path]`, so its submodules name
// their files.
#[path = "task/gate.rs"]
pub(crate) mod gate;
#[path = "task/group.rs"]
mod group;
pub(crate) use group::crashes;
#[path = "task/moved.rs"]
mod moved;

/// **The strategy's half, written in Nikaia** (`task.nika`, ADR-async-v7 D18,
/// D51): `Load`, `Decision`, `Admission` and `std`'s `Adaptive`, lowered to
/// `task.rs` and included here; this file counts and reads the clock for it
/// (ADR-platform-layer-v1). In a module of its own so that only it lifts the
/// crate's `deny(unsafe_code)` for the emitter's `proven` calls, as
/// `supervisor`'s does; `Adaptive::new` has no `Default` in the lowered text,
/// `Adaptive()` is how Nikaia makes one.
#[allow(unsafe_code, clippy::new_without_default, clippy::needless_borrow)]
mod lowered {
    #[allow(unused_imports)]
    use crate::block::names::CopyOwned;
    #[allow(unused_imports)]
    use crate::time::{DurationExt, DurationIn};
    include!("task.rs");

    /// What the emitted guard of a group's stepper tasks reads of a
    /// `task::Steps` (ADR-steps-v1 D1, D8, `super::OnSteps`).
    impl Steps {
        /// The platform stepper the tasks start on.
        #[doc(hidden)]
        pub fn on_stepper(&self) -> &crate::rt::exec::Stepper {
            &self.raw
        }

        /// The game clock moved straight to the next sleeper's time, where
        /// one waits (the group-end rule, `task.nika`).
        #[doc(hidden)]
        pub fn on_next_sleeper(&self) -> bool {
            self.to_next_sleeper()
        }
    }
}
pub use lowered::{Adaptive, Admission, Decision, Load, StepClock, Steps};

/// **The platform half of `task::Steps`** (ADR-steps-v1 D9): the stepper's
/// tasks and one tick of them, and what a tick reports.
pub use crate::rt::exec::{Stepper, TickReport};

pub use gate::{
    Gate, Line, OnLine, Placed, Pollable, SettledOn, Waiting, admission_first, admitted,
    admitted_sent, asked, limit,
};
pub use group::{
    ChildHandle, Deferred, Ended, Here, Polled, Read, Receiver, Rest, Rests, Settles, settled_after,
};
use group::{Group, ended, ran};
pub use moved::{Moved, moved};

/// **What a `spawn` hands back** (Part I 8.2,
/// [ADR-055](../../../docs/specification/adr/adr-055.md) D5).
///
/// ```nika
/// let handle = spawn fn { process(path) }
/// let result = handle.join()
/// ```
///
/// `.join()` is where two tasks meet again, and it is an `.await`: the task
/// fills a slot and wakes whoever is waiting on it, so joining gives the thread
/// up rather than holding it. That is what makes Part II 11.2's *"uniform API"*
/// true - the same two lines mean the same thing at either setting of
/// `user-pool`, and the only difference is how many threads the executor
/// has.
///
/// **A task nobody joins still runs** (D5), which Part I 8.2's own example
/// needs: the executor owns the task, so dropping the handle drops the handle
/// and not the work.
pub struct TaskHandle<T> {
    slot: crate::rt::exec::Uncounted<std::sync::Arc<crate::rt::exec::Slot<T>>>,
    asked: crate::rt::exec::Uncounted<std::sync::Arc<Cancelled>>,
}

/// What a struct that holds one prints for `Debug` (#2238).
impl<T> std::fmt::Debug for TaskHandle<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TaskHandle")
    }
}

/// **The request a [`TaskHandle::cancel`] makes**
/// ([ADR-292](../../../docs/specification/adr/adr-292.md) D14).
///
/// A flag and the waker of whoever is running the task, which is what makes the
/// request *prompt* rather than eventual: without the waker a task parked on
/// I/O would sit in the queue until that I/O answered, and only then notice it
/// had been cancelled.
struct Cancelled {
    asked: std::sync::atomic::AtomicBool,
    waking: crate::rt::sync::Mutex<Option<std::task::Waker>>,
}

impl Cancelled {
    fn nobody_asked() -> crate::rt::exec::Uncounted<std::sync::Arc<Cancelled>> {
        crate::rt::exec::Uncounted::new(std::sync::Arc::new(Cancelled {
            asked: std::sync::atomic::AtomicBool::new(false),
            waking: crate::rt::sync::Mutex::new(None),
        }))
    }
}

/// A task's body, wrapped in what makes it cancellable.
///
/// **The body is held in an `Option` so that it can be dropped early**, and
/// dropping it is the whole of D2: a future dropped at its suspension point
/// tears its values down, a `cleanup` that pauses is adopted by the runtime and
/// bounded by the `cleanup-deadline`
/// ([ADR-297](../../../docs/specification/adr/adr-297.md) D5), and nobody waits
/// for any of it.
struct Cancellable<F, T, Q: crate::cleanup::Queue> {
    body: Option<std::pin::Pin<Box<F>>>,
    slot: crate::rt::exec::Uncounted<std::sync::Arc<crate::rt::exec::Slot<T>>>,
    asked: crate::rt::exec::Uncounted<std::sync::Arc<Cancelled>>,
    /// **The cleanups this task parked**
    /// ([ADR-297](../../../docs/specification/adr/adr-297.md) D1): swapped in
    /// while it is polled, so that what it parks and what it settles are its
    /// own, and handed to the runtime as orphans when it is over.
    queues: Q,
    /// **The task's memory block**
    /// ([ADR-327](../../../docs/specification/adr/adr-327.md) D5, D12): in
    /// place while the body is polled or dropped, handed back whole with the
    /// task.
    block: crate::block::Block,
}

impl<F: std::future::Future<Output = T>, T, Q: crate::cleanup::Queue + Unpin> std::future::Future
    for Cancellable<F, T, Q>
{
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<()> {
        let me = self.get_mut();
        me.queues.swap();
        let polled = me.step(context);
        me.queues.swap();
        // **What is still parked when the task is over is nobody's to settle**:
        // a cancelled task's values, and one that died after the last settle
        // point. The runtime finishes them before the program ends (ADR-297
        // D5).
        if polled.is_ready() {
            me.queues.orphan();
        }
        polled
    }
}

/// **A task dropped before it was over** - the runtime abandoning it at the
/// deadline, or a queue that goes with its thread - tears its values down in
/// its own queues too, so what they park is an orphan like a cancelled task's
/// and not a stranger's to settle (ADR-297 D5).
impl<F, T, Q: crate::cleanup::Queue> Drop for Cancellable<F, T, Q> {
    fn drop(&mut self) {
        if self.body.is_some() {
            self.queues.swap();
            let _block = crate::block::enter(&self.block);
            drop_body(&mut self.body);
            self.queues.swap();
        }
        self.queues.orphan();
    }
}

/// **Drop the body against the task, its box against nobody** (ADR-327
/// D9): what the body holds was counted against this task and is freed
/// against it, but the box was built outside every block (`start`), so
/// its free is given back, or the task would end with less on its
/// account than its value holds and its joiner take too little.
///
/// It is given the body alone, not the task: the task's block is in place,
/// read through a pointer, and a `&mut` to the whole task would end that
/// pointer's right to it (Miri, both aliasing models).
fn drop_body<F>(body: &mut Option<std::pin::Pin<Box<F>>>) {
    let size = body.as_deref().map_or(0, std::mem::size_of_val);
    if body.take().is_some() {
        crate::block::count(isize::try_from(size).unwrap_or(isize::MAX));
    }
}

impl<F: std::future::Future<Output = T>, T, Q: crate::cleanup::Queue> Cancellable<F, T, Q> {
    /// One poll of the body, with the task's own queues in place.
    fn step(&mut self, context: &mut std::task::Context<'_>) -> std::task::Poll<()> {
        // What the body allocates in its block, and what it drops, reach the
        // task's own block, ended or not (ADR-327 D5).
        let _block = crate::block::enter(&self.block);
        if self.asked.asked.load(std::sync::atomic::Ordering::Acquire) {
            // **The teardown is the drop**, and it happens here rather than in
            // `cancel` because this is the task's own thread and its pause
            // point. What it printed, its cleanups too, goes out before it
            // ends (ADR-output-buffering-v1 D3.6).
            drop_body(&mut self.body);
            crate::io::out_point();
            return std::task::Poll::Ready(());
        }
        let Some(body) = self.body.as_mut() else {
            return std::task::Poll::Ready(());
        };
        // **A panic ends this task and nothing else**
        // ([ADR-net-serve-v1](../../../docs/specification/adr/adr-net-serve-v1.md) D12), at both
        // settings: caught at the task's edge, after the hook has said where it
        // happened. The body is dropped, so its values are torn down and its
        // cleanups run as a cancelled task's do, and whoever joins it is told.
        let polled = {
            let _inside = InATask::enter();
            crate::rt::caught(|| body.as_mut().poll(context))
        };
        let polled = match polled {
            Ok(polled) => polled,
            Err(payload) => {
                drop_body(&mut self.body);
                crate::io::out_point();
                self.slot.fail(Crashed::of(payload));
                return std::task::Poll::Ready(());
            }
        };
        match polled {
            std::task::Poll::Ready(value) => {
                drop_body(&mut self.body);
                // **What the task still holds outside its block is its
                // value's** (ADR-327 D9): it leaves the task's account here,
                // with the block in place, and the joiner takes it.
                let size = crate::block::leftover();
                // **What it printed goes out before its result is published**
                // (ADR-output-buffering-v1 D3.6): whoever joins it prints after.
                crate::io::out_point();
                self.slot.fill_sized(value, size);
                std::task::Poll::Ready(())
            }
            std::task::Poll::Pending => {
                *self.asked.waking.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(context.waker().clone());
                std::task::Poll::Pending
            }
        }
    }
}

/// **What `join` throws for a task that panicked**
/// ([ADR-328](../../../docs/specification/adr/adr-328.md) D8): the crash
/// happened in another task, so the joiner's own state is whole and the crash
/// is an error it may catch, as any other is.
///
/// `message` is what the panic said; `site` is where, as the hook named it
/// (`src/main.nika:4`), or empty where no `.nika` line is known.
///
/// A program may build one (`task::Crashed { message: "a", site: "b" }`,
/// #3417), so its text is `block::Text`, as a program's own text is, and the
/// runtime's fields below are public but hidden: the contract declares them
/// non-`pub` with their defaults, which the literal is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crashed {
    pub message: crate::block::Text,
    pub site: crate::block::Text,
    /// The task did not panic, its block was full (ADR-327 D13): a channel
    /// that names `task::OverBudget` takes it as that.
    #[doc(hidden)]
    pub over_budget: bool,
    /// The task did not panic: it waited for a pending value another task
    /// waited for first, which received that value's failure (ADR-async-v7
    /// D8), so it was cancelled. Not a failure (D22): no group records it,
    /// no fallback takes it.
    #[doc(hidden)]
    pub cancelled: bool,
    /// **Why the waiter was cancelled** (ADR-async-v7 D41): the pending value
    /// it waited for failed. On a cancelled waiter's crash, what its unwind
    /// carried; on the crash its reader receives, what that reader throws as
    /// [`Abandoned`].
    #[doc(hidden)]
    pub abandoned: Option<Box<Abandoned>>,
}

impl Crashed {
    /// **The crash a caught unwind is**: what the panic said and where, or a
    /// full block, which unwound past the hook and has no site.
    pub(crate) fn of(payload: Box<dyn std::any::Any + Send>) -> Crashed {
        let site = SITE.with(|held| std::mem::take(&mut *held.borrow_mut()));
        let payload = match payload.downcast::<group::WaitCancelled>() {
            Ok(waited) => {
                return Crashed {
                    message: "the task was cancelled: a pending value it waited for failed, and an earlier mention received the failure".into(),
                    site: crate::block::Text::default(),
                    over_budget: false,
                    cancelled: true,
                    abandoned: Some(waited.0),
                };
            }
            Err(payload) => payload,
        };
        match payload.is::<task_block::OverBudget>() {
            true => Crashed {
                message: OverBudget.to_string().into(),
                site: crate::block::Text::default(),
                over_budget: true,
                cancelled: false,
                abandoned: None,
            },
            false => Crashed {
                message: panic_message(payload.as_ref()).into(),
                site: site.into(),
                over_budget: false,
                cancelled: false,
                abandoned: None,
            },
        }
    }

    /// **What the reader of a waiter that was cancelled is handed**
    /// (ADR-async-v7 D41): no crash, the failure of what it waited for, which
    /// a channel naming `task::Abandoned` takes as that.
    pub(crate) fn abandoned(why: Box<Abandoned>) -> Crashed {
        Crashed {
            message: why.to_string().into(),
            site: crate::block::Text::default(),
            over_budget: false,
            cancelled: false,
            abandoned: Some(why),
        }
    }

    /// **A cancelled waiter's crash, unwound again** where a fallback's body
    /// caught it (ADR-async-v7 D8, D36): it is no failure of that body.
    pub(crate) fn wait_again(self) -> ! {
        let why = self
            .abandoned
            .unwrap_or_else(|| Box::new(Abandoned::unknown()));
        std::panic::resume_unwind(Box::new(group::WaitCancelled(why)))
    }

    /// **The failure a reader of this crash throws instead** (ADR-async-v7
    /// D41): the waiter did not crash, what it waited for failed.
    pub fn abandoned_by(&self) -> Option<&Abandoned> {
        match self.cancelled {
            true => None,
            false => self.abandoned.as_deref(),
        }
    }

    /// A crash that says only `message`, nowhere in the program.
    pub(crate) fn said(message: &str) -> Crashed {
        Crashed {
            message: message.into(),
            site: crate::block::Text::default(),
            over_budget: false,
            cancelled: false,
            abandoned: None,
        }
    }

    /// **Whether the task ran over its memory budget** rather than panicked
    /// (ADR-327 D13): what a channel naming `task::OverBudget` routes by.
    pub fn over_budget(&self) -> bool {
        self.over_budget
    }
}

/// **What a task that ran over its memory budget hands its joiner**
/// (ADR-327 D13, ADR-async-v7 D19): its block was full. The task's cleanups ran, the panic
/// hook did not, and in a group it fails only its own task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverBudget;

impl std::fmt::Display for OverBudget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the task is over its memory budget")
    }
}

impl std::error::Error for OverBudget {}

impl OverBudget {
    /// What went wrong, in words: `Error`'s `message` (Part I 7.1), which is
    /// what the failure prints as. A block's text (#490), the `String` of a
    /// program.
    pub fn message(&self) -> crate::block::Text {
        crate::block::Text::from(self.to_string())
    }
}

impl From<Crashed> for OverBudget {
    /// Only a crash that is a full block reaches a channel of this alone.
    fn from(crash: Crashed) -> OverBudget {
        match crash.over_budget {
            true => OverBudget,
            false => std::panic::resume_unwind(Box::new(crash.message)),
        }
    }
}

/// The same, for a channel that holds it in its envelope (ADR-280 D13).
/// **What a task's fallback is handed** (ADR-327 D13): a crash because the
/// task's block was full is handed as `OverBudget`, everything else as it came.
pub fn handed(error: Box<dyn std::error::Error>) -> Box<dyn std::error::Error> {
    match error.downcast::<Crashed>() {
        Ok(crash) if crash.over_budget => Box::new(OverBudget),
        Ok(crash) => match crash.abandoned_by() {
            Some(why) => Box::new(why.clone()),
            None => crash,
        },
        Err(error) => error,
    }
}

impl From<Crashed> for crate::error::Thrown<OverBudget> {
    fn from(crash: Crashed) -> crate::error::Thrown<OverBudget> {
        crate::error::Thrown::from(OverBudget::from(crash))
    }
}

impl std::fmt::Display for Crashed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(why) = self.abandoned_by() {
            return why.fmt(f);
        }
        match self.site.is_empty() {
            true => write!(f, "the task crashed: {}", self.message),
            false => write!(f, "the task crashed at {}: {}", self.site, self.message),
        }
    }
}

impl std::error::Error for Crashed {}

impl Crashed {
    /// What went wrong, in words: `Error`'s `message` (Part I 7.1), which is
    /// what the failure prints as. A block's text (#490), the `String` of a
    /// program.
    pub fn message(&self) -> crate::block::Text {
        crate::block::Text::from(self.to_string())
    }
}

thread_local! {
    /// **Where the last panic on this thread happened**, as the hook named it:
    /// the catch at the task's edge has the payload and not the location.
    static SITE: crate::rt::Kept<std::cell::RefCell<String>> =
        const { crate::rt::kept(std::cell::RefCell::new(String::new())) };
}

/// The hook's half of [`Crashed::site`]: where a task's panic happened.
pub(crate) fn panicked_at(site: String) {
    SITE.with(|held| *held.borrow_mut() = site);
}

/// What a panic said, in the two shapes a payload comes in.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "it panicked".to_string())
}

thread_local! {
    /// How many task bodies this thread is polling right now: the panic hook
    /// asks it, to say a task stopped rather than the program.
    static IN_A_TASK: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// **How many workers parallel work uses** (`task::cores()`,
/// [ADR-372](../../../docs/specification/adr/adr-372.md) D1): at
/// a `user-pool` above 1 the size of the pool that runs user code
/// (`user-pool`, `0` the threads the process may run on), at `no` one. At
/// least one, and asked without starting the runtime.
pub fn cores() -> i64 {
    i64::try_from(crate::rt::user_cores()).unwrap_or(i64::MAX)
}

/// **Give the thread up once** (`task::yield()`, Part II 11.1): a suspension
/// point with no I/O and no time behind it. The calling task goes behind the
/// tasks that are ready and goes on when it is polled again; nothing says which
/// task runs in between. `yield` is Rust's reserved word, so the name is raw,
/// which is how the emitter writes every such name (`escaped`, ADR-298 D9).
pub async fn r#yield() {
    Yield::once().await
}

/// The future behind [`r#yield`]: pending once, and it wakes itself, so the
/// executor queues the task again behind those already ready.
pub struct Yield(bool);

impl Yield {
    pub fn once() -> Yield {
        Yield(false)
    }
}

impl std::future::Future for Yield {
    type Output = ();

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<()> {
        if self.0 {
            return std::task::Poll::Ready(());
        }
        self.0 = true;
        // In a stepper's task the turn ends with this tick, and the stepper
        // queues the task for the next one (ADR-steps-v1 D4).
        if crate::rt::exec::yielded_to_next_tick() {
            return std::task::Poll::Pending;
        }
        // Wake at once: this is not a wait, it is a place to be interrupted.
        context.waker().wake_by_ref();
        std::task::Poll::Pending
    }
}

/// **Whether the code running on this thread is a task's** rather than
/// `main`'s ([ADR-net-serve-v1](../../../docs/specification/adr/adr-net-serve-v1.md) D12): a panic
/// there ends the task, and the program goes on.
pub fn in_a_task() -> bool {
    IN_A_TASK.with(|depth| depth.get() > 0)
}

/// One poll of a task's body, counted for [`in_a_task`] while it lasts.
struct InATask;

impl InATask {
    fn enter() -> InATask {
        IN_A_TASK.with(|depth| depth.set(depth.get() + 1));
        InATask
    }
}

impl Drop for InATask {
    fn drop(&mut self) {
        IN_A_TASK.with(|depth| depth.set(depth.get() - 1));
    }
}

impl<T: 'static> TaskHandle<T> {
    /// Start `body` as a task, and hand back the handle to its value.
    ///
    /// **The captures have already moved**, because the emitter writes the body
    /// as an `async move` block - which is Part I 8.3's implicit move and Rust's
    /// `move` meeting at the same place, with `NK2101` in front of it for the
    /// data the parent still wanted.
    pub fn start(body: impl std::future::Future<Output = T> + 'static) -> TaskHandle<T> {
        // **The runtime's bookkeeping is no task's** (ADR-327 D9): the slot,
        // the body's box and its place in the queue are built outside every
        // block, so a task that starts others keeps no weight of theirs.
        let _outside = crate::block::outside();
        let slot = crate::rt::exec::Slot::empty();
        let asked = Cancelled::nobody_asked();
        crate::rt::exec::start(Cancellable {
            body: Some(Box::pin(group::viewed(body))),
            slot: slot.clone(),
            asked: asked.clone(),
            queues: crate::cleanup::Queues::default(),
            block: crate::block::for_a_task(),
        });
        TaskHandle { slot, asked }
    }
}

impl<T> TaskHandle<T> {
    /// Whether the task has ended, without taking the handle: what a
    /// supervisor asks of every child at once (ADR-328).
    pub(crate) fn poll_ended(
        &self,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<T, Crashed>> {
        self.slot.take(context)
    }

    /// **Stop the task** ([ADR-292](../../../docs/specification/adr/adr-292.md)
    /// D3), with exactly the semantics losing a `select` has.
    ///
    /// The task stops at its current pause point, its values are torn down, and
    /// a `cleanup` that pauses is adopted by the runtime and finished in the
    /// background. The caller does not wait for any of that, because it should
    /// not pay for it (D2).
    ///
    /// **It takes the handle**, the way `join` does, and that is what makes
    /// §4's open question — *can a cancelled task be observed to have been
    /// cancelled?* — one no program can ask: after this there is no handle to
    /// ask with. It also means a cancelled task is never joined, so nothing
    /// waits for a value that is not coming.
    pub fn cancel(self) {
        self.ask_to_stop();
    }

    /// The request [`cancel`](TaskHandle::cancel) makes, without taking the
    /// handle: a timed-out `join(within:, on_timeout: task::OnTimeout::Cancel)`
    /// makes it from a handle it only lends (ADR-async-v7 D17).
    fn ask_to_stop(&self) {
        self.asked
            .asked
            .store(true, std::sync::atomic::Ordering::Release);
        // **Wake it so that it notices now.** A task parked on I/O has a clear
        // alarm, and the executor polls what its alarm says is ready.
        let waking = self
            .asked
            .waking
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        if let Some(waker) = waking {
            waker.wake();
        }
        // And the thread that is not this one, at a `user-pool` above 1.
        crate::rt::ring_the_bell();
    }
}

impl<T: Send + 'static> TaskHandle<T> {
    /// The same, on the **pool**, where another thread may pick the task up
    /// ([ADR-055](../../../docs/specification/adr/adr-055.md) §6 step 1's `yes`
    /// half, [ADR-037](../../../docs/specification/adr/adr-037.md) D2).
    ///
    /// **Two functions and not one with a bound**, because the bound is the
    /// difference and it belongs to the build rather than to the language. The
    /// emitter writes this line at a `user-pool` above 1 and [`start`] at
    /// `no`, from one Nikaia `spawn` — so a program at the default is never
    /// asked for a `Send` its setting does not need, which is what keeps
    /// [ADR-312](../../../docs/specification/adr/adr-312.md) D9's plain count
    /// reachable from inside a task.
    ///
    /// [`start`]: TaskHandle::start
    pub fn start_on_pool(
        body: impl std::future::Future<Output = T> + Send + 'static,
    ) -> TaskHandle<T> {
        // **The runtime's bookkeeping is no task's** (ADR-327 D9): the slot,
        // the body's box and its place in the queue are built outside every
        // block, so a task that starts others keeps no weight of theirs.
        let _outside = crate::block::outside();
        let slot = crate::rt::exec::Slot::empty();
        let asked = Cancelled::nobody_asked();
        crate::rt::exec::start_on_pool(Cancellable {
            body: Some(Box::pin(group::viewed(body))),
            slot: slot.clone(),
            asked: asked.clone(),
            queues: crate::cleanup::SendQueues::default(),
            block: crate::block::for_a_task(),
        });
        TaskHandle { slot, asked }
    }

    /// **The same, on one worker of the pool to its end** (#2830): `make`
    /// builds the body there, so the body need not be `Send` - a body that
    /// holds a group is not, since a group stays on its thread (ADR-async-v7
    /// D20, ADR-328 D10). What the emitter writes for every task at `yes`;
    /// the bookkeeping is built here, outside every block, as in
    /// [`start_on_pool`](TaskHandle::start_on_pool).
    pub fn start_on_pool_pinned<F: std::future::Future<Output = T> + 'static>(
        make: impl FnOnce() -> F + Send + 'static,
    ) -> TaskHandle<T> {
        let _outside = crate::block::outside();
        let slot = crate::rt::exec::Slot::empty();
        let asked = Cancelled::nobody_asked();
        let (held, told) = (slot.clone(), asked.clone());
        let queues = crate::cleanup::SendQueues::default();
        let block = crate::block::for_a_task();
        crate::rt::exec::start_on_pool_pinned(move || Cancellable {
            body: Some(Box::pin(group::viewed(make()))),
            slot: held,
            asked: told,
            queues,
            block,
        });
        TaskHandle { slot, asked }
    }

    /// The task's value, once it has one. **A suspension point**, not a wait.
    /// A task that panicked has none, and this throws [`Crashed`] (ADR-328 D8).
    pub async fn join(self) -> Result<T, Crashed> {
        crate::rt::exec::Waiting::on(self.slot).await
    }
}

impl<T> TaskHandle<T> {
    /// **Nobody waits for this task** ([ADR-346](../../../docs/specification/adr/adr-346.md)
    /// D2): it runs on, and the handle is given up.
    pub fn detach(self) {}

    /// A `join` under a `catch` (ADR-async-v7 D22, #2808): a task that cannot
    /// fail holds nothing.
    pub fn handing(self) -> Self {
        self
    }

    /// A `join(within:)` under a `catch` (#2940): nothing held either.
    pub fn hand(&self) -> &Self {
        self
    }
}

/// **Who takes a handle's failure** ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md)
/// D22, D40, #2808): a task with a fallback holds its failure here until its
/// handle says. A `join` under a `catch` takes it ([`Hold::hand_over`]); a
/// plain `join`, `detach()` or a drop of the handle has the fallback run in
/// the task ([`Hold::fall_back`]). The first word counts.
#[derive(Clone, Default)]
pub struct Hold(std::sync::Arc<crate::rt::sync::Mutex<HoldState>>);

#[derive(Default)]
struct HoldState {
    handed: Option<bool>,
    /// The task read the word: it stands.
    taken: bool,
    waking: Option<std::task::Waker>,
}

impl Hold {
    pub fn new() -> Hold {
        Hold::default()
    }

    fn say(&self, handed: bool) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.handed.is_none() {
            state.handed = Some(handed);
            if let Some(waker) = state.waking.take() {
                waker.wake();
            }
        }
    }

    /// A `join` under a `catch`: the failure goes to it, the fallback does
    /// not run.
    pub fn hand_over(&self) {
        self.say(true)
    }

    /// A plain `join`, `detach()` or a drop: the fallback runs in the task.
    pub fn fall_back(&self) {
        self.say(false)
    }

    /// **A `join(within:)` that timed out and kept the task said nothing**
    /// (#2940): the handle lives on, and its next end has the word, unless
    /// the task read this one already.
    pub(crate) fn unsay(&self) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if !state.taken {
            state.handed = None;
        }
    }

    /// **The task's side**: waits for the handle's word, `true` where the
    /// failure is handed over.
    pub async fn hands_over(&self) -> bool {
        std::future::poll_fn(|cx| {
            let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
            match state.handed {
                Some(handed) => {
                    state.taken = true;
                    std::task::Poll::Ready(handed)
                }
                None => {
                    state.waking = Some(cx.waker().clone());
                    std::task::Poll::Pending
                }
            }
        })
        .await
    }
}

/// The handle's side of a [`Hold`]: dropped unsaid, the fallback runs.
struct Held(Hold);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.fall_back();
    }
}

/// **A task whose body can fail** ([ADR-346](../../../docs/specification/adr/adr-346.md)
/// D5): `join` hands on the body's error, in the channel of the function that
/// started it, beside [`Crashed`].
pub struct FailingTask<T, E> {
    handle: TaskHandle<Result<T, E>>,
    watch: Watch,
    hold: Option<Held>,
}

impl<T: 'static, E: 'static> FailingTask<T, E> {
    /// Start a body that hands back a `Result`; `report` is what its error
    /// says in the log if nobody waits for it (ADR-346 D6).
    pub fn start(
        body: impl std::future::Future<Output = Result<T, E>> + 'static,
        report: fn(&E) -> Report,
    ) -> Self {
        let watch = Watch::armed();
        let told = watch.clone_state();
        FailingTask {
            handle: TaskHandle::start(async move {
                let outcome = body.await;
                if let Err(error) = &outcome {
                    told.failed(report(error));
                }
                outcome
            }),
            watch,
            hold: None,
        }
    }
}

impl<T: Send + 'static, E: Send + 'static> FailingTask<T, E> {
    /// The same, on the pool.
    pub fn start_on_pool(
        body: impl std::future::Future<Output = Result<T, E>> + Send + 'static,
        report: fn(&E) -> Report,
    ) -> Self {
        let watch = Watch::armed();
        let told = watch.clone_state();
        FailingTask {
            handle: TaskHandle::start_on_pool(async move {
                let outcome = body.await;
                if let Err(error) = &outcome {
                    told.failed(report(error));
                }
                outcome
            }),
            watch,
            hold: None,
        }
    }
}

impl<T: Send + 'static, E: Send + 'static> FailingTask<T, E> {
    /// The same, on one worker of the pool to its end, as
    /// [`TaskHandle::start_on_pool_pinned`] (#2830).
    pub fn start_on_pool_pinned<F: std::future::Future<Output = Result<T, E>> + 'static>(
        make: impl FnOnce() -> F + Send + 'static,
        report: fn(&E) -> Report,
    ) -> Self {
        let watch = Watch::armed();
        let told = watch.clone_state();
        FailingTask {
            handle: TaskHandle::start_on_pool_pinned(move || async move {
                let outcome = make().await;
                if let Err(error) = &outcome {
                    told.failed(report(error));
                }
                outcome
            }),
            watch,
            hold: None,
        }
    }
}

impl<T, E> FailingTask<T, E> {
    /// Stop the task, as [`TaskHandle::cancel`].
    pub fn cancel(self) {
        self.watch.disarm();
        self.handle.cancel()
    }

    /// **Nobody waits for this task** (ADR-346 D6): its error goes to the log
    /// at `main`'s end. Dropping the handle - a bare `spawn` (D2) - is the same.
    pub fn detach(self) {}

    /// **The [`Hold`] of its fallback** (ADR-async-v7 D22, #2808).
    pub fn holding(mut self, hold: Hold) -> Self {
        self.hold = Some(Held(hold));
        self
    }

    /// **A `join` under a `catch`** (D22): the failure goes to it.
    pub fn handing(self) -> Self {
        if let Some(held) = &self.hold {
            held.0.hand_over();
        }
        self
    }

    /// **A `join(within:)` under a `catch`** (D22, #2940): it lends the
    /// handle, so it hands by reference.
    pub fn hand(&self) -> &Self {
        if let Some(held) = &self.hold {
            held.0.hand_over();
        }
        self
    }

    fn falls_back(&self) {
        if let Some(held) = &self.hold {
            held.0.fall_back();
        }
    }

    fn unsay(&self) {
        if let Some(held) = &self.hold {
            held.0.unsay();
        }
    }
}

impl<T: 'static, E: 'static + From<Crashed>> FailingTask<T, E> {
    /// The task's value, or its body's error, or [`Crashed`] in that channel.
    pub async fn join(self) -> Result<T, E> {
        self.watch.disarm();
        self.falls_back();
        match crate::rt::exec::Waiting::on(self.handle.slot).await {
            Ok(outcome) => outcome,
            Err(crashed) => Err(E::from(crashed)),
        }
    }
}

/// **What `join(within:)` throws when the time ran out**
/// ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D17, changing
/// ADR-346 D4): by default the task keeps running and the handle stays live;
/// with [`OnTimeout::Cancel`] the task was cancelled and its cleanups ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedOut;

impl std::fmt::Display for TimedOut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the task did not end in time")
    }
}

impl std::error::Error for TimedOut {}

impl TimedOut {
    /// What went wrong, in words: `Error`'s `message` (Part I 7.1), which is
    /// what the failure prints as. A block's text (#490), the `String` of a
    /// program.
    pub fn message(&self) -> crate::block::Text {
        crate::block::Text::from(self.to_string())
    }
}

/// **What a read of a waiter throws that was cancelled because a task it
/// waits for failed** ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md)
/// D41, D8): `let c = async g(a)` waits for `a`; `a` failed and an earlier
/// mention received that failure, so `c` did not run to its end. It is no
/// crash of `c`, and not `a`'s error again: it names `a`'s error, and carries
/// it as its cause ([`std::error::Error::source`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Abandoned {
    /// The waiter's binding, `c`; empty where the lowering named none.
    pub(crate) waiter: String,
    /// The binding it waited for, `a`; empty where the lowering named none.
    pub(crate) waits_for: String,
    /// What `a`'s failure said.
    pub(crate) cause: AbandonedCause,
    /// The read is of `a` itself, whose failure an earlier mention received
    /// (ADR-async-v7 D43), not of a waiter of it (D41).
    pub(crate) received_earlier: bool,
}

/// **The failure an [`Abandoned`] waiter waited for**, as its words: the error
/// itself went to the earlier mention (one error, one receiver, ADR-346 D1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbandonedCause(pub(crate) String);

impl std::fmt::Display for AbandonedCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for AbandonedCause {}

impl Abandoned {
    /// Why a waiter was cancelled: `waits_for` failed, saying `cause`.
    pub(crate) fn of(waits_for: &str, cause: String) -> Abandoned {
        Abandoned {
            waiter: String::new(),
            waits_for: waits_for.to_string(),
            cause: AbandonedCause(cause),
            received_earlier: false,
        }
    }

    /// **A read of `a` itself after an earlier mention received its failure**
    /// (ADR-async-v7 D43): it has no value to read.
    pub(crate) fn received_earlier(mut self) -> Abandoned {
        self.received_earlier = true;
        self
    }

    /// A waiter cancelled where nothing recorded what it waited for.
    pub(crate) fn unknown() -> Abandoned {
        Abandoned::of("", "the failure went to an earlier mention".to_string())
    }

    /// The same, naming the waiter whose read throws it.
    pub(crate) fn of_waiter(mut self, waiter: &str) -> Abandoned {
        if self.waiter.is_empty() {
            self.waiter = waiter.to_string();
        }
        self
    }

    /// What went wrong, in words: `Error`'s `message` (Part I 7.1), which is
    /// what the failure prints as. A block's text (#490), the `String` of a
    /// program.
    pub fn message(&self) -> crate::block::Text {
        crate::block::Text::from(self.to_string())
    }
}

impl std::fmt::Display for Abandoned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.received_earlier {
            match self.waits_for.is_empty() {
                true => f.write_str("the pending value has no value")?,
                false => write!(f, "`{}` has no value", self.waits_for)?,
            }
            return write!(
                f,
                ": it failed, and an earlier mention of it received the failure: {}",
                self.cause
            );
        }
        match self.waiter.is_empty() {
            true => f.write_str("the task did not run to its end")?,
            false => write!(f, "`{}` did not run to its end", self.waiter)?,
        }
        match self.waits_for.is_empty() {
            true => f.write_str(" because a task it waits for failed")?,
            false => write!(
                f,
                " because `{}`, a task it waits for, failed",
                self.waits_for
            )?,
        }
        write!(f, ": {}", self.cause)
    }
}

impl From<Crashed> for Abandoned {
    /// Only a crash that carries why reaches a channel of this alone.
    fn from(crash: Crashed) -> Abandoned {
        match crash.abandoned_by() {
            Some(why) => why.clone(),
            None => std::panic::resume_unwind(Box::new(crash.message)),
        }
    }
}

/// The same, for a channel that holds it in its envelope (ADR-280 D13).
impl From<Crashed> for crate::error::Thrown<Abandoned> {
    fn from(crash: Crashed) -> crate::error::Thrown<Abandoned> {
        crate::error::Thrown::from(Abandoned::from(crash))
    }
}

impl std::error::Error for Abandoned {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.cause)
    }
}

/// **The deadline of `async(within: d)`**
/// ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D16): `d`
/// counted from where the form starts. [`Deadline::bound`] runs a task's body
/// against it; when it runs out first the body is dropped at its pause, as
/// `h.cancel()` stops a task, and the task ends with [`TimedOut`], a failure
/// that meets the handlers as any other does (D22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline(std::time::Instant);

impl Deadline {
    /// `span` from now; one too far to count never runs out.
    pub fn after(span: std::time::Duration) -> Self {
        let now = std::time::Instant::now();
        Deadline(
            now.checked_add(span)
                .unwrap_or_else(|| now + std::time::Duration::from_secs(u32::MAX.into())),
        )
    }

    /// The body's outcome, or [`TimedOut`] in its channel once the deadline
    /// ran out before it ended.
    pub async fn bound<T, E: From<TimedOut>>(
        self,
        body: impl std::future::Future<Output = Result<T, E>>,
    ) -> Result<T, E> {
        use std::future::Future;
        let mut body = std::pin::pin!(body);
        let mut sleeping = std::pin::pin!(crate::time::sleep_until(self.0));
        std::future::poll_fn(|context| {
            if let std::task::Poll::Ready(outcome) = body.as_mut().poll(context) {
                return std::task::Poll::Ready(outcome);
            }
            if sleeping.as_mut().poll(context).is_ready() {
                return std::task::Poll::Ready(Err(E::from(TimedOut)));
            }
            std::task::Poll::Pending
        })
        .await
    }
}

/// **What a `join(within:)` does with the task when its time ran out**
/// ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D17):
/// `Keep`, the default, lets it run on and leaves the handle live; `Cancel`
/// cancels it as `cancel()` does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OnTimeout {
    #[default]
    Keep,
    Cancel,
}

/// The two ways `TaskHandle::join(within:)` fails; a channel holding both takes
/// it apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Late {
    Crashed(Crashed),
    TimedOut(TimedOut),
}

impl std::fmt::Display for Late {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Late::Crashed(e) => e.fmt(f),
            Late::TimedOut(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for Late {}

impl<T> TaskHandle<T> {
    /// Wait for the slot, at most `span`; on time-out, cancel the task where
    /// `on_timeout` says so (ADR-async-v7 D17). **It lends the handle**: on
    /// time-out with [`OnTimeout::Keep`] the handle stays live and is joined
    /// again, cancelled or detached; the checker asks for it there (`NK2109`).
    async fn within(
        &self,
        span: std::time::Duration,
        on_timeout: OnTimeout,
    ) -> Option<Result<T, Crashed>> {
        use std::future::Future;
        let mut waiting = std::pin::pin!(crate::rt::exec::Waiting::on(self.slot.clone()));
        let mut sleeping = std::pin::pin!(crate::time::sleep(span));
        let outcome = std::future::poll_fn(|context| {
            if let std::task::Poll::Ready(value) = waiting.as_mut().poll(context) {
                return std::task::Poll::Ready(Some(value));
            }
            if sleeping.as_mut().poll(context).is_ready() {
                return std::task::Poll::Ready(None);
            }
            std::task::Poll::Pending
        })
        .await;
        if outcome.is_none() && on_timeout == OnTimeout::Cancel {
            self.ask_to_stop();
        }
        outcome
    }

    /// **`join(within: d, on_timeout: o)`** (ADR-async-v7 D17): the value, or
    /// [`Crashed`], or [`TimedOut`] once `span` ran out - the task running on
    /// with [`OnTimeout::Keep`], cancelled with [`OnTimeout::Cancel`].
    pub async fn join_within(
        &self,
        span: std::time::Duration,
        on_timeout: OnTimeout,
    ) -> Result<T, Late> {
        match self.within(span, on_timeout).await {
            Some(Ok(value)) => Ok(value),
            Some(Err(crashed)) => Err(Late::Crashed(crashed)),
            None => Err(Late::TimedOut(TimedOut)),
        }
    }
}

impl<T: 'static, E: 'static + From<Crashed> + From<TimedOut>> FailingTask<T, E> {
    /// `join(within:)` of a task whose body can fail. **Nobody is waiting
    /// any more after a time-out that keeps the task**, so the watch stays
    /// armed there (ADR-346 D6): a handle detached after it still reports.
    pub async fn join_within(
        &self,
        span: std::time::Duration,
        on_timeout: OnTimeout,
    ) -> Result<T, E> {
        self.falls_back();
        match self.handle.within(span, on_timeout).await {
            Some(Ok(outcome)) => {
                self.watch.disarm();
                outcome
            }
            Some(Err(crashed)) => {
                self.watch.disarm();
                Err(E::from(crashed))
            }
            None => {
                if on_timeout == OnTimeout::Cancel {
                    self.watch.disarm();
                } else {
                    self.unsay();
                }
                Err(E::from(TimedOut))
            }
        }
    }
}

/// An error in the opaque channel on its way from a task on the pool to its
/// joiner. A `Box<dyn Error>` is not `Send`, so what crosses is what the
/// joiner can still act on: the message, and the code of an `Exit`.
#[derive(Debug)]
pub struct Carried {
    message: String,
    exit: Option<i32>,
    fatal: Option<i32>,
    /// The error itself, when its type is one of the program's that can
    /// cross threads ([`crossing`]): a typed `catch` at the join takes it.
    itself: Option<Box<dyn std::error::Error + Send>>,
    /// Where it was raised and the task boundaries it crossed, so that it is
    /// raised there again on this side with them (ADR-async-v7 D23, #2803).
    site: Option<crate::error::CarriedSite>,
}

type Crosser = fn(
    Box<dyn std::error::Error>,
) -> Result<Box<dyn std::error::Error + Send>, Box<dyn std::error::Error>>;

/// The program's own error types that can cross threads: `main` registers
/// each before its first statement ([`Cross`]).
static CROSSING: crate::rt::sync::Mutex<Vec<Crosser>> = crate::rt::sync::Mutex::new(Vec::new());

/// **`std`'s own error types a program throws**, which cross threads as
/// themselves as the program's own do (ADR-346 D5, #3480): `main` registers
/// only the types the program declares, and a `catch` after a group whose
/// task threw an `io::IoError` asks the box for one. A supervisor throws its
/// child's `Exit` (#5160), and a `Handed` one supervisor hands another.
const STD_CROSSING: [Crosser; 7] = [
    crosser::<crate::io::IoError>,
    crosser::<crate::grammar::ParseError>,
    crosser::<crate::regex::Error>,
    crosser::<crate::lock::Overtaken>,
    crosser::<crate::cleanup::Failure>,
    crosser::<crate::process::Exit>,
    crosser::<crate::supervisor::Handed>,
];

/// The [`Crosser`] of `T`: the box as itself when it holds a `T`.
fn crosser<T: std::error::Error + Send + 'static>(
    error: Box<dyn std::error::Error>,
) -> Result<Box<dyn std::error::Error + Send>, Box<dyn std::error::Error>> {
    match error.downcast::<T>() {
        Ok(found) => Ok(found),
        Err(other) => Err(other),
    }
}

/// **Register one of the program's error types** so that a task on the pool
/// hands it to its joiner as itself (ADR-346 D5).
pub fn crossing<T: std::error::Error + Send + 'static>() {
    CROSSING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(crosser::<T>);
}

/// **The emitter's way to [`crossing`]** for a type whose `Send` it cannot
/// see: `(&&Cross::<T>::new()).register()` with both traits in scope registers
/// a `Send` type and passes over any other, which crosses as its message.
pub struct Cross<T>(std::marker::PhantomData<fn() -> T>);

impl<T> Cross<T> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Cross(std::marker::PhantomData)
    }
}

/// The [`Cross`] of a type that can cross threads.
pub trait CrossSend {
    fn register(&self);
}

impl<T: std::error::Error + Send + 'static> CrossSend for &Cross<T> {
    fn register(&self) {
        crossing::<T>()
    }
}

/// The [`Cross`] of any other type.
pub trait CrossNot {
    fn register(&self);
}

impl<T> CrossNot for Cross<T> {
    fn register(&self) {}
}

/// The error under a `Raised` envelope as its own box, if a registered type,
/// or the member of a registered sum that is one.
pub(crate) fn crossed(
    error: Box<dyn std::error::Error>,
) -> Option<Box<dyn std::error::Error + Send>> {
    let mut error = match error.downcast::<crate::error::Raised>() {
        Ok(raised) => raised.into_inner(),
        Err(error) => error,
    };
    let crossers = CROSSING.lock().unwrap_or_else(|e| e.into_inner()).clone();
    loop {
        for crosser in STD_CROSSING.iter().chain(&crossers) {
            match crosser(error) {
                Ok(found) => return Some(found),
                Err(back) => error = back,
            }
        }
        // **A sum crosses as its member** (#1372): a child that throws its
        // fatal error and prints fails in a sum, and the joiner's `catch`
        // names the member.
        error = match crate::error::member_into(error)
            .ok()?
            .downcast::<crate::error::Raised>()
        {
            Ok(raised) => raised.into_inner(),
            Err(error) => error,
        };
    }
}

impl crate::process::Ending for Carried {
    fn exit_code(&self) -> Option<i32> {
        self.exit
    }

    fn fatal_code(&self) -> Option<i32> {
        self.fatal
    }
}

impl Carried {
    fn from_box(mut error: Box<dyn std::error::Error>) -> Self {
        use crate::process::Ending;
        let message = error.to_string();
        let exit = error.exit_code();
        let fatal = error.fatal_code();
        crate::error::enveloped(&mut error);
        let site = crate::error::raised_site(&mut *error);
        Carried {
            message,
            exit,
            fatal,
            itself: crossed(error),
            site,
        }
    }

    fn into_box(self) -> Box<dyn std::error::Error> {
        if let Some(itself) = self.itself {
            return match self.site {
                Some(site) => crate::error::raised_at(itself, site),
                None => itself,
            };
        }
        match self.exit {
            Some(code) => Box::new(crate::process::Exit::Code(i64::from(code))),
            None => Box::new(self),
        }
    }
}

impl std::fmt::Display for Carried {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Carried {}

/// **A task on the pool whose body fails in the opaque channel**
/// ([ADR-346](../../../docs/specification/adr/adr-346.md) D5): a
/// `Box<dyn Error>` is not `Send`, so it crosses as [`Carried`].
pub struct BoxedTask<T> {
    handle: TaskHandle<Result<T, Carried>>,
    watch: Watch,
    hold: Option<Held>,
}

impl<T: Send + 'static> BoxedTask<T> {
    /// Start a body that hands back a `Result` in the opaque channel.
    pub fn start_on_pool(
        body: impl std::future::Future<Output = Result<T, Box<dyn std::error::Error>>> + Send + 'static,
        _report: fn(&Box<dyn std::error::Error>) -> Report,
    ) -> Self {
        let watch = Watch::armed();
        let told = watch.clone_state();
        BoxedTask {
            handle: TaskHandle::start_on_pool(async move {
                let outcome = body.await.map_err(Carried::from_box);
                if let Err(carried) = &outcome {
                    told.failed(Report {
                        text: carried.message.clone(),
                        code: carried.fatal,
                    });
                }
                outcome
            }),
            watch,
            hold: None,
        }
    }

    /// The same, on one worker of the pool to its end, as
    /// [`TaskHandle::start_on_pool_pinned`] (#2830).
    pub fn start_on_pool_pinned<
        F: std::future::Future<Output = Result<T, Box<dyn std::error::Error>>> + 'static,
    >(
        make: impl FnOnce() -> F + Send + 'static,
        _report: fn(&Box<dyn std::error::Error>) -> Report,
    ) -> Self {
        let watch = Watch::armed();
        let told = watch.clone_state();
        BoxedTask {
            handle: TaskHandle::start_on_pool_pinned(move || async move {
                let outcome = make().await.map_err(Carried::from_box);
                if let Err(carried) = &outcome {
                    told.failed(Report {
                        text: carried.message.clone(),
                        code: carried.fatal,
                    });
                }
                outcome
            }),
            watch,
            hold: None,
        }
    }

    /// `join(within:)` of such a task, as [`FailingTask::join_within`].
    pub async fn join_within(
        &self,
        span: std::time::Duration,
        on_timeout: OnTimeout,
    ) -> Result<T, Box<dyn std::error::Error>> {
        self.falls_back();
        let outcome = self.handle.within(span, on_timeout).await;
        if outcome.is_some() || on_timeout == OnTimeout::Cancel {
            self.watch.disarm();
        } else {
            self.unsay();
        }
        match outcome {
            Some(Ok(Ok(value))) => Ok(value),
            Some(Ok(Err(carried))) => Err(carried.into_box()),
            Some(Err(crashed)) => Err(Box::new(crashed)),
            None => Err(Box::new(TimedOut)),
        }
    }

    /// The task's value, or its body's error, or [`Crashed`] in the box.
    pub async fn join(self) -> Result<T, Box<dyn std::error::Error>> {
        self.watch.disarm();
        self.falls_back();
        match crate::rt::exec::Waiting::on(self.handle.slot).await {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(carried)) => Err(carried.into_box()),
            Err(crashed) => Err(Box::new(crashed)),
        }
    }
}

impl<T> BoxedTask<T> {
    /// Stop the task, as [`TaskHandle::cancel`].
    pub fn cancel(self) {
        self.watch.disarm();
        self.handle.cancel()
    }

    /// Nobody waits for this task.
    pub fn detach(self) {}

    /// **The [`Hold`] of its fallback** (ADR-async-v7 D22, #2808).
    pub fn holding(mut self, hold: Hold) -> Self {
        self.hold = Some(Held(hold));
        self
    }

    /// **A `join` under a `catch`** (D22): the failure goes to it.
    pub fn handing(self) -> Self {
        if let Some(held) = &self.hold {
            held.0.hand_over();
        }
        self
    }

    /// **A `join(within:)` under a `catch`** (D22, #2940): it lends the
    /// handle, so it hands by reference.
    pub fn hand(&self) -> &Self {
        if let Some(held) = &self.hold {
            held.0.hand_over();
        }
        self
    }

    fn falls_back(&self) {
        if let Some(held) = &self.hold {
            held.0.fall_back();
        }
    }

    fn unsay(&self) {
        if let Some(held) = &self.hold {
            held.0.unsay();
        }
    }
}

/// **What a detached task's error leaves for the log** (ADR-346 D6): its long
/// form, and the code of a fatal `Exit` in it.
pub struct Report {
    text: String,
    code: Option<i32>,
}

/// **The emitter's way to a [`Report`]** for a channel it names: written as
/// `(&&Probe(e)).report()` with both traits in scope, a channel that can hold
/// an `Exit` ([`crate::process::Ending`]) answers with its code, any other
/// with none.
pub struct Probe<'a, E>(pub &'a E);

/// The [`Probe`] of a channel that can end the program.
pub trait ProbeEnding {
    fn report(&self) -> Report;
}

impl<E: crate::process::Ending + std::fmt::Display> ProbeEnding for &Probe<'_, E> {
    fn report(&self) -> Report {
        Report {
            text: self.0.to_string(),
            code: self.0.fatal_code(),
        }
    }
}

/// The [`Probe`] of any other channel.
pub trait ProbePlain {
    fn report(&self) -> Report;
}

impl<E: std::fmt::Display> ProbePlain for Probe<'_, E> {
    fn report(&self) -> Report {
        Report {
            text: self.0.to_string(),
            code: None,
        }
    }
}

#[derive(Default)]
struct WatchState {
    disarmed: bool,
    detached: bool,
    report: Option<Report>,
}

/// **Whether anybody waits for a failing task** (ADR-346 D6): disarmed by
/// `join` and `cancel`; dropped armed, the task is detached, and an error it
/// had or will have goes to [`DETACHED`].
pub(crate) struct Watch(std::sync::Arc<crate::rt::sync::Mutex<WatchState>>);

impl Watch {
    fn armed() -> Watch {
        Watch(std::sync::Arc::default())
    }

    /// The body's side of the watch, which does not detach when dropped.
    fn clone_state(&self) -> Told {
        Told(self.0.clone())
    }

    fn lock(&self) -> crate::rt::sync::MutexGuard<'_, WatchState> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn disarm(&self) {
        self.lock().disarmed = true;
    }
}

/// The body's side of a [`Watch`].
pub(crate) struct Told(std::sync::Arc<crate::rt::sync::Mutex<WatchState>>);

impl Told {
    /// The body ended with an error.
    fn failed(&self, report: Report) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.detached {
            detached_failed(report);
        } else {
            state.report = Some(report);
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        let mut state = self.lock();
        if state.disarmed || state.detached {
            return;
        }
        state.detached = true;
        if let Some(report) = state.report.take() {
            detached_failed(report);
        }
    }
}

/// The errors of detached tasks, in the order they arrived.
static DETACHED: crate::rt::sync::Mutex<Vec<Report>> = crate::rt::sync::Mutex::new(Vec::new());

fn detached_failed(report: Report) {
    DETACHED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(report);
}

/// **At `main`'s end, after the drain** (ADR-346 D6): every detached task's
/// error on standard error, and the code of the first fatal one, which
/// replaces the status the program would end with.
pub fn report_detached() -> Option<i32> {
    let reports = std::mem::take(&mut *DETACHED.lock().unwrap_or_else(|e| e.into_inner()));
    let mut first = None;
    for report in reports {
        // ADR-398 D3: the error's text, escaped; the words around it are the
        // runtime's.
        eprintln!(
            "Error in a detached task: {}",
            crate::text::escape_control(&report.text)
        );
        if first.is_none() {
            first = report.code;
        }
    }
    first
}

thread_local! {
    /// How many `overlap` and `select` blocks this thread is polling a branch
    /// of right now.
    static OPEN_BLOCKS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// **A branch of an `overlap` or a `select` is being polled on this thread**
/// ([ADR-263](../../../docs/specification/adr/adr-263.md) D2).
///
/// A block's branches are no tasks: they are polled one after another on the
/// block's own thread (ADR-292 D4). Its first branch starts its read before the
/// second branch has started anything, so the runtime has nothing in flight at
/// that moment - and a read made on the calling thread there would run to its
/// end before the second branch began, which is the sum ADR-292 D6 refuses.
/// So a file operation asks this before it takes the calling thread.
///
/// **Counted per poll, not per block**, because a block in a task on the pool
/// may be polled by one worker and then another: a count held across polls
/// would be raised on one thread and lowered on a different one.
pub(crate) fn inside_a_block() -> bool {
    OPEN_BLOCKS.with(|open| open.get() > 0)
}

/// One poll of a block's branches, counted for [`inside_a_block`] while it
/// lasts.
struct OpenBlock;

impl OpenBlock {
    fn enter() -> OpenBlock {
        OPEN_BLOCKS.with(|open| open.set(open.get() + 1));
        OpenBlock
    }
}

impl Drop for OpenBlock {
    fn drop(&mut self) {
        OPEN_BLOCKS.with(|open| open.set(open.get() - 1));
    }
}

/// **Which arm of a `select { … }` won** (Part II 12.4,
/// [ADR-292](../../../docs/specification/adr/adr-292.md) D12).
///
/// One enum per arity, because the
/// arms have different types, and in the language below that is what a sum of
/// them means. The variants are **ordinals** and not letters, so the generated
/// `match` reads as the source does — `Race2::Second(_)` is the second arm of
/// the block (Part III C.1).
///
/// **The losers are dropped**, and that is D2 rather than an implementation
/// detail: a future dropped at a suspension point tears its values down, a
/// `cleanup` that pauses is adopted by the runtime and bounded by the
/// `cleanup-deadline` ([ADR-297](../../../docs/specification/adr/adr-297.md)
/// D3), and the winner does not wait for any of it. The language below drops
/// the losing futures when `race<n>` returns, so the mechanism is the one this
/// runtime already had.
macro_rules! racing {
    ($name:ident, $won:ident, $($branch:ident : $result:ident : $variant:ident),+) => {
        #[derive(Debug)]
        pub enum $won<$($result),+> {
            $($variant($result)),+
        }

        // One parameter per arm is what an arity *is*, the same way an
        // `overlap`'s is.
        #[allow(non_snake_case, clippy::too_many_arguments)]
        pub async fn $name<$($branch, $result),+>($($branch: $branch),+) -> $won<$($result),+>
        where
            $($branch: std::future::Future<Output = $result>),+
        {
            $(let mut $branch = Box::pin($branch);)+

            std::future::poll_fn(move |context| {
                let _open = OpenBlock::enter();
                // **In written order, and the first that is ready wins.** Two
                // arms ready in the same pass is a tie, and the written order
                // is what breaks it - which is the same rule
                // [ADR-292](../../../docs/specification/adr/adr-292.md) D5 uses
                // for an `overlap`'s failures, said about a value instead.
                $(
                    if let std::task::Poll::Ready(value) = $branch.as_mut().poll(context) {
                        return std::task::Poll::Ready($won::$variant(value));
                    }
                )+
                // No waker is rung, for the reason `overlap` gives: what a
                // branch waits for is the I/O or the clock, and the executor is
                // the only thing on this thread that parks.
                std::task::Poll::Pending
            })
            .await
        }
    };
}

racing!(race2, Race2, A: RA: First, B: RB: Second);
racing!(race3, Race3, A: RA: First, B: RB: Second, C: RC: Third);
racing!(race4, Race4, A: RA: First, B: RB: Second, C: RC: Third, D: RD: Fourth);
racing!(
    race5, Race5, A: RA: First, B: RB: Second, C: RC: Third, D: RD: Fourth, E: RE: Fifth
);
racing!(
    race6, Race6, A: RA: First, B: RB: Second, C: RC: Third, D: RD: Fourth, E: RE: Fifth,
    F: RF: Sixth
);
racing!(
    race7, Race7, A: RA: First, B: RB: Second, C: RC: Third, D: RD: Fourth, E: RE: Fifth,
    F: RF: Sixth, G: RG: Seventh
);
racing!(
    race8, Race8, A: RA: First, B: RB: Second, C: RC: Third, D: RD: Fourth, E: RE: Fifth,
    F: RF: Sixth, G: RG: Seventh, H: RH: Eighth
);

/// **`async(race: task::Race::FirstOk) { … }`**
/// ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D44,
/// #1237): the first task that gives a value wins; a failure of the others
/// waits, and only where every task failed is the outcome the failures, in
/// the order the tasks are written. A task that ended is dropped at once;
/// the others are cancelled by being dropped with the race.
macro_rules! racing_ok {
    ($name:ident, $won:ident, $($branch:ident : $result:ident : $variant:ident : $failed:ident),+) => {
        #[allow(non_snake_case, clippy::too_many_arguments)]
        pub async fn $name<Er, $($branch, $result),+>($($branch: $branch),+) -> Result<$won<$($result),+>, Vec<Er>>
        where
            $($branch: std::future::Future<Output = Result<$result, Er>>),+
        {
            $(
                let mut $branch = Some(Box::pin($branch));
                let mut $failed: Option<Er> = None;
            )+
            std::future::poll_fn(move |context| {
                let _open = OpenBlock::enter();
                $(
                    if let Some(running) = $branch.as_mut() {
                        if let std::task::Poll::Ready(outcome) = running.as_mut().poll(context) {
                            $branch = None;
                            match outcome {
                                Ok(value) => return std::task::Poll::Ready(Ok($won::$variant(value))),
                                Err(error) => $failed = Some(error),
                            }
                        }
                    }
                )+
                if true $(&& $branch.is_none())+ {
                    let mut all = Vec::new();
                    $(
                        if let Some(error) = $failed.take() {
                            all.push(error);
                        }
                    )+
                    return std::task::Poll::Ready(Err(all));
                }
                std::task::Poll::Pending
            })
            .await
        }
    };
}

racing_ok!(race_ok2, Race2, A: RA: First: FA, B: RB: Second: FB);
racing_ok!(race_ok3, Race3, A: RA: First: FA, B: RB: Second: FB, C: RC: Third: FC);
racing_ok!(
    race_ok4, Race4, A: RA: First: FA, B: RB: Second: FB, C: RC: Third: FC, D: RD: Fourth: FD
);
racing_ok!(
    race_ok5, Race5, A: RA: First: FA, B: RB: Second: FB, C: RC: Third: FC, D: RD: Fourth: FD,
    E: RE: Fifth: FE
);
racing_ok!(
    race_ok6, Race6, A: RA: First: FA, B: RB: Second: FB, C: RC: Third: FC, D: RD: Fourth: FD,
    E: RE: Fifth: FE, F: RF: Sixth: FF
);
racing_ok!(
    race_ok7, Race7, A: RA: First: FA, B: RB: Second: FB, C: RC: Third: FC, D: RD: Fourth: FD,
    E: RE: Fifth: FE, F: RF: Sixth: FF, G: RG: Seventh: FG
);
racing_ok!(
    race_ok8, Race8, A: RA: First: FA, B: RB: Second: FB, C: RC: Third: FC, D: RD: Fourth: FD,
    E: RE: Fifth: FE, F: RF: Sixth: FF, G: RG: Seventh: FG, H: RH: Eighth: FH
);

/// **The policy of `async(race: p) { … }`**
/// ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D44):
/// `FirstEnds`, the default, lets the first task that ends win, a value or a
/// failure; `FirstOk` the first that gives a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Race {
    FirstEnds,
    FirstOk,
}

/// **What `async(race: task::Race::FirstOk) { … }` throws where every task
/// failed** ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md)
/// D44): each failure, in the order the tasks are written, as its long form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllFailed {
    failures: Vec<String>,
}

impl AllFailed {
    /// The failures of a race's tasks, in written order.
    pub fn of<E: std::fmt::Display>(failures: Vec<E>) -> AllFailed {
        AllFailed {
            failures: failures.iter().map(|failure| failure.to_string()).collect(),
        }
    }

    /// What went wrong, in words: `Error`'s `message` (Part I 7.1).
    pub fn message(&self) -> crate::block::Text {
        crate::block::Text::from(self.to_string())
    }
}

impl std::fmt::Display for AllFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "every task of the race failed: {}",
            self.failures.join("; ")
        )
    }
}

impl std::error::Error for AllFailed {}

/// Nor has a race's joined failure: the race, not a `throw`, raised it.
impl crate::error::Crossed for AllFailed {
    fn started_at(&mut self, _site: crate::error::Origin) {}
    fn arrived_at(&mut self, _site: crate::error::Origin) {}
}

/// **What a scope's task hands back** ([ADR-346](../../../docs/specification/adr/adr-346.md)
/// D7): nothing, or its body's error in the scope's channel `E`.
pub trait Outcome<E> {
    /// The body's error, if it ended with one.
    fn failed(self) -> Option<E>;
}

impl<E> Outcome<E> for () {
    fn failed(self) -> Option<E> {
        None
    }
}

impl<E> Outcome<E> for Result<(), E> {
    fn failed(self) -> Option<E> {
        self.err()
    }
}

/// **A scope's channel where its tasks run on the pool**: what crosses a thread
/// on the way to the scope's end. A typed channel crosses as itself; the box
/// crosses as [`Carried`], which keeps a registered type as itself.
pub trait Crosses: Sized {
    type Sent: Send;
    fn sent(self) -> Self::Sent;
    fn back(sent: Self::Sent) -> Self;
}

impl Crosses for Crashed {
    type Sent = Crashed;
    fn sent(self) -> Crashed {
        self
    }
    fn back(sent: Crashed) -> Self {
        sent
    }
}

impl Crosses for Box<dyn std::error::Error> {
    type Sent = Carried;
    fn sent(self) -> Carried {
        Carried::from_box(self)
    }
    fn back(sent: Carried) -> Self {
        sent.into_box()
    }
}

/// **The box as a scope's channel** (ADR-346 D7), where a `catch` sits on the
/// scope: its tasks fail in `Box<dyn Error>`, the scope in this. The box's
/// object lifetime is inferred inside a function, and a `for<'scope>` closure
/// that names it asks everything its tasks borrow to be `'static` (E0373); a
/// type with no lifetime of its own lets them borrow, as a typed channel does.
#[derive(Debug)]
pub struct Boxed(pub Box<dyn std::error::Error>);

/// What the box says: what its error says.
impl std::fmt::Display for Boxed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl From<Crashed> for Boxed {
    fn from(crash: Crashed) -> Boxed {
        Boxed(Box::new(crash))
    }
}

impl From<Boxed> for Box<dyn std::error::Error> {
    fn from(boxed: Boxed) -> Box<dyn std::error::Error> {
        boxed.0
    }
}

impl crate::error::Joined for Boxed {
    fn joined_by(&mut self, later: Boxed) {
        crate::error::Joined::joined_by(&mut self.0, later.0)
    }
}

impl crate::error::Crossed for Boxed {
    fn started_at(&mut self, site: crate::error::Origin) {
        self.0.started_at(site);
    }

    fn arrived_at(&mut self, site: crate::error::Origin) {
        self.0.arrived_at(site);
    }
}

impl Outcome<Boxed> for Result<(), Box<dyn std::error::Error>> {
    fn failed(self) -> Option<Boxed> {
        self.err().map(Boxed)
    }
}

impl Crosses for Boxed {
    type Sent = Carried;
    fn sent(self) -> Carried {
        Carried::from_box(self.0)
    }
    fn back(sent: Carried) -> Self {
        Boxed(sent.into_box())
    }
}

impl<E> Crosses for crate::error::Thrown<E>
where
    crate::error::Thrown<E>: Send,
{
    type Sent = Self;
    fn sent(self) -> Self {
        self
    }
    fn back(sent: Self) -> Self {
        sent
    }
}

/// A crash has nothing to join: the first one is what the scope throws.
impl crate::error::Joined for Crashed {
    fn joined_by(&mut self, _later: Crashed) {}
}

impl Crosses for OverBudget {
    type Sent = OverBudget;
    fn sent(self) -> OverBudget {
        self
    }
    fn back(sent: OverBudget) -> Self {
        sent
    }
}

/// A crash and a full block have no envelope to record a crossing in
/// (ADR-async-v7 D23): the crash's own message says what it was.
impl crate::error::Crossed for Crashed {
    fn started_at(&mut self, _site: crate::error::Origin) {}
    fn arrived_at(&mut self, _site: crate::error::Origin) {}
}

impl crate::error::Crossed for OverBudget {
    fn started_at(&mut self, _site: crate::error::Origin) {}
    fn arrived_at(&mut self, _site: crate::error::Origin) {}
}

/// Nor has a detached handle's `join(within:)` failure: a crash or the time
/// that ran out, neither raised by a `throw`.
impl crate::error::Crossed for Late {
    fn started_at(&mut self, _site: crate::error::Origin) {}
    fn arrived_at(&mut self, _site: crate::error::Origin) {}
}

impl crate::error::Crossed for TimedOut {
    fn started_at(&mut self, _site: crate::error::Origin) {}
    fn arrived_at(&mut self, _site: crate::error::Origin) {}
}

/// Nor has a waiter's abandoned read (ADR-async-v7 D41): no `throw` raised it.
impl crate::error::Crossed for Abandoned {
    fn started_at(&mut self, _site: crate::error::Origin) {}
    fn arrived_at(&mut self, _site: crate::error::Origin) {}
}

/// Neither has a full block anything to join.
impl crate::error::Joined for OverBudget {
    fn joined_by(&mut self, _later: OverBudget) {}
}

/// **A group's tasks** (ADR-async-v7 D9, D21): they borrow what the
/// function around the scope holds, and the scope waits for every one of them.
///
/// At `user-pool = 1` everything runs on one thread, so a task that
/// never pauses runs where it is started, to its end; a scope with a task that
/// pauses is run by [`group_paused`]. A task that panicked
/// cancels the ones not yet started, and the scope throws [`Crashed`] where it
/// ends. A task whose body fails hands its error on in the scope's channel `E`
/// (ADR-346 D7). `'env` is what the tasks borrow, which outlives the scope, as
/// `std::thread::scope` has it.
pub struct Scope<'scope, 'env: 'scope, E = Crashed> {
    seen: std::cell::RefCell<Group<E>>,
    scope: std::marker::PhantomData<&'scope mut &'scope ()>,
    env: std::marker::PhantomData<&'env mut &'env ()>,
}

impl<'scope, E: From<Crashed>> Scope<'scope, '_, E> {
    /// Start a task that never pauses: it runs now, unless a task before it
    /// crashed, which cancelled it.
    pub fn spawn<R: Outcome<E>>(&self, body: impl FnOnce() -> R + 'scope) {
        let Some(at) = self.seen.borrow_mut().start() else {
            return;
        };
        let mut seen = Group::new();
        ran(&mut seen, at, body);
        self.seen.borrow_mut().absorb(seen);
    }

    /// **`async(handle) fn { … }` with a body that never pauses** (D11, for
    /// #988): it runs now, and its end waits in the handle.
    pub fn handle<T: 'scope>(
        &'scope self,
        body: impl FnOnce() -> Result<T, E> + 'scope,
    ) -> ChildHandle<'scope, T, E> {
        ChildHandle::now(self, body)
    }

    /// **`async(deferred) fn { … }` with a body that never pauses** (D12, for
    /// #988): it runs at the handle's `start()`.
    pub fn deferred<T: 'scope>(
        &'scope self,
        body: impl FnOnce() -> Result<T, E> + 'scope,
    ) -> ChildHandle<'scope, T, E> {
        ChildHandle::deferred_now(self, body)
    }

    /// **`async e` whose task never pauses** (ADR-async-v7 D6, D20, #988): it
    /// runs now, to its end, so it may borrow what lives shorter than the
    /// group; the handle holds its end until the wait point.
    pub fn start_here<'g, T: 'g>(
        &'g self,
        body: impl FnOnce() -> Result<T, E> + 'g,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'g,
    {
        ChildHandle::now(self, body)
    }

    /// **`async e` as a statement whose task never pauses** (D9): it runs
    /// now; its value is dropped, its failure waits for the group's end.
    pub fn spawn_here<R: Outcome<E>>(&self, body: impl FnOnce() -> R) {
        let Some(at) = self.seen.borrow_mut().start() else {
            return;
        };
        let mut seen = Group::new();
        ran(&mut seen, at, body);
        self.seen.borrow_mut().absorb(seen);
    }

    /// **`async e` whose task pauses** (ADR-async-v7 D6, D20, #1226): it starts
    /// here and runs to its first pause; the handle holds the rest, polled
    /// where the checker waits (`join`). It may borrow what lives shorter
    /// than the group, as [`Scope::start_here`]'s task may.
    pub async fn start_paused<'g, T: 'g, F>(
        &'g self,
        body: impl FnOnce() -> F + 'g,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'g,
        F: std::future::Future<Output = Result<T, E>> + 'g,
    {
        ChildHandle::held(self, body).await
    }

    /// **`async e` whose task pauses, bound to a handle named later**
    /// (Part I 8.2, #987): as [`Scope::start_paused`], but the rest lives in
    /// `rest`, which the emitted code finishes at the end of its block, so a
    /// handle dropped live is waited for there.
    pub async fn start_kept<'g, 'b: 'g, T: 'b, F>(
        &'b self,
        rest: &'g Rest<'b>,
        body: impl FnOnce() -> F + 'b,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'b,
        F: std::future::Future<Output = Result<T, E>> + 'b,
    {
        ChildHandle::kept(self, rest, body).await
    }

    /// **`async e` whose task pauses, under the gates of `line`**
    /// (ADR-async-v7 D15, D18, D37, D38): as [`Scope::start_paused`] where a
    /// place is free in each and no task before it waits; else the task
    /// waits, unstarted, for a place, and the main line goes on, and `line`
    /// starts it when a place frees. It holds its places from its start to
    /// its end, and the tasks its body starts are under them too.
    pub async fn start_paused_gated<'g, T: 'g, F>(
        &'g self,
        line: &Waiting<'_>,
        body: impl FnOnce() -> F + 'g,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'g,
        F: std::future::Future<Output = Result<T, E>> + 'g,
    {
        let queued = line.queues();
        let gates = line.gates();
        let body = move || gate::placed(gates, body());
        if queued {
            return ChildHandle::held_queued(self, body);
        }
        let handle = ChildHandle::held(self, body).await;
        // The places `line` found free went to the task's frame on its first
        // poll; a task its group cancelled before it ran gives them back.
        gate::release_reserved();
        handle
    }

    /// [`Scope::start_kept`] under a gate, as [`Scope::start_paused_gated`].
    pub async fn start_kept_gated<'g, 'b: 'g, T: 'b, F>(
        &'b self,
        rest: &'g Rest<'b>,
        line: &Waiting<'_>,
        body: impl FnOnce() -> F + 'b,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'b,
        F: std::future::Future<Output = Result<T, E>> + 'b,
    {
        let queued = line.queues();
        let gates = line.gates();
        let body = move || gate::placed(gates, body());
        if queued {
            return ChildHandle::kept_queued(self, rest, body);
        }
        let handle = ChildHandle::kept(self, rest, body).await;
        // The places `line` found free went to the task's frame on its first
        // poll; a task its group cancelled before it ran gives them back.
        gate::release_reserved();
        handle
    }

    /// **`async(admission: s) e` whose task pauses, under the gates of
    /// `line`** (ADR-async-v7 D15, D18, D37): as [`Scope::start_paused_gated`],
    /// and the task's own strategy `admission` admits it too; until it does,
    /// the task waits unstarted and the main line goes on, and `line` asks
    /// it again where the main line next pauses or waits.
    pub async fn start_paused_admitted<'g, T: 'g, F>(
        &'g self,
        line: &Waiting<'_>,
        admission: Box<dyn Admission>,
        body: impl FnOnce() -> F + 'g,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'g,
        F: std::future::Future<Output = Result<T, E>> + 'g,
    {
        let queued = line.queues_admitted(admission);
        let gates = line.gates();
        let body = move || gate::placed(gates, body());
        if queued {
            return ChildHandle::held_queued(self, body);
        }
        let handle = ChildHandle::held(self, body).await;
        // The places `line` found free went to the task's frame on its first
        // poll; a task its group cancelled before it ran gives them back.
        gate::release_reserved();
        handle
    }

    /// [`Scope::start_kept_gated`] with a strategy of its own, as
    /// [`Scope::start_paused_admitted`].
    pub async fn start_kept_admitted<'g, 'b: 'g, T: 'b, F>(
        &'b self,
        rest: &'g Rest<'b>,
        line: &Waiting<'_>,
        admission: Box<dyn Admission>,
        body: impl FnOnce() -> F + 'b,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'b,
        F: std::future::Future<Output = Result<T, E>> + 'b,
    {
        let queued = line.queues_admitted(admission);
        let gates = line.gates();
        let body = move || gate::placed(gates, body());
        if queued {
            return ChildHandle::kept_queued(self, rest, body);
        }
        let handle = ChildHandle::kept(self, rest, body).await;
        // The places `line` found free went to the task's frame on its first
        // poll; a task its group cancelled before it ran gives them back.
        gate::release_reserved();
        handle
    }

    /// **`async(deferred) fn { … }` bound to a handle named later**
    /// (ADR-async-v7 D12, #2512): as [`Scope::start_kept`], but nothing runs
    /// here; the handle's `start()` queues the task in `rest`, and it starts
    /// where the main line next pauses or waits.
    pub fn deferred_kept<'g, 'b: 'g, T: 'b, F>(
        &'b self,
        rest: &'g Rest<'b>,
        body: impl FnOnce() -> F + 'b,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'b,
        F: std::future::Future<Output = Result<T, E>> + 'b,
    {
        ChildHandle::kept_deferred(self, rest, body)
    }

    /// [`Scope::deferred_kept`] under the gates of `line` (D12, D15, D37):
    /// once started, the task waits for a place as a queued one does, and
    /// holds its places from its start to its end.
    pub fn deferred_kept_gated<'g, 'b: 'g, T: 'b, F>(
        &'b self,
        rest: &'g Rest<'b>,
        line: &Waiting<'_>,
        body: impl FnOnce() -> F + 'b,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'b,
        F: std::future::Future<Output = Result<T, E>> + 'b,
    {
        let gates = line.gates();
        let body = move || gate::placed(gates, body());
        ChildHandle::kept_deferred(self, rest, body)
    }

    /// [`Scope::deferred_kept_gated`] with a strategy of its own (D18): it
    /// is asked once the task is started, where the main line pauses or
    /// waits, as a queued task's is.
    pub fn deferred_kept_admitted<'g, 'b: 'g, T: 'b, F>(
        &'b self,
        rest: &'g Rest<'b>,
        line: &Waiting<'_>,
        admission: Box<dyn Admission>,
        body: impl FnOnce() -> F + 'b,
    ) -> ChildHandle<'g, T, E>
    where
        E: 'b,
        F: std::future::Future<Output = Result<T, E>> + 'b,
    {
        line.admit_later(admission);
        self.deferred_kept_gated(rest, line, body)
    }

    /// **`async e` as a statement whose task pauses** (D9, D20, #1226): it
    /// runs here to its end, in sequence at both settings until the group
    /// polls its statement tasks; its value is dropped, its failure waits for
    /// the group's end, its crash cancels the tasks after it.
    pub async fn spawn_paused_here<F, R: Outcome<E>>(&self, body: impl FnOnce() -> F)
    where
        F: std::future::Future<Output = R>,
    {
        let Some(at) = self.seen.borrow_mut().start() else {
            return;
        };
        let mut seen = Group::new();
        match caught_paused(body).await {
            Err(crash) => seen.crash(at, crash),
            Ok(outcome) => {
                if let Some(error) = outcome.failed() {
                    seen.failed.push((at, error));
                }
            }
        }
        self.seen.borrow_mut().absorb(seen);
    }
}

impl<E> Scope<'_, '_, E> {
    /// **A group whose function pauses** (ADR-async-v7 D9, D20, #1226), made by
    /// its caller and run by [`group_paused`]: its tasks borrow it for as
    /// long as they run.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Scope {
            seen: std::cell::RefCell::new(Group::new()),
            scope: std::marker::PhantomData,
            env: std::marker::PhantomData,
        }
    }
}

/// **A pausing body run to its end, a panic in it its crash** (#1226): each
/// poll is caught as [`caught`] catches a call.
async fn caught_paused<F: std::future::Future>(
    body: impl FnOnce() -> F,
) -> Result<F::Output, Crashed> {
    let mut body = Some(body);
    let mut running: Option<std::pin::Pin<Box<F>>> = None;
    std::future::poll_fn(|cx| {
        let mut polled = std::task::Poll::Pending;
        let crash = caught(|| {
            let task = running.get_or_insert_with(|| {
                Box::pin(body.take().expect("a task's body is made once")())
            });
            polled = task.as_mut().poll(cx);
        });
        match crash {
            Err(crash) => std::task::Poll::Ready(Err(crash)),
            Ok(()) => polled.map(Ok),
        }
    })
    .await
}

/// The scope as its handles see it: one thread, a `RefCell`.
impl<E: From<Crashed>> Receiver<E> for Scope<'_, '_, E> {
    fn place(&self) -> Option<usize> {
        self.seen.borrow_mut().start()
    }

    fn crashed(&self, at: usize) {
        self.seen.borrow_mut().crashed_at(at);
    }

    fn has_crashed(&self) -> bool {
        self.seen.try_borrow().is_ok_and(|seen| seen.crashed)
    }

    fn unread_crash(&self, at: usize, crash: Crashed) {
        self.seen.borrow_mut().failed.push((at, E::from(crash)));
    }

    fn unread(&self, at: usize, error: E) {
        self.seen.borrow_mut().failed.push((at, error));
    }
}

/// **The tasks a statement started `on:` a stepper** (ADR-steps-v1 D1, D3,
/// D8; ADR-platform-layer-v1): a cell of the block the emitted code
/// declares before the statement, after what the tasks borrow. Each is a
/// child of the group (async-v7 D1): it takes its place in start order, and
/// its failure or crash reaches the group as an unread one, after the tick
/// that reported it. [`OnSteps::finish`], at the block's end, ticks the
/// stepper until the tasks have ended, the game clock moved straight to the
/// next sleeper's time after each tick (`task::Steps::to_next_sleeper`);
/// a throw out of the block still reaches it (async-v7 D21: early exit
/// waits), and only a panic's unwind drops the cell unfinished, which takes
/// the tasks off the stepper first, while what they borrow still lives.
pub struct OnSteps<'g, E> {
    group: std::cell::Cell<Option<&'g dyn Receiver<E>>>,
    /// The stepper of each task started, and its number there.
    started: std::cell::RefCell<Vec<(Steps, usize)>>,
    /// The failures the tasks ended with, by their place in the group.
    failed: OnStepsFailed<E>,
}

/// The failures of an [`OnSteps`]' tasks, by their place in the group: a
/// thrown error, or a crash.
type OnStepsFailed<E> = std::rc::Rc<std::cell::RefCell<Vec<(usize, Result<E, Crashed>)>>>;

impl<'g, E: std::fmt::Display + 'static> OnSteps<'g, E> {
    /// A cell with no task.
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        OnSteps {
            group: std::cell::Cell::new(None),
            started: std::cell::RefCell::new(Vec::new()),
            failed: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
        }
    }

    /// **`async(on: s) e`** (ADR-steps-v1 D1): `body`, its lifetime erased
    /// as a group task's (ADR-218 D4), starts on `steps`; it runs at the
    /// next tick. A crash in the group before cancels it unstarted.
    pub fn start(
        &self,
        group: &'g dyn Receiver<E>,
        steps: &Steps,
        body: crate::joined::Body<Result<(), E>>,
    ) {
        self.group.set(Some(group));
        let Some(at) = group.place() else { return };
        let failed = self.failed.clone();
        let number = steps.on_stepper().start(async move {
            let (message, failure) = match caught_paused(body).await {
                Ok(Ok(())) => return None,
                Ok(Err(error)) => (error.to_string(), Ok(error)),
                Err(crash) => (crash.to_string(), Err(crash)),
            };
            failed.borrow_mut().push((at, failure));
            Some(crate::block::Text::from(message))
        });
        self.started.borrow_mut().push((steps.clone(), number));
    }

    /// **The block's end** (ADR-steps-v1 D8): ticks the stepper until the
    /// tasks have ended, moving the game clock straight to the next
    /// sleeper's time after each tick that left one waiting. Where nothing
    /// on the stepper can move them on, they wait for something outside it,
    /// and are polled again after a short real pause. Then their failures
    /// reach the group.
    pub async fn finish(&self) {
        loop {
            let next = self
                .started
                .borrow()
                .iter()
                .find(|(steps, number)| steps.on_stepper().running(*number))
                .map(|(steps, _)| steps.clone());
            let Some(steps) = next else { break };
            let stepper = steps.on_stepper();
            let report = stepper.tick();
            let waiting: Vec<usize> = self
                .started
                .borrow()
                .iter()
                .filter(|(own, number)| own.on_stepper() == stepper && stepper.running(*number))
                .map(|(_, number)| *number)
                .collect();
            if waiting.is_empty() || steps.on_next_sleeper() || report.ran > 0 {
                continue;
            }
            for number in waiting {
                stepper.wake(number);
            }
            crate::time::sleep(std::time::Duration::from_millis(1)).await;
        }
        self.started.borrow_mut().clear();
        let Some(group) = self.group.get() else {
            return;
        };
        for (at, failure) in self.failed.borrow_mut().drain(..) {
            match failure {
                Ok(error) => group.unread(at, error),
                Err(crash) => {
                    group.crashed(at);
                    group.unread_crash(at, crash);
                }
            }
        }
    }
}

/// Leaving the block early takes the tasks off their stepper (ADR-steps-v1
/// D8): none runs again once what it borrows is gone.
impl<E> Drop for OnSteps<'_, E> {
    fn drop(&mut self) {
        for (steps, number) in self.started.get_mut().drain(..) {
            steps.on_stepper().forget(number);
        }
    }
}

/// #988): `body` runs with the group, and the group ends after it and every
/// task. Where `body` failed, its failure is what this throws, the unread ones
/// joined to it in start order; else the first unread failure, the later ones
/// joined to it.
pub fn group<'env, T, E: From<Crashed> + crate::error::Joined>(
    body: impl for<'scope> FnOnce(&'scope Scope<'scope, 'env, E>) -> Result<T, E>,
) -> Result<T, E> {
    let scope = Scope {
        seen: std::cell::RefCell::new(Group::new()),
        scope: std::marker::PhantomData,
        env: std::marker::PhantomData,
    };
    let value = body(&scope);
    let failed = scope.seen.borrow_mut().unread();
    match value {
        Ok(value) => ended(value, failed),
        Err(first) => Err(group::left(first, failed)),
    }
}

/// **[`group`] where the group's function pauses** (ADR-async-v7 D9, D20,
/// D21, #1226): `body` is the function as a future over `scope`, which its
/// caller made with [`Scope::new`]; the group ends after it and every task.
/// A pausing task of `async e` is polled where it is waited for, inside
/// `body`, so every task has ended when `body` has.
pub async fn group_paused<T, E: From<Crashed> + crate::error::Joined>(
    scope: &Scope<'_, '_, E>,
    body: impl std::future::Future<Output = Result<T, E>>,
) -> Result<T, E> {
    let value = body.await;
    let failed = scope.seen.borrow_mut().unread();
    match value {
        Ok(value) => ended(value, failed),
        Err(first) => Err(group::left(first, failed)),
    }
}

/// [`group_paused`] where nothing can fail but a crash: the group's value, or
/// the crash raised again.
pub async fn group_paused_plain<T>(
    scope: &Scope<'_, '_, Crashed>,
    body: impl std::future::Future<Output = T>,
) -> T {
    let value = body.await;
    let failed = scope.seen.borrow_mut().unread();
    unfailing(ended(value, failed))
}

/// [`group`] where nothing can fail but a crash: the group's value, or the
/// crash raised again.
pub fn group_plain<'env, T>(
    body: impl for<'scope> FnOnce(&'scope Scope<'scope, 'env, Crashed>) -> T,
) -> T {
    let scope = Scope {
        seen: std::cell::RefCell::new(Group::new()),
        scope: std::marker::PhantomData,
        env: std::marker::PhantomData,
    };
    let value = body(&scope);
    let failed = scope.seen.borrow_mut().unread();
    unfailing(ended(value, failed))
}

/// **The channel of a group's tasks where the function's own cannot carry a
/// crash** (ADR-async-v7 D35, #1355): the function throws no `task::Crashed`
/// because none of its tasks can panic, or each one that can reads its crash
/// in a fallback. A task's own failure travels as `Failed`; a crash, which
/// the compiler showed cannot happen there, is raised again where it would
/// leave ([`OrCrash::failed`]).
pub enum OrCrash<E> {
    /// The task's own failure, in the function's channel.
    Failed(E),
    /// A crash nothing reads.
    Crashed(Crashed),
}

/// What the failure or the crash says.
impl<E: std::fmt::Display> std::fmt::Display for OrCrash<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrCrash::Failed(error) => error.fmt(f),
            OrCrash::Crashed(crash) => crash.fmt(f),
        }
    }
}

/// **A `join(within:)` under a `catch` is handed `TimedOut`** (#2940) in
/// the starter's channel, where that carries it.
impl<E: From<TimedOut>> From<TimedOut> for OrCrash<E> {
    fn from(timed_out: TimedOut) -> Self {
        OrCrash::Failed(E::from(timed_out))
    }
}

impl<E> From<Crashed> for OrCrash<E> {
    fn from(crash: Crashed) -> Self {
        OrCrash::Crashed(crash)
    }
}

/// A task's own failure records where it crossed (ADR-async-v7 D23); a crash
/// raised again keeps nothing.
impl<E: crate::error::Crossed> crate::error::Crossed for OrCrash<E> {
    fn started_at(&mut self, site: crate::error::Origin) {
        if let OrCrash::Failed(error) = self {
            error.started_at(site);
        }
    }

    fn arrived_at(&mut self, site: crate::error::Origin) {
        if let OrCrash::Failed(error) = self {
            error.arrived_at(site);
        }
    }
}

impl<E: crate::error::Joined> crate::error::Joined for OrCrash<E> {
    fn joined_by(&mut self, later: OrCrash<E>) {
        match (&mut *self, later) {
            (OrCrash::Failed(first), OrCrash::Failed(later)) => first.joined_by(later),
            (OrCrash::Crashed(_), _) => {}
            (_, crash) => *self = crash,
        }
    }
}

/// A detached task's own failure ends `main` as it would in the starter's
/// channel (ADR-345 D1, D4); a crash carries no code.
impl<E: crate::process::Ending> crate::process::Ending for OrCrash<E> {
    fn exit_code(&self) -> Option<i32> {
        match self {
            OrCrash::Failed(error) => error.exit_code(),
            OrCrash::Crashed(_) => None,
        }
    }

    fn fatal_code(&self) -> Option<i32> {
        match self {
            OrCrash::Failed(error) => error.fatal_code(),
            OrCrash::Crashed(_) => None,
        }
    }
}

impl<E> OrCrash<E> {
    /// The failure in the function's channel, or the crash raised again.
    pub fn failed(self) -> E {
        match self {
            OrCrash::Failed(error) => error,
            OrCrash::Crashed(crash) => panic!("{crash}"),
        }
    }
}

/// A fallback takes both: the task's own failure and its crash.
impl<E: Into<Box<dyn std::error::Error>>> From<OrCrash<E>> for Box<dyn std::error::Error> {
    fn from(error: OrCrash<E>) -> Box<dyn std::error::Error> {
        match error {
            OrCrash::Failed(error) => error.into(),
            OrCrash::Crashed(crash) => Box::new(crash),
        }
    }
}

/// **A join in a group of [`OrCrash`]**: the task's value, or its failure in
/// the function's channel.
pub fn uncrashed<T, E>(joined: Result<T, OrCrash<E>>) -> Result<T, E> {
    joined.map_err(OrCrash::failed)
}

/// **[`group`] where the function's channel cannot carry a crash** (D35):
/// `body` fails in it, its tasks in [`OrCrash`]; the group's value, or its
/// first failure with the unread ones joined.
pub fn group_raised<'env, T, E: crate::error::Joined>(
    body: impl for<'scope> FnOnce(&'scope Scope<'scope, 'env, OrCrash<E>>) -> Result<T, E>,
) -> Result<T, E> {
    uncrashed(group(|scope| body(scope).map_err(OrCrash::Failed)))
}

/// [`group_raised`] where the group's function pauses.
pub async fn group_paused_raised<T, E: crate::error::Joined>(
    scope: &Scope<'_, '_, OrCrash<E>>,
    body: impl std::future::Future<Output = Result<T, E>>,
) -> Result<T, E> {
    uncrashed(group_paused(scope, async { body.await.map_err(OrCrash::Failed) }).await)
}

/// **The body of a task with a fallback** (ADR-async-v7 D36, #1355): a panic
/// in it is the task's failure, handed to its fallback, not a crash of the
/// group, so it cancels no sibling and is not thrown where the group ends.
pub fn fell<T>(
    body: impl FnOnce() -> Result<T, Box<dyn std::error::Error>>,
) -> Result<T, Box<dyn std::error::Error>> {
    let mut ended = None;
    match caught(|| ended = Some(body())) {
        Err(crash) if crash.cancelled => crash.wait_again(),
        Err(crash) => Err(Box::new(crash)),
        Ok(()) => ended.expect("a body that did not panic ended"),
    }
}

/// [`fell`] for a body that pauses.
pub async fn fell_paused<T, F>(body: impl FnOnce() -> F) -> Result<T, Box<dyn std::error::Error>>
where
    F: std::future::Future<Output = Result<T, Box<dyn std::error::Error>>>,
{
    match caught_paused(body).await {
        Err(crash) if crash.cancelled => crash.wait_again(),
        Err(crash) => Err(Box::new(crash)),
        Ok(ended) => ended,
    }
}

/// **The end of a task with a fallback** (ADR-async-v7 D22, D35): its own
/// failure and its crash alike, each for the fallback to take.
pub fn fallen<T, E: Into<Box<dyn std::error::Error>>>(
    joined: Result<Result<T, Box<dyn std::error::Error>>, E>,
) -> Result<T, Box<dyn std::error::Error>> {
    match joined {
        Ok(ended) => ended,
        Err(crash) => Err(crash.into()),
    }
}

/// A task's end where only a crash can fail it: its value, or the crash
/// raised again in the main line. A join whose set is empty (ADR-async-v7
/// D35, D40) reads its handle's channel so, whatever that channel is.
pub fn unfailing<T, E: std::fmt::Display>(joined: Result<T, E>) -> T {
    match joined {
        Ok(value) => value,
        Err(crash) => panic!("{crash}"),
    }
}

/// **At `user-pool = 1` a task of [`on_pool`] runs where it is started**
/// (ADR-threads-v3 D6: one user thread keeps the order the program is
/// written in): a body queued on another thread would run beside the main
/// line, which is the order one thread does not have.
fn one_user_thread() -> bool {
    crate::rt::handle().cores() <= 1
}

/// **A body of [`on_pool`] or [`on_pool_lent`] handed to the pool's threads**
/// (ADR-platform-layer-v1: the thread start is a platform primitive, no
/// decision in it).
#[cfg(not(kani))]
#[inline(always)]
fn spawn_on_pool(job: impl FnOnce() + Send + 'static) {
    crate::par::user_pool().spawn(move || {
        job();
        // rayon says nothing when a worker goes to sleep, so after each task.
        crate::rt::stack::rest()
    })
}

/// **Run on the harness's thread under `cfg(kani)`** (ADR-proof-kani-v1 D4
/// amendment 5): Kani starts no OS thread, and rayon's spawn reaches a
/// `catch_unwind` kani-compiler 0.68 cannot compile. With no pool installed
/// there is one user thread and [`on_pool`] runs its body in place before
/// it gets here; the job runs here all the same, its value landed before
/// the caller polls.
#[cfg(kani)]
#[inline(always)]
fn spawn_on_pool(job: impl FnOnce() + Send + 'static) {
    job()
}

/// How many bodies of [`on_pool`] and [`on_pool_lent`] are queued or running
/// and have not yet handed their value over: work the executor's park must
/// wait for on the bell, since no I/O and no task of its own stands for it.
static IN_FLIGHT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// One body in [`IN_FLIGHT`], counted until it is dropped, which is after
/// its waker was called: a park that reads none left has had its wake.
struct InFlight;

impl InFlight {
    fn started() -> Self {
        IN_FLIGHT.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        InFlight
    }
}

impl Drop for InFlight {
    fn drop(&mut self) {
        IN_FLIGHT.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        crate::rt::ring_the_bell();
    }
}

/// The bodies of [`on_pool`] in flight, which the executor counts with the
/// pool's tasks (`rt::exec::block_on`).
pub(crate) fn in_flight() -> usize {
    IN_FLIGHT.load(std::sync::atomic::Ordering::Acquire)
}

/// **A child task that never pauses, on the pool from its start**
/// ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D20,
/// #3011): at a `user-pool` above 1 the lowering hands it here where what
/// it captures is copied into it, so it is owned and may run beside the main
/// line, across the main line's pauses. Its value arrives as a future the
/// group polls where the task is waited for, so the group's thread polls its
/// other tasks meanwhile instead of blocking. A panic in the body is raised
/// again there, where the group takes it as the task's crash.
///
/// On a thread of the pool itself (a group inside a `par_iter` lambda) the
/// body runs where it is started: a job queued there would sit in that
/// thread's own deque while the thread waits for it.
pub fn on_pool<T: Send + 'static>(body: impl FnOnce() -> T + Send + 'static) -> OnPool<T> {
    let landing = std::sync::Arc::new(crate::rt::sync::Mutex::new(Landing {
        value: None,
        waker: None,
    }));
    if rayon::current_thread_index().is_some() || one_user_thread() {
        let value = in_place(body);
        locked(&landing).value = Some(value);
        return OnPool { landing };
    }
    // The starter's text goes out first, so the body's follows it
    // (ADR-output-buffering-v1 D3.4, as for a child process).
    crate::io::out_point();
    let budget = task_block::budget_of_running();
    let theirs = landing.clone();
    let flight = InFlight::started();
    spawn_on_pool(move || {
        let value = pooled(budget, body);
        let waker = {
            let mut held = locked(&theirs);
            held.value = Some(value);
            held.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        drop(flight);
    });
    OnPool { landing }
}

/// **A body of [`on_pool`] or [`on_pool_lent`] run where it is started.**
/// On a thread of the pool it runs in the block of the piece around it, as
/// before. At one user thread (ADR-threads-v3 D6) it runs as [`pooled`]
/// runs it on a pool thread: as a task's, in a block of its task's budget
/// (ADR-327 D13, D15), its value with what it still holds outside, so it
/// is charged as it is at every other `user-pool` setting. In the task's
/// own block instead, whose one segment its future already took, a list of
/// half the budget was over it (#3148).
fn in_place<T>(body: impl FnOnce() -> T) -> Result<(T, usize), PoolCrash> {
    if rayon::current_thread_index().is_some() {
        return crate::rt::caught(body)
            .map(|value| (value, 0))
            .map_err(|crash| (crash, SITE.with(|held| held.borrow().clone())));
    }
    pooled(task_block::budget_of_running(), body)
}

/// A task's crash and the site the hook named for it on the thread it ran.
type PoolCrash = (Box<dyn std::any::Any + Send>, String);

/// Runs a body of [`on_pool`] as a task's ([`in_a_task`]), in a block of
/// the task's `budget` where it had one (ADR-327 D13, D15): a full block
/// unwinds it as `task::OverBudget`. Its value comes with what it still holds
/// outside (D9), which the task's block takes over where it is waited for; a
/// panic in it is caught with the site the hook named.
fn pooled<T>(budget: Option<usize>, body: impl FnOnce() -> T) -> Result<(T, usize), PoolCrash> {
    let block = budget.map(crate::block::Block::with_budget);
    let _block = block.as_ref().map(crate::block::enter);
    let _task = InATask::enter();
    let ended = crate::rt::caught(body)
        .map(|value| (value, crate::block::leftover()))
        .map_err(|crash| (crash, SITE.with(|held| held.borrow().clone())));
    // **What it printed goes out before its value lands** (ADR-output-
    // buffering-v1 D3.6): the group prints after it on another thread.
    crate::io::out_point();
    ended
}

/// Where a task of [`on_pool`] leaves its value, and who to wake for it.
struct Landing<T> {
    value: Option<Result<(T, usize), PoolCrash>>,
    waker: Option<std::task::Waker>,
}

/// The value of a task of [`on_pool`], once it has ended.
pub struct OnPool<T> {
    landing: std::sync::Arc<crate::rt::sync::Mutex<Landing<T>>>,
}

impl<T> std::future::Future for OnPool<T> {
    type Output = T;

    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<T> {
        let mut held = locked(&self.landing);
        match held.value.take() {
            Some(Ok((value, held_outside))) => {
                drop(held);
                if !crate::block::take_over(held_outside) {
                    crate::block::full()
                }
                std::task::Poll::Ready(value)
            }
            Some(Err((crash, site))) => {
                drop(held);
                panicked_at(site);
                std::panic::resume_unwind(crash)
            }
            None => {
                held.waker = Some(cx.waker().clone());
                std::task::Poll::Pending
            }
        }
    }
}

/// **A child task that never pauses and borrows from the main line, on the
/// pool from its start**
/// ([ADR-async-v7](../../../docs/specification/adr/adr-async-v7.md) D20,
/// #3042): at a `user-pool` above 1 the lowering hands it here where it
/// reads the main line's values in place, and only where no statement from
/// its start to its first use pauses (the stretch the task runs beside). Its
/// value arrives as a future like [`on_pool`]'s. Its body comes with the
/// lifetime of what it borrows erased (`joined::erase_sent`, ADR-218), and
/// this handle upholds that erase: dropped before the task ended (a crash of
/// the main line inside the stretch, a cancel), it waits for it, so no
/// borrowed value is gone while the task still reads it.
pub fn on_pool_lent<T: Send + 'static>(body: crate::joined::Sent<T>) -> OnPoolLent<T> {
    let lent = std::sync::Arc::new(Lent {
        landing: crate::rt::sync::Mutex::new(LentLanding {
            value: None,
            waker: None,
            done: false,
        }),
        ended: crate::rt::sync::Condvar::new(),
    });
    if rayon::current_thread_index().is_some() || one_user_thread() {
        let value = in_place(body);
        let mut held = locked(&lent.landing);
        held.value = Some(value);
        held.done = true;
        drop(held);
        return OnPoolLent { lent };
    }
    // The starter's text goes out first, so the body's follows it
    // (ADR-output-buffering-v1 D3.4, as for a child process).
    crate::io::out_point();
    let budget = task_block::budget_of_running();
    let theirs = lent.clone();
    let flight = InFlight::started();
    spawn_on_pool(move || {
        let value = pooled(budget, body);
        let waker = {
            let mut held = locked(&theirs.landing);
            held.value = Some(value);
            held.done = true;
            theirs.ended.notify_all();
            held.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
        drop(flight);
    });
    OnPoolLent { lent }
}

/// Where a task of [`on_pool_lent`] leaves its value, and whether it ended.
struct LentLanding<T> {
    value: Option<Result<(T, usize), PoolCrash>>,
    waker: Option<std::task::Waker>,
    done: bool,
}

/// A task of [`on_pool_lent`]'s landing and the signal of its end.
struct Lent<T> {
    landing: crate::rt::sync::Mutex<LentLanding<T>>,
    ended: crate::rt::sync::Condvar,
}

/// The value of a task of [`on_pool_lent`], once it has ended.
pub struct OnPoolLent<T> {
    lent: std::sync::Arc<Lent<T>>,
}

impl<T> std::future::Future for OnPoolLent<T> {
    type Output = T;

    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<T> {
        let mut held = locked(&self.lent.landing);
        match held.value.take() {
            Some(Ok((value, held_outside))) => {
                drop(held);
                if !crate::block::take_over(held_outside) {
                    crate::block::full()
                }
                std::task::Poll::Ready(value)
            }
            Some(Err((crash, site))) => {
                drop(held);
                panicked_at(site);
                std::panic::resume_unwind(crash)
            }
            None => {
                held.waker = Some(cx.waker().clone());
                std::task::Poll::Pending
            }
        }
    }
}

impl<T> Drop for OnPoolLent<T> {
    fn drop(&mut self) {
        let mut held = locked(&self.lent.landing);
        while !held.done {
            held = self
                .lent
                .ended
                .wait(held)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        let rest = held.value.take();
        drop(held);
        drop(rest);
    }
}

/// A scope's lock: a task that panicked holding it changed nothing it guards.
fn locked<T>(held: &crate::rt::sync::Mutex<T>) -> crate::rt::sync::MutexGuard<'_, T> {
    held.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// One task of a scope, its panic caught at its edge as a task's is (ADR-net-serve-v1 D12).
fn caught(body: impl FnOnce()) -> Result<(), Crashed> {
    let _inside = InATask::enter();
    crate::rt::caught(body).map_err(Crashed::of)
}
