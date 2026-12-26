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
//!
//! **A file read or written is the host's too** (#4338): [`submit`] asks
//! for it through `env.nikaia_io` (`host-io`) and keeps an empty answer
//! under its id; the `.js` does the work over OPFS and calls the export
//! `<prefix>_io_done(id, status, at, len)`, which is [`io_done`]: the answer
//! is kept and every task is polled again, the way [`wake`] polls them.
//!
//! **What the module printed goes to the host before it returns** (#4380):
//! [`run`] ends in standard output's point, and an entry point that does not
//! pause holds a [`Returning`].

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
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
    /// The reads and writes asked of the host and not yet taken: `None`
    /// until the host answers (#4338).
    static FILES: RefCell<BTreeMap<i32, Option<std::io::Result<Vec<u8>>>>> =
        const { RefCell::new(BTreeMap::new()) };
    /// The id of the last read or write asked of the host.
    static NEXT_FILE: Cell<i32> = const { Cell::new(0) };
}

/// **A read or a write, asked of the host** (#4338): `kind` and `flags` as
/// `host_io::submit` takes them. Hands back the id [`taken`] answers under.
pub fn submit(kind: i32, path: &str, data: &[u8], flags: i32) -> i32 {
    let id = NEXT_FILE.with(|next| {
        let id = next.get().wrapping_add(1).max(1);
        next.set(id);
        id
    });
    FILES.with(|files| files.borrow_mut().insert(id, None));
    host_io::submit(id, kind, path.as_bytes(), data, flags);
    id
}

/// **The answer to the read or write `id`**, once the host gave it; `None`
/// while it has not. Taken once: the id is forgotten with it.
pub fn taken(id: i32) -> Option<std::io::Result<Vec<u8>>> {
    FILES.with(|files| {
        let mut files = files.borrow_mut();
        let done = files.get_mut(&id)?.take()?;
        files.remove(&id);
        Some(done)
    })
}

/// **A read or write nobody waits for any more** (its future was dropped):
/// its answer, when it comes, is let go.
pub fn forget(id: i32) {
    FILES.with(|files| files.borrow_mut().remove(&id));
}

/// **The host finished the read or write `id`** (#4338): `status` 0, or a
/// WASI errno (`host_io::NOT_FOUND`, `PERMISSION`, `EXISTS`; any other is a
/// failure of the host's own), and a read's bytes, which the generated
/// `_io_done` took over from the host's `_alloc(len, 1)` (ADR-218: the
/// pointer is the generated code's, not `std`'s). Every task is polled again.
pub fn io_done(id: i32, status: i32, bytes: Vec<u8>) {
    let done = match status {
        host_io::OK => Ok(bytes),
        host_io::NOT_FOUND => Err(std::io::ErrorKind::NotFound.into()),
        host_io::PERMISSION => Err(std::io::ErrorKind::PermissionDenied.into()),
        host_io::EXISTS => Err(std::io::ErrorKind::AlreadyExists.into()),
        other => Err(std::io::Error::other(format!(
            "the host's storage failed (status {other})"
        ))),
    };
    FILES.with(|files| {
        if let Some(slot) = files.borrow_mut().get_mut(&id) {
            *slot = Some(done);
        }
    });
    run();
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
    // Every task paused or finished: what they printed goes to the host
    // before the call returns to it (#4380, ADR-output-buffering-v1's point
    // "before the program waits").
    crate::io::out_point();
}

/// **An entry point's return** (#4380): standard output is emptied when it
/// is dropped, so what the call printed reaches the host before the call
/// returns to it (ADR-output-buffering-v1's point "before the program
/// waits"). The `.js` writes the rest of a line then. Every entry point of a
/// `wasm32-unknown` library that does not pause holds one; a pausing one
/// ends in [`run`], which empties it too.
pub struct Returning;

impl Drop for Returning {
    fn drop(&mut self) {
        crate::io::out_point();
    }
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
