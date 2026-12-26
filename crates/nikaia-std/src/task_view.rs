//! **A program's view of its tasks** ([ADR-tasks-view-v1](../../../docs/specification/adr/adr-tasks-view-v1.md)),
//! compiled only where `[build] task-view = "yes"` turns the feature on.
//!
//! * A record per task (D2): its number, the task that started it, its
//!   function and where it started, when. [`tracked`] makes one where a task
//!   is made and enters it around each poll of it.
//! * Before each pause the emitter writes the place it waits at (D3):
//!   `f().waits_at(&Place { .. })`. The innermost pause that does not finish
//!   at once is the one recorded, with relaxed atomics, no lock.
//! * `SIGQUIT` (D4) wakes one thread, which reads the records and writes
//!   the dump `runtime/task_view.nika` makes of them to
//!   `nikaia-tasks-PID.txt` in the temporary directory, and one line on
//!   standard error naming it (D5). The program keeps running.

use crate::rt::sync::Mutex;
use std::cell::RefCell;
use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use quit_signal::Slot;

/// **A place in the generated program** (D3): the call waited in, or the
/// function a task runs, and the generated file and line, which the abort
/// table maps to the `.nika` file and line. The emitter writes it as a
/// constant, so each is a `&'static` of its own.
#[derive(Debug)]
pub struct Place {
    pub call: &'static str,
    pub file: &'static str,
    pub line: u32,
}

/// One task's record (D2).
struct Record {
    id: u64,
    parent: u64,
    /// Its function and where it started, written by its first poll.
    named: Slot<Place>,
    started: u64,
    /// Where it waits now, and since when; empty while it runs.
    wait: Slot<Place>,
    since: AtomicU64,
}

/// What the dump needs once: the abort table, the start of time, the
/// records of the tasks alive.
struct View {
    places: &'static crate::abort::Places,
    epoch: Instant,
    next: AtomicU64,
    records: Mutex<Vec<Arc<Record>>>,
}

static VIEW: OnceLock<View> = OnceLock::new();

thread_local! {
    /// The record of the task this thread polls now.
    static CURRENT: RefCell<Option<Arc<Record>>> = const { RefCell::new(None) };
}

