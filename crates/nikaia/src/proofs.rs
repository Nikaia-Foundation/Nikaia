#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/proofs.rs
//
// **`nikaia.proofs`: what a build uses is the recorded answer**
// ([ADR-270](../../docs/specification/adr/adr-270.md) D4, D19-D21, #448).
//
// The book, the questions and their answers are `proofs_answers.nika`'s. What
// stays here is the thread they live on: a build's check and lowering run on
// one thread, and [`with_book`], [`in_file`] and [`in_function`] open what
// every [`ask`] on it sees, around a closure. Outside a book - a test,
// `nikaia lower` of a loose file - [`ask`] searches and records nothing.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nikaia_compiler::check_steps::{CheckProving, CheckSteps, CheckWalked, CheckWalks};
use nikaia_compiler::logic::prover_arena::TermArena;
use nikaia_compiler::proofs_answers::{self as answers, ProofsBook, ProofsThread};
use nikaia_std::rt::exec::block_on;

pub use nikaia_compiler::proofs_answers::{
    PROOFS_FILE as FILE, ProofsAsked as Asked, ProofsSoFar as AskedSoFar,
};

/// The answers a build reads and writes (`ProofsBook`), with the file's I/O.
#[derive(Debug, Clone)]
pub struct Book(ProofsBook);

impl Default for Book {
    fn default() -> Self {
        Book(answers::proofs_book_empty())
    }
}

impl std::ops::Deref for Book {
    type Target = ProofsBook;
    fn deref(&self) -> &ProofsBook {
        &self.0
    }
}

impl Book {
    /// The book `root`'s `nikaia.proofs` holds, or an empty one.
    pub fn read(root: &Path) -> Book {
        let mut book = block_on(answers::proofs_book_read(root));
        book.locked = LOCKED.load(std::sync::atomic::Ordering::Relaxed);
        book.search_unproved = SEARCH_UNPROVED.load(std::sync::atomic::Ordering::Relaxed);
        Book(book)
    }

    /// The book `root`'s `nikaia.proofs` holds, read for a consumer's build
    /// of the package (D23, #4231): what it writes keeps what the file held.
    pub fn read_held(root: &Path) -> Book {
        let mut book = block_on(answers::proofs_book_read_held(root));
        book.locked = LOCKED.load(std::sync::atomic::Ordering::Relaxed);
        book.search_unproved = SEARCH_UNPROVED.load(std::sync::atomic::Ordering::Relaxed);
        Book(book)
    }

    /// Write the file and its long certificates under `root`, where they
    /// changed, whole or not at all, as the ledger beside it
    /// (`project::write_ledger`).
    pub fn write(&self, root: &Path) -> std::io::Result<()> {
        let whole =
            |path: &Path, text: &str| crate::comptime_run::write_if_changed(path, text).err();
        match answers::proofs_book_write(&self.0, root, &mut &whole) {
            None => Ok(()),
            Some(failed) => Err(std::io::Error::other(failed)),
        }
    }

    /// Whether `root` holds exactly the file this book would write (D22).
    pub fn as_recorded(&self, root: &Path) -> bool {
        block_on(answers::proofs_book_as_recorded(&self.0, root))
    }

