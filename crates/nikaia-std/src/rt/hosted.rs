//! **The executor on `wasm32-unknown`, driven from the host's event loop**
//! (#4292, ADR-284 D24 and D25, ADR-055 D3).
//!
//! A native library's `_async` entry runs its call on a thread of its own,
//! whose executor parks until a completion or its nearest timer. This target
//! has one thread and no park: the host is the module's I/O worker
//! (supervisor, #4292). So an entry point's `_async` hands its future to
//! [`spawn`], which polls it on the calling thread until it pauses and
//! returns. Where a native executor would park until a time, [`run`] asks the
//! host for a timer instead (`env.nikaia_timer(id, millis)`); the `.js`
//! answers with `setTimeout` and the export `<prefix>_wake(id)`, which is
//! [`wake`]: every task is polled again. A task that finishes calls its
//! `done` itself, as the last thing its future does.
//!
//! Every future of this runtime stores no waker (`rt::timer`), so a round
//! polls every task with a waker that does nothing, as `exec::block_on`'s
//! own rounds do; a cancel (`_cancel`) is seen at the task's next poll, which
//! the `.js` asks for with `_wake(0)`.

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Waker};

type Task = Pin<Box<dyn Future<Output = ()>>>;

thread_local! {
    /// The tasks that paused, polled again at every [`wake`].
    static TASKS: RefCell<Vec<Task>> = const { RefCell::new(Vec::new()) };
    /// Whether [`run`] is on the stack: a `spawn` or `wake` reached from a
    /// task (a host callback that calls back in) asks for one more round
    /// instead of polling a task inside its own poll.
    static RUNNING: Cell<bool> = const { Cell::new(false) };
    /// One more round was asked for while [`run`] was polling.
    static AGAIN: Cell<bool> = const { Cell::new(false) };
    /// The host timer asked for last and not yet fired: its id and the
    /// reading of `host_clock::monotonic()` it is due at.
    static ARMED: Cell<Option<(i32, f64)>> = const { Cell::new(None) };
    /// The id of the last host timer asked for.
    static NEXT: Cell<i32> = const { Cell::new(0) };
}

/// **Start a task**: poll it on the calling thread until it pauses, and
/// keep it for the host's [`wake`] if it does.
pub fn spawn(task: impl Future<Output = ()> + 'static) {
    TASKS.with(|tasks| tasks.borrow_mut().push(Box::pin(task)));
    run();
}

/// **The host's timer `id` fired, or a cancel wants its task polled** (`id`
/// 0): poll every task once more.
pub fn wake(id: i32) {
    ARMED.with(|armed| {
        if armed.get().is_some_and(|(at, _)| at == id) {
            armed.set(None);
        }
    });
    run();
}

/// Poll every task until each pauses or finishes, then ask the host for a
/// timer to the nearest time one of them is waiting for.
fn run() {
    if RUNNING.with(|running| running.replace(true)) {
        AGAIN.with(|again| again.set(true));
        return;
    }
    let mut context = Context::from_waker(Waker::noop());
    loop {
        AGAIN.with(|again| again.set(false));
        let mut polled = TASKS.with(|tasks| std::mem::take(&mut *tasks.borrow_mut()));
        polled.retain_mut(|task| task.as_mut().poll(&mut context).is_pending());
        let left = TASKS.with(|tasks| {
            let mut tasks = tasks.borrow_mut();
            polled.append(&mut tasks);
            *tasks = polled;
            tasks.len()
        });
        let due = super::timer::taken_host();
        if AGAIN.with(Cell::get) {
            continue;
        }
        if left == 0 {
            break;
        }
        let Some(due) = due else { break };
        let wait = due - host_clock::monotonic();
        if wait <= 0.0 {
            continue;
        }
        arm(due, wait);
        break;
    }
    RUNNING.with(|running| running.set(false));
}

/// Ask the host for a timer due at `due`, unless one already armed fires
/// no later.
fn arm(due: f64, wait: f64) {
    if ARMED.with(Cell::get).is_some_and(|(_, at)| at <= due) {
        return;
    }
    let id = NEXT.with(|next| {
        let id = next.get().wrapping_add(1).max(1);
        next.set(id);
        id
    });
    ARMED.with(|armed| armed.set(Some((id, due))));
    host_clock::timer(id, wait);
}