fn now(view: &View) -> u64 {
    u64::try_from(view.epoch.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// **A task's record, alive as long as the task** (D2): made where the task
/// is made, its starter the task polled there; gone from the dump when the
/// task ends.
struct Task {
    record: Option<Arc<Record>>,
}

impl Task {
    fn start(named: Option<&'static Place>) -> Task {
        let Some(view) = VIEW.get() else {
            return Task { record: None };
        };
        let parent = CURRENT.with(|current| current.borrow().as_ref().map_or(0, |r| r.id));
        let record = Arc::new(Record {
            id: view.next.fetch_add(1, Ordering::Relaxed),
            parent,
            named: Slot::empty(),
            started: now(view),
            wait: Slot::empty(),
            since: AtomicU64::new(0),
        });
        record.named.set(named);
        if let Ok(mut records) = view.records.lock() {
            records.push(record.clone());
        }
        Task {
            record: Some(record),
        }
    }

    /// Polls `inner` as this task: its pauses are recorded on it.
    fn poll<F: Future>(
        &self,
        inner: std::pin::Pin<&mut F>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<F::Output> {
        let previous = CURRENT.with(|current| current.replace(self.record.clone()));
        let polled = inner.poll(cx);
        CURRENT.with(|current| *current.borrow_mut() = previous);
        polled
    }
}

impl Drop for Task {
    fn drop(&mut self) {
        let (Some(record), Some(view)) = (self.record.take(), VIEW.get()) else {
            return;
        };
        if let Ok(mut records) = view.records.lock() {
            records.retain(|kept| !Arc::ptr_eq(kept, &record));
        }
    }
}

/// **The record of the task polled now, carried to another thread**
/// (D2): a task moved whole to the pool (`task::moved`) is polled on a pool
/// thread, where this thread's record is not current; its polls enter the
/// record carried from where it was moved.
pub struct Carried(Option<Arc<Record>>);

/// The record of the task polled now, to carry with it.
pub fn carried() -> Carried {
    Carried(CURRENT.with(|current| current.borrow().clone()))
}

/// The carried record entered, until dropped.
pub struct Entered(Option<Option<Arc<Record>>>);

impl Carried {
    /// Makes the carried record the current one on this thread for a poll.
    pub fn enter(&self) -> Entered {
        match &self.0 {
            None => Entered(None),
            Some(record) => Entered(Some(
                CURRENT.with(|current| current.replace(Some(record.clone()))),
            )),
        }
    }
}

impl Drop for Entered {
    fn drop(&mut self) {
        if let Some(previous) = self.0.take() {
            CURRENT.with(|current| *current.borrow_mut() = previous);
        }
    }
}

/// **`fut` as a task of its own** (D2): its record is made now, its starter
/// the task polled here.
pub fn tracked<F: Future>(fut: F) -> impl Future<Output = F::Output> {
    let task = Task::start(None);
    async move {
        let mut fut = std::pin::pin!(fut);
        std::future::poll_fn(|cx| task.poll(fut.as_mut(), cx)).await
    }
}

/// **The function a task runs, and where it started** (D2): the emitter
/// writes it first in a pausing task's body.
pub fn named(place: &'static Place) {
    CURRENT.with(|current| {
        if let Some(record) = current.borrow().as_ref()
            && record.named.get().is_none()
        {
            record.named.set(Some(place));
        }
    });
}

/// **`main` as the first task** (D2), and the handler installed (D4): the
/// emitted `fn main` runs its body through it.
pub fn main<F: Future>(
    places: &'static crate::abort::Places,
    place: &'static Place,
    body: F,
) -> impl Future<Output = F::Output> {
    let installed = VIEW.set(View {
        places,
        epoch: Instant::now(),
        next: AtomicU64::new(1),
        records: Mutex::new(Vec::new()),
    });
    if installed.is_ok() {
        listen();
    }
    let task = Task::start(Some(place));
    async move {
        let mut body = std::pin::pin!(body);
        std::future::poll_fn(|cx| task.poll(body.as_mut(), cx)).await
    }
}

/// Records where the task polled now waits, where `pending`, and that it
/// runs again otherwise.
fn waits(place: &'static Place, pending: bool) {
    CURRENT.with(|current| {
        let current = current.borrow();
        let Some(record) = current.as_ref() else {
            return;
        };
        if !pending {
            record.wait.set(None);
        } else if record.wait.get().is_none() {
            if let Some(view) = VIEW.get() {
                record.since.store(now(view), Ordering::Relaxed);
            }
            record.wait.set(Some(place));
        }
    });
}

/// **The place before a pause** (D3): `f().waits_at(&place)`.
pub trait WaitsAt: Future + Sized {
    fn waits_at(self, place: &'static Place) -> Waiting<Self> {
        Waiting {
            inner: Box::pin(self),
            place,
        }
    }
}

/// A pause with its place: each poll records whether the task waits there.
/// Boxed, so it is polled without a projection of the pin; only a program
/// built with the view pays for the box.
pub struct Waiting<F> {
    inner: std::pin::Pin<Box<F>>,
    place: &'static Place,
}

impl<F: Future> Future for Waiting<F> {
    type Output = F::Output;

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<F::Output> {
        let place = self.place;
        let polled = self.inner.as_mut().poll(cx);
        waits(place, polled.is_pending());
        polled
    }
}

impl<F: Future> WaitsAt for F {}

/// The `.nika` file and line of a generated place: its own line in the
/// abort table, else the nearest one before it; `""` for a place with no
/// file, `main`'s start.
fn shown(places: &crate::abort::Places, place: &Place) -> String {
    if place.file.is_empty() {
        return String::new();
    }
    let mut line = place.line;
    while line > 0 && line + 40 > place.line {
        if let Some((file, at)) = crate::abort::find(places, place.file, line) {
            return format!("{file}:{at}");
        }
        line -= 1;
    }
    format!("{}:{}", place.file, place.line)
}

/// **The dump** (D5): the records read now, made into text in Nikaia.
fn dump(view: &View) -> String {
    let at = now(view);
    let records: Vec<Arc<Record>> = match view.records.lock() {
        Ok(records) => records.clone(),
        Err(_) => Vec::new(),
    };
    let ms = |nanos: u64| i64::try_from(nanos / 1_000_000).unwrap_or(i64::MAX);
    let seen: Vec<crate::runtime::TaskSeen> = records
        .iter()
        .map(|record| {
            let named = record.named.get();
            let wait = record.wait.get();
            crate::runtime::TaskSeen {
                id: i64::try_from(record.id).unwrap_or(i64::MAX),
                parent: i64::try_from(record.parent).unwrap_or(i64::MAX),
                function: named.map_or("async", |place| place.call).into(),
                started: named
                    .map_or_else(String::new, |place| shown(view.places, place))
                    .into(),
                ran_ms: ms(at.saturating_sub(record.started)),
                wait: wait
                    .map_or_else(String::new, |place| shown(view.places, place))
                    .into(),
                call: wait.map_or("", |place| place.call).into(),
                waited_ms: ms(at.saturating_sub(record.since.load(Ordering::Relaxed))),
            }
        })
        .collect();
    crate::runtime::tasks_dump(&seen, i64::from(std::process::id())).into()
}

/// **The thread `SIGQUIT` wakes** (D4, D5): it writes the dump to the file
/// and names the file on standard error; the program runs on. Not under
/// `cfg(kani)`, which starts no OS thread (ADR-proof-kani-v1 D4 amendment 5).
#[cfg(not(kani))]
fn listen() {
    let Ok(quit) = quit_signal::Quit::install() else {
        return;
    };
    let _ = std::thread::Builder::new()
        .name("nikaia-task-view".to_string())
        .spawn(move || {
            while quit.wait().is_ok() {
                let Some(view) = VIEW.get() else {
                    return;
                };
                let path =
                    std::env::temp_dir().join(format!("nikaia-tasks-{}.txt", std::process::id()));
                // Written beside and renamed, so a reader never sees half.
                let beside = path.with_extension("txt.part");
                let written = std::fs::write(&beside, dump(view))
                    .and_then(|()| std::fs::rename(&beside, &path));
                match written {
                    Ok(()) => eprintln!("nikaia: the program's tasks are in {}", path.display()),
                    Err(error) => eprintln!(
                        "nikaia: could not write the program's tasks to {}: {error}",
                        path.display()
                    ),
                }
            }
        });
}

/// **No `SIGQUIT` thread under `cfg(kani)`** (ADR-proof-kani-v1 D4 amendment 5).
#[cfg(kani)]
fn listen() {}