    /// How many entries the file would hold.
    pub fn len(&self) -> usize {
        answers::proofs_book_len(&self.0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// **Whether this build is `--locked`** (D19 as amended on #2977): a value
/// the command line hands through to every book [`Book::read`] opens
/// (ADR-platform-layer-v1).
static LOCKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Open the books after this as `--locked` builds' or not.
pub fn set_locked(locked: bool) {
    LOCKED.store(locked, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the books opened after this are `--locked` builds'.
pub fn locked() -> bool {
    LOCKED.load(std::sync::atomic::Ordering::Relaxed)
}

/// **Whether this build is `--search-unproved`** (D19 as amended on
/// 2026-11-30): a value the command line hands through to every book
/// [`Book::read`] opens (ADR-platform-layer-v1).
static SEARCH_UNPROVED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Open the books after this as `--search-unproved` builds' or not.
pub fn set_search_unproved(on: bool) {
    SEARCH_UNPROVED.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the books opened after this are `--search-unproved` builds'.
pub fn searching_unproved() -> bool {
    SEARCH_UNPROVED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Where a searched question was asked (D22): the file, the line and the
/// function, shown relative to `root`.
pub fn shown(place: &(Option<String>, Option<i64>, Option<String>), root: &Path) -> String {
    answers::proofs_shown(place, root)
}

thread_local! {
    static THREAD: RefCell<ProofsThread> = RefCell::new(answers::proofs_thread());
    static UNITS: RefCell<std::sync::Arc<Vec<Unit>>> = RefCell::new(std::sync::Arc::default());
    static WALKS: RefCell<Option<Walks>> = const { RefCell::new(None) };
    static WORKER: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

/// **The checker's walks of one command** (ADR-check-walk-v1), one record
/// for all its workers: what stands in it is Nikaia's (`check_steps.nika`).
type Walks = std::sync::Arc<std::sync::Mutex<CheckWalks>>;

/// `run` with every walk recorded for the files of `folder`, and none where
/// there is no folder. The folder is made here and handed to the checker as
/// the root its files stay below (ADR-raw-sinks-1 D17, ADR-platform-layer-v1).
pub fn with_walks<R>(folder: Option<&str>, run: impl FnOnce() -> R) -> anyhow::Result<R> {
    let walks = match folder {
        Some(folder) => {
            let at = folder_made(folder, "the checker's way")?;
            Some(std::sync::Arc::new(std::sync::Mutex::new(
                CheckWalks::into(at),
            )))
        }
        None => None,
    };
    Ok(with_held_walks(walks, run))
}

/// `folder`, made where it is missing, as the root the files `of` a command
/// stay below (ADR-raw-sinks-1 D17, ADR-platform-layer-v1).
pub(crate) fn folder_made(folder: &str, of: &str) -> anyhow::Result<nikaia_std::fs::Root> {
    std::fs::create_dir_all(folder)
        .map_err(|e| anyhow::anyhow!("the folder {folder} for {of} could not be made: {e}"))?;
    Ok(nikaia_std::fs::Root::Dir(folder.into()))
}

/// `run` with the walks it makes left out of the record.
pub fn without_walks<R>(run: impl FnOnce() -> R) -> R {
    with_held_walks(None, run)
}

fn with_held_walks<R>(walks: Option<Walks>, run: impl FnOnce() -> R) -> R {
    let outer = WALKS.with(|held| held.replace(walks));
    let out = run();
    WALKS.with(|held| held.replace(outer));
    out
}

/// What `ask` answers of this thread's record, where walks are recorded.
fn of_walks<R>(ask: impl FnOnce(&mut CheckWalks) -> R) -> Option<R> {
    WALKS.with(|held| {
        held.borrow().as_ref().map(|walks| {
            ask(&mut walks
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()))
        })
    })
}

/// Whether walks are recorded here.
pub fn walks_asked() -> bool {
    WALKS.with(|held| held.borrow().is_some())
}

/// The walks recorded so far, taken out of the record.
pub fn walks_taken() -> CheckWalks {
    of_walks(|walks| {
        let next = CheckWalks::into(walks.at.clone());
        std::mem::replace(walks, next)
    })
    .unwrap_or_else(|| CheckWalks::into(nikaia_std::fs::Root::Anywhere))
}

/// `files`' walks written into the folder, where walks are recorded
/// (`CheckWalks::written`, ADR-check-walk-v1 D8).
pub(crate) fn walks_written(files: &[CheckWalked]) -> anyhow::Result<()> {
    of_walks(|walks| block_on(walks.written(files)))
        .transpose()
        .map(|_| ())
        .map_err(|e| anyhow::anyhow!("{e}"))
}

/// `walk.index`, written last (`CheckWalks::indexed`, ADR-check-walk-v1 D10).
pub(crate) fn walks_indexed() -> anyhow::Result<()> {
    of_walks(|walks| block_on(walks.indexed()))
        .transpose()
        .map(|_| ())
        .map_err(|e| anyhow::anyhow!("{e}"))
}

/// A walk begins: its place in the command's count, `None` where none is
/// recorded.
pub(crate) fn walk_begins() -> Option<i64> {
    of_walks(CheckWalks::counted)
}

/// The walk of `parsed` that began at `began` ends, its steps taken from
/// `made`.
pub(crate) fn walk_ends(
    parsed: &crate::parser::Parsed,
    made_for: &str,
    began: i64,
    made: &mut CheckSteps,
) {
    let made = std::mem::replace(made, CheckSteps::off());
    let worker = WORKER.with(|worker| worker.get());
    of_walks(|walks| walks.ended(walk_unit(parsed), made_for.to_text(), worker, began, made));
}

/// A pass of the prover over a body of `parsed` begins or ends
/// (`CheckWalks::passed`, ADR-check-walk-v1 D9); nothing where no walk is
/// recorded.
pub(crate) fn walk_passed(parsed: &crate::parser::Parsed, pass: &mut CheckProving) {
    let worker = WORKER.with(|worker| worker.get());
    of_walks(|walks| walks.passed(walk_unit(parsed), worker, &parsed.expr_spans, pass));
}

/// The number a walk names its file by: where the program holds it, which
/// does not move while a command runs.
pub(crate) fn walk_unit(parsed: &crate::parser::Parsed) -> i64 {
    std::ptr::from_ref(parsed) as usize as i64
}

/// The names a file's table holds, in its order (a platform call,
/// ADR-platform-layer-v1 D5: the table is `std`'s `parsing::InternerContext`).
pub(crate) fn interned(parsed: &crate::parser::Parsed) -> Vec<String> {
    let names = &parsed.interner;
    let one = |at| names.resolve(&nikaia_std::parsing::Symbol::from_index(at));
    (0..names.len() as u32)
        .map(|at| one(at).to_text())
        .collect()
}

/// This thread is worker `number` of the pass it was started for; the thread
/// that starts the workers, and one that runs alone in its place, is 0.
pub(crate) fn as_worker(number: i64) {
    WORKER.with(|worker| worker.set(number));
}

/// A file of the package [`with_units`] names, with its text and that
/// text's `sha256_hex`, worked out once on the first ask (#4127) and shared
/// by every worker of [`in_parallel`].
struct Unit {
    path: PathBuf,
    source: String,
    digest: std::sync::OnceLock<String>,
}

/// `run` with the files of a package named in order, so that a pass over
/// the package's units by their place ([`in_unit`]) asks each question in
/// its file.
pub fn with_units<R>(units: Vec<(PathBuf, String)>, run: impl FnOnce() -> R) -> R {
    let units = units
        .into_iter()
        .map(|(path, source)| Unit {
            path,
            source,
            digest: std::sync::OnceLock::new(),
        })
        .collect();
    with_held_units(std::sync::Arc::new(units), run)
}

/// [`with_units`] of units already held, their digests kept.
fn with_held_units<R>(units: std::sync::Arc<Vec<Unit>>, run: impl FnOnce() -> R) -> R {
    let outer = UNITS.with(|held| held.replace(units));
    let out = run();
    UNITS.with(|held| held.replace(outer));
    out
}

/// The files [`with_units`] names, in order, each with the `sha256_hex` of
/// its text, every text hashed once for all the asks (#4127).
pub fn units_digests_here() -> Vec<(PathBuf, String)> {
    let units = UNITS.with(|held| held.borrow().clone());
    units
        .iter()
        .map(|unit| {
            let digest = unit
                .digest
                .get_or_init(|| nikaia_std::hash::sha256_hex(unit.source.as_bytes()).to_text());
            (unit.path.clone(), digest.clone())
        })
        .collect()
}

/// The text of the file [`with_units`] names at place `at`, a value only the
/// host holds (ADR-platform-layer-v1 D5).
pub fn unit_text_here(at: i64) -> Option<String> {
    let at = usize::try_from(at).ok()?;
    UNITS.with(|held| held.borrow().get(at).map(|unit| unit.source.clone()))
}

/// `run` in the file [`with_units`] names at place `at`, or as it is where
/// it names none.
pub fn in_unit<R>(at: i64, run: impl FnOnce() -> R) -> R {
    let units = UNITS.with(|held| held.borrow().clone());
    match units.get(at as usize) {
        Some(unit) => in_file(&unit.path, &unit.source, run),
        None => run(),
    }
}

/// **The file this thread proves now** (#2897), its path as text, or `""`
/// where no placement is set: the bounds walk names it in its work log, a
/// value only the host holds (ADR-platform-layer-v1 D5).
pub fn file_here() -> String {
    THREAD.with(|t| {
        t.borrow()
            .at
            .file
            .as_ref()
            .map_or_else(String::new, |p| p.to_string_lossy().to_text())
    })
}

/// The file this thread proves now, its path and its text, both empty where
/// no placement is set (ADR-platform-layer-v1, #5216).
pub fn placed_here() -> (String, String) {
    let source = THREAD.with(|t| t.borrow().at.source.clone());
    (file_here(), source)
}

/// `run` with every question it asks placed in `path`, whose text is
/// `source`.
pub fn in_file<R>(path: &Path, source: &str, run: impl FnOnce() -> R) -> R {
    let here = answers::proofs_where(path, source);
    let outer = THREAD.with(|t| std::mem::replace(&mut t.borrow_mut().at, here));
    let out = run();
    THREAD.with(|t| t.borrow_mut().at = outer);
    out
}

/// `run` with the `nikaia.proofs` of the package `path` belongs to open,
/// and what it asks kept out of this build's book (D23): a dependency's
/// ledger is inferred from its own answers.
pub fn for_package<R>(path: &Path, run: impl FnOnce() -> R) -> R {
    let theirs = crate::manifest::layout_of(path);
    let book = match theirs.in_project {
        true => Book::read(&theirs.root),
        false => Book::default(),
    };
    with_book(book, run).0
}

/// **`run` for one file of the program**: its questions placed in `path`,
/// and - for a dependency's file - answered from that package's own
/// `nikaia.proofs` and kept out of this build's (D23).
pub fn for_unit<R>(path: &Path, source: &str, dependency: bool, run: impl FnOnce() -> R) -> R {
    if !dependency {
        return in_file(path, source, run);
    }
    let theirs = crate::manifest::layout_of(path);
    let book = match theirs.in_project {
        true => Book::read(&theirs.root),
        false => Book::default(),
    };
    with_book(book, || in_file(path, source, run)).0
}

/// `run` with every question it asks placed in the function `name`, whose
/// declaration starts at byte `at` of the file.
pub fn in_function<R>(name: &str, at: i64, run: impl FnOnce() -> R) -> R {
    let outer = THREAD.with(|t| {
        let mut t = t.borrow_mut();
        let name = t.function.replace(name.to_text());
        (name, std::mem::replace(&mut t.function_at, at))
    });
    let out = run();
    THREAD.with(|t| {
        let mut t = t.borrow_mut();
        (t.function, t.function_at) = outer;
    });
    out
}

/// `run` with `book` open for every [`ask`] on this thread, and the book as
/// it stands after.
pub fn with_book<R>(book: Book, run: impl FnOnce() -> R) -> (R, Book) {
    let outer = THREAD.with(|t| t.borrow_mut().book.replace(book.0));
    let out = run();
    let book = THREAD.with(|t| std::mem::replace(&mut t.borrow_mut().book, outer));
    (out, book.map(Book).unwrap_or_default())
}

/// **`run` with no book open and nothing of this thread's walk in sight**
/// (ADR-270 D4, D19, #3861): what it asks is searched and kept in no
/// book, and the walk this thread is in keeps its trail. A `comptime`'s
/// sub-program is proved so: it is walked only where its value is not in
/// the user cache, so what it asked in the build's book made the book
/// depend on the cache, not only on the sources. The checker's walks of it
/// are left out of `check --walk` for the same reason: they go over the
/// sub-program, not over a file.
pub fn apart<R>(run: impl FnOnce() -> R) -> R {
    let outer = THREAD.with(|t| std::mem::replace(&mut *t.borrow_mut(), answers::proofs_thread()));
    let out = without_walks(run);
    THREAD.with(|t| *t.borrow_mut() = outer);
    out
}

/// **[`crate::sysroot::in_parallel`] with the book open on every worker**
/// (ADR-270 D4): each item asks from a book that reads this thread's book,
/// copied once onto a shelf every item shares (#4173), in the
/// units [`with_units`] named here, and what the copies found and asked is
/// added to the book after.
///
/// **The rest of what the build set on this thread goes along** (#1949):
/// the build-time directory and recorded defaults
/// ([`crate::comptime_run::Carried`]), so a project's build proves on every
/// core as `lower-std` does; and what a worker counted
/// ([`crate::prove::claim_runs`]) is added to this thread's counts after.
pub fn in_parallel<T: Send>(order: &[i64], work: impl Fn(i64) -> T + Sync) -> Vec<T> {
    let order: Vec<usize> = order.iter().map(|at| *at as usize).collect();
    // A worker's own list runs on its thread: the cores are already taken.
    let threads = (WORKER.with(|w| w.get()) != 0).then_some(1);
    in_parallel_deep(&order, threads, false, |at| work(at as i64))
}

/// [`in_parallel`], where one worker of a lowering runs on a thread of the
/// big stack (`deep`, [`crate::sysroot::in_parallel_deep`]).
pub fn in_parallel_deep<T: Send>(
    order: &[usize],
    threads: Option<usize>,
    deep: bool,
    work: impl Fn(usize) -> T + Sync,
) -> Vec<T> {
    let shared = THREAD.with(|t| {
        t.borrow()
            .book
            .as_ref()
            .map(answers::proofs_book_for_worker)
    });
    let units = UNITS.with(|held| held.borrow().clone());
    let walks = WALKS.with(|held| held.borrow().clone());
    let carried = crate::comptime_run::carried();
    // At one thread the work runs here, and counts here already.
    let here = std::thread::current().id();
    let done = crate::sysroot::in_parallel_deep(order, threads, deep, |at| {
        let before = crate::prove::thread_counts();
        let (result, part) = carried.within(|| {
            let run = || match &shared {
                Some(shared) => {
                    // The copy shares the shelf `shared` reads beneath it,
                    // and starts empty itself (#4173).
                    let (result, mut part) = with_book(Book(shared.clone()), || work(at));
                    // Only what it found is held until every item is done.
                    answers::proofs_book_found(&mut part.0);
                    (result, Some(part))
                }
                None => (work(at), None),
            };
            with_held_walks(walks.clone(), || with_held_units(units.clone(), run))
        });
        let after = crate::prove::thread_counts();
        let counted = match std::thread::current().id() == here {
            true => (0, 0),
            false => (after.0 - before.0, after.1 - before.1),
        };
        (result, part, counted)
    });
    let mut out = Vec::with_capacity(done.len());
    THREAD.with(|t| {
        let mut t = t.borrow_mut();
        for (result, part, counted) in done {
            if let (Some(book), Some(part)) = (t.book.as_mut(), part) {
                answers::proofs_book_merge(book, &part.0);
            }
            crate::prove::add_thread_counts(counted);
            out.push(result);
        }
    });
    out
}

/// Whether the facts imply the goal, and if not, why not.
pub fn ask(arena: &TermArena, facts: &[i64], goal: i64) -> Asked {
    THREAD.with(|t| block_on(answers::proofs_ask(&mut t.borrow_mut(), arena, facts, goal)))
}

/// The invariants the book holds for the file being checked (ADR-prover-loops-v1 D4).
pub fn invariants_here() -> BTreeMap<i64, String> {
    THREAD.with(|t| answers::proofs_invariants_here(&t.borrow()))
}

/// Keep the invariants a walk of the file being checked used (ADR-prover-loops-v1 D4).
pub fn record_invariants(used: &BTreeMap<i64, String>) {
    THREAD.with(|t| answers::proofs_record_at(&mut t.borrow_mut(), used, ""));
}

/// The rules the book holds of the file's types (`proofs_rules_here`,
/// ADR-contracts-v1 D21 as amended on 2026-12-16).
pub fn rules_here() -> BTreeMap<String, String> {
    THREAD.with(|t| answers::proofs_rules_here(&t.borrow()))
}

/// A bounds walk's question (`proofs_ask_walk`, D19 as amended on #2977).
pub fn ask_walk(arena: &TermArena, facts: &[i64], goal: i64, how: i64) -> Asked {
    THREAD.with(|t| {
        block_on(answers::proofs_ask_walk(
            &mut t.borrow_mut(),
            arena,
            facts,
            goal,
            how,
        ))
    })
}

/// What a bounds walk's proof rests on, kept or read alone (`proofs_walked`).
pub fn walked(texts: &[String], how: i64) -> bool {
    THREAD.with(|t| answers::proofs_walked(&mut t.borrow_mut(), texts, how))
}

/// Whether a build's book is open on this thread.
pub fn book_open() -> bool {
    THREAD.with(|t| t.borrow().book.is_some())
}

/// What the open book has been asked so far.
pub fn asked_so_far() -> AskedSoFar {
    THREAD.with(|t| answers::proofs_asked_so_far(&t.borrow()))
}

/// What the open book was asked that it holds an answer for, as text
/// (`proofs_recorded`, #2931): what `lower-std` keeps beside a file's
/// lowering in its cache.
pub fn recorded() -> String {
    THREAD.with(|t| answers::proofs_recorded(&t.borrow()))
}

/// The questions `recorded` names marked asked in the open book, where it
/// holds every answer (`proofs_keep_recorded`, #2931).
pub fn keep_recorded(recorded: &str) -> bool {
    THREAD.with(|t| answers::proofs_keep_recorded(&mut t.borrow_mut(), recorded))
}

/// Forget what was asked after `before`: a walk that is repeated keeps only
/// what its repetition asks.
pub fn ask_again_from(before: &AskedSoFar) {
    THREAD.with(|t| answers::proofs_ask_again_from(&mut t.borrow_mut(), before));
}
