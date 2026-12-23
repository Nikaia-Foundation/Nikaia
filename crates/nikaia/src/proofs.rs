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

/// `run` in the file [`with_units`] names at place `at`, or as it is where
/// it names none.
pub fn in_unit<R>(at: usize, run: impl FnOnce() -> R) -> R {
    let units = UNITS.with(|held| held.borrow().clone());
    match units.get(at) {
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
    let theirs = orchestrator::cache::Layout::resolve(path);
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
    let theirs = orchestrator::cache::Layout::resolve(path);
    let book = match theirs.in_project {
        true => Book::read(&theirs.root),
        false => Book::default(),
    };
    with_book(book, || in_file(path, source, run)).0
}

/// `run` with every question it asks placed in the function `name`, whose
/// declaration starts at byte `at` of the file.
pub fn in_function<R>(name: &str, at: usize, run: impl FnOnce() -> R) -> R {
    let outer = THREAD.with(|t| {
        let mut t = t.borrow_mut();
        let name = t.function.replace(name.to_text());
        (name, std::mem::replace(&mut t.function_at, at as i64))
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
/// depend on the cache, not only on the sources.
pub fn apart<R>(run: impl FnOnce() -> R) -> R {
    let outer = THREAD.with(|t| std::mem::replace(&mut *t.borrow_mut(), answers::proofs_thread()));
    let out = run();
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
pub fn in_parallel<T: Send>(
    order: &[usize],
    threads: Option<usize>,
    work: impl Fn(usize) -> T + Sync,
) -> Vec<T> {
    in_parallel_deep(order, threads, false, work)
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
    let carried = crate::comptime_run::carried();
    // At one thread the work runs here, and counts here already.
    let here = std::thread::current().id();
    let done = crate::sysroot::in_parallel_deep(order, threads, deep, |at| {
        let before = crate::prove::thread_counts();
        let (result, part) = carried.within(|| {
            with_held_units(units.clone(), || match &shared {
                Some(shared) => {
                    // The copy shares the shelf `shared` reads beneath it,
                    // and starts empty itself (#4173).
                    let (result, mut part) = with_book(Book(shared.clone()), || work(at));
                    // Only what it found is held until every item is done.
                    answers::proofs_book_found(&mut part.0);
                    (result, Some(part))
                }
                None => (work(at), None),
            })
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
/// ADR-369 D4 as amended on 2026-12-16).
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

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use nikaia_std::block::names::{format, vec};

    /// Two questions only the search answers (ADR-prover-graph-v1 D6,
    /// #4428): Fourier-Motzkin and the fast paths decide neither, so both are
    /// searched and recorded. Twelve numbers, each 1 or -1, never sum to 1:
    /// proved. A number that leaves 3 by 7 and 5 by 11 can stay at most 1000
    /// (38 does): refuted, by a model only an integer search finds.
    fn ask_two() {
        let mut a = TermArena::empty();
        let (one, minus, zero) = (a.int(1), a.int(-1), a.int(0));
        let mut facts = vec![];
        let mut sum = zero;
        for k in 0..PARITY {
            let x = a.var(&format!("x{k}"));
            let (up, down) = (a.equal(x, one), a.equal(x, minus));
            facts.push(a.or(vec![up, down]));
            sum = a.add(sum, x);
        }
        let goal = a.unequal(sum, one);
        assert_eq!(ask(&a, &facts, goal), Asked::Proved);
        let x = a.var("x");
        let mut rests = vec![];
        for (m, r) in REMAINDERS {
            let (q, mk, rk) = (a.quot(x, m), a.int(m), a.int(r));
            let back = a.mul(mk, q);
            let left = a.sub(x, rk);
            rests.push(a.equal(back, left));
        }
        let limit = a.int(1000);
        let beyond = a.gt(x, limit);
        let Asked::Refuted(model) = ask(&a, &rests, beyond) else {
            panic!("38 leaves 3 by 7 and 5 by 11");
        };
        let x = *model.values.get("x").expect("the model names x");
        assert!(
            x <= 1000 && REMAINDERS.iter().all(|&(m, r)| x.rem_euclid(m) == r),
            "a model that holds: {model:?}"
        );
    }

    const REMAINDERS: [(i64, i64); 2] = [(7, 3), (11, 5)];
    const PARITY: i64 = 12;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("nikaia-proofs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    /// **D21**: what is missing is searched and recorded; **D4**: a second
    /// build with the file searches nothing.
    #[test]
    fn a_recorded_answer_is_read_and_not_searched_again() {
        let ((), first) = with_book(Book::default(), ask_two);
        assert_eq!((first.searched, first.len()), (2, 2));
        let dir = scratch("read");
        first.write(&dir).expect("written");
        let ((), second) = with_book(Book::read(&dir), ask_two);
        assert_eq!(second.searched, 0);
        assert_eq!(
            answers::proofs_book_render(&second),
            answers::proofs_book_render(&first)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **D20**: an entry that does not check counts as missing - searched
    /// again and written right - and an entry nothing asked is gone.
    #[test]
    fn a_wrong_entry_is_searched_again_and_an_unasked_one_dropped() {
        let ((), first) = with_book(Book::default(), ask_two);
        let dir = scratch("wrong");
        first.write(&dir).expect("written");
        let text = std::fs::read_to_string(dir.join(FILE)).expect("the file");
        assert!(
            text.contains(" refuted ") && text.contains(" proved "),
            "a refuted and a proved entry: {text}"
        );
        let broken = text
            .lines()
            .map(|line| match line.split_once(' ') {
                Some((key, answer)) if answer.starts_with("refuted ") => {
                    format!("{key} refuted v0=39\n")
                }
                Some((key, answer)) if answer.starts_with("proved ") => {
                    format!("{key} proved R(h9)\n")
                }
                _ => format!("{line}\n"),
            })
            .collect::<String>()
            + &format!("{} proved R(h0)\n", "0".repeat(40));
        std::fs::write(dir.join(FILE), broken).expect("rewritten");
        let ((), again) = with_book(Book::read(&dir), ask_two);
        assert_eq!(again.searched, 2);
        assert_eq!(
            answers::proofs_book_render(&again),
            answers::proofs_book_render(&first)
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// **ADR-prover-loops-v1 D4**: a loop's place is its line and column, read back to
    /// the same byte; one past its line's end is nothing.
    #[test]
    fn a_loop_place_reads_back_to_its_byte() {
        let source = "fn f() {\n    while x {\n    }\n}\n";
        let at = source.find("while").expect("the loop");
        assert_eq!(answers::proofs_place_of(at as i64, source), "2:5");
        assert_eq!(answers::proofs_byte_of("2:5", source), Some(at as i64));
        assert_eq!(answers::proofs_byte_of("2:40", source), None);
        assert_eq!(answers::proofs_byte_of("9:1", source), None);
    }

    /// Outside a build nothing is recorded, and the answer is the same.
    #[test]
    fn without_a_book_a_question_is_searched() {
        ask_two();
    }

    /// **D22**: a searched question keeps where it was asked - the file, and
    /// the function with its line where the asker said it.
    #[test]
    fn a_searched_question_keeps_its_place() {
        let root = Path::new("/p");
        let source = "// one\nfn f() {}\n";
        let ((), book) = with_book(Book::default(), || {
            in_file(&root.join("src/a.nika"), source, || {
                in_function("f", source.find("fn").expect("the fn"), ask_two)
            })
        });
        let shown: Vec<String> = book
            .searched_at
            .iter()
            .map(|p| super::shown(p, root))
            .collect();
        assert_eq!(shown, ["src/a.nika:2, in `f`"]);
        let ((), book) = with_book(Book::default(), ask_two);
        let shown: Vec<String> = book
            .searched_at
            .iter()
            .map(|p| super::shown(p, root))
            .collect();
        assert_eq!(shown, ["a place the compiler did not name"]);
    }
}
