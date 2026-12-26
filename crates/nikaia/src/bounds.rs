//! **Which index checks a proof shows are not needed**
//! ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md)).
//!
//! An index into a list stops the program where it is outside (Part III A.2).
//! `--checks=proven-bounds-checks:<level>` drops that check where it is
//! **proved** that the position is inside, every time the index is reached -
//! never on a guess, so a program that passes the option means what it meant
//! without it (D2). Two levels:
//!
//! * **`basic`** (D3) reads one shape and asks no solver: `xs[k]` where `k` is
//!   the binding of an enclosing `for k in lo..<xs.len()`, `lo` is not
//!   negative, and nothing in the loop's body can change `xs`'s length.
//! * **`aggressive`** (D4) walks each body forward, keeping the linear facts
//!   that hold at each point - ranges, branch and loop conditions, the
//!   operands of `&&` and `||`, `let`s and assignments, the lengths a list is
//!   built or resized to - and asks the solver whether `0 <= i < xs.len()`
//!   follows. A check is dropped only where the solver's certificate passes
//!   the checker ([ADR-270](../../docs/specification/adr/adr-270.md) D5).
//!
//! What either finds is a set of index nodes, by the address of the indexed
//! expression ([`crate::check::value_node`] of the `base`), which the emitter
//! reads where it writes an index of a list.
//!
//! **`--checks=proven-overflow-checks:remove`**
//! ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md) D6) asks the same walk
//! whether a `+`, `-` or `*` stays inside its type, and the walk knows more
//! than ADR-prover-found-facts-v1 gave it: a bound on **every value a list holds**, the join of
//! what each write puts in, proved where it is written (D2); `x % n` (D3); and
//! the length a loop that pushes once per turn leaves (D4).

//! The walks and what they read are Nikaia (`tools/bounds_proven.nika`,
//! #1431); here is only the call, with what only the compiler can do handed
//! in as code: the solver, the book of `nikaia.proofs`, the emitter's
//! counters and the fold's proof.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use nikaia_compiler::bounds_frame::BoundsShared;

use crate::parser::Parsed;

/// What happens to an index or overflow check the walk proved (ADR-prover-checks-v2
/// D9): `tools/emit_build.nika`. The default of both is `Kept`.
pub use nikaia_compiler::emit_build::{BoundsChecks, OverflowChecks};

use nikaia_compiler::bounds_callers::BoundsCallerFile;

/// What the walk proved: index nodes ([`crate::check::value_node`] of the
/// indexed `base`) and arithmetic operators (by the byte their operator
/// starts at).
#[derive(Debug, Default, Clone)]
pub struct Proven {
    pub indices: HashSet<i64>,
    pub arithmetic: HashSet<i64>,
    /// Of the `nonnegative` asked, the values proved `>= 0` where they stand
    /// (ADR-285 D32), by node.
    pub nonnegative: HashSet<i64>,
    /// Of the negations asked, those proved to stay inside their type
    /// (ADR-prover-stated-facts-v1 D5), by node.
    pub negations: HashSet<i64>,
    /// Of the narrowing conversions, those proved to fit (ADR-285 D12), by
    /// the operand's node.
    pub conversions: HashSet<i64>,
    /// **The appends the walk left checked where the list had room it
    /// knew** (ADR-prover-checks-v2 D13, #3177), by the receiver's node: the
    /// report lists them.
    pub appends_open: HashSet<i64>,
    /// **Each walked body's counters that are never negative**
    /// (`tools/emit_locals.nika`), by where the body stands in the source
    /// ([`body_key`]): the emitter reads them back rather than walking the
    /// body a second time, from the parse proved or from the same file
    /// parsed again with its tests as functions (#3756).
    pub nonnegative_locals: HashMap<BodyKey, HashSet<String>>,
    /// **The method calls whose callee's precondition holds where they
    /// stand** ([ADR-269](../../docs/specification/adr/adr-269.md) D20, #776),
    /// by the receiver's node, with the callee's ledger key.
    pub calls: BTreeMap<i64, String>,
    /// The derived preconditions, for `--bounds` (ADR-prover-found-facts-v1 D14).
    pub derived: Vec<String>,
    /// What keeps each function from its callers' bounds (#1863).
    pub gates: BTreeMap<String, String>,
    /// What the unit's calls proved of the other files' candidates
    /// (ADR-prover-found-facts-v1 D11, #1402), by the callee's name.
    pub across: BTreeMap<String, Vec<String>>,
    /// Each claim a call did not prove, with that call (#5216), for
    /// `--bounds` (`derived_refused`).
    pub refused: Vec<String>,
    /// What `--bounds-trace` shows (#1495): each goal of the line asked.
    pub trace: Vec<String>,
    /// Each type's rules, found or not, with why, where `--asserts` asked
    /// ([ADR-369](../../docs/specification/adr/adr-369.md) D5).
    pub rules: Vec<String>,
    /// Of a walk with the `pub` fields of `pub` types opened ([`proven_opened`],
    /// #4009), each index it proved by a rule over one, with those fields.
    pub opened: BTreeMap<i64, String>,
    /// **The fold counters proved only for an input shorter than a length**
    /// ([ADR-367](../../docs/specification/adr/adr-367.md) D4), by the
    /// statement's first byte, with that length: their check stays above it.
    pub below: BTreeMap<i64, u64>,
    /// Each loop's invariant for Kani, by the loop's node, where `--kani`
    /// asked (`BoundsProven::kani_loops`, #3869).
    pub kani_loops: BTreeMap<i64, String>,
    /// The walk's `WORK` line (`BoundsAllProven::work`, #2897).
    pub work: String,
}

/// **Every index and every operation the walks prove**
/// (`tools/bounds_proven.nika`): `facts` are the checker's, what may be read
/// and proved; `ledgers` answer what a callee ensures (ADR-prover-stated-facts-v1 D3);
/// `nonnegative` are the signed values asked `>= 0` (ADR-285 D32); `beside`
/// are the package's other files (ADR-prover-found-facts-v1 D11).
pub fn proven(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    nonnegative: &BTreeSet<i64>,
    through_loops: bool,
) -> Proven {
    if through_loops {
        WALKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    proven_traced(
        parsed,
        beside,
        facts,
        ledgers,
        nonnegative,
        through_loops,
        &[],
    )
}

/// The units [`proven`] walked through loops, which `NIKAIA_PROVER_COUNTS`
/// prints: once each where the lowering takes the ledger's proof (#3091).
static WALKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many units [`proven`] walked through loops so far.
pub fn walked_through_loops() -> usize {
    WALKED.load(std::sync::atomic::Ordering::Relaxed)
}

/// **A unit's proof, made once for its ledger and taken by its lowering**
/// ([ADR-prover-loops-v1](../../docs/specification/adr/adr-prover-loops-v1.md) D16): the ledger's
/// panics inference proves a unit through loops ([`proven_for_lowering`]),
/// and the lowering takes that proof ([`proven_taken`]) where it would ask
/// the same question, by the same parsed file, the same files beside it, the
/// same checker facts the walks read and the same contracts. Where any of
/// them differs (a build that leaves values, a ledger without the unit, a
/// published `ensures` the ledger did not hold) the lowering asks again.
static LEDGER_PROOFS: std::sync::Mutex<Option<HashMap<usize, Kept>>> = std::sync::Mutex::new(None);

/// A kept proof: the question it answered ([`question_of`]) and its answer.
type Kept = (Vec<u64>, Proven);

/// [`proven`] through loops, with the answer kept for the unit's lowering;
/// a walk the user cache kept for the same question, where it may be read
/// ([`kept_text`]). `book_written`: whether this build writes the package's
/// `nikaia.proofs` after.
pub fn proven_for_lowering(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    hashed: &Hashed,
    book_written: bool,
) -> Proven {
    // The key and the question read the facts and the ledgers alike: one
    // pass for both (#3942).
    let asked = asked_of(facts, ledgers, Some(hashed));
    let key = walk_key_asked(parsed, &asked);
    let view = viewed(parsed, facts, ledgers, hashed);
    let entry = Entry::of(parsed, "panics proof", hashed, view.as_ref());
    let kept = kept_text(entry.as_ref(), key.as_deref(), book_written);
    let out = match kept.and_then(|text| walk_of_text(&text)) {
        Some(kept) => {
            nikaia_compiler::bounds_proven::bounds_work_again(&kept.work);
            kept
        }
        None => {
            WALKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let out = proven_run(
                parsed,
                beside,
                view.as_ref(),
                alike_of(parsed, view.as_ref(), hashed),
                facts,
                ledgers,
                &BTreeSet::new(),
                true,
                &[],
                false,
                false,
            );
            let text = walk_text(&out, &walk_recorded());
            if let Some(key) = key.as_deref() {
                crate::sysroot::kept_put(&walks_root(), key, &text);
            }
            if let Some(entry) = entry {
                entry.put(parsed, text);
            }
            out
        }
    };
    callers_put(parsed, &out);
    let question = question_asked(
        parsed,
        beside,
        asked.read[0],
        ledger_reads(ledgers, Some(hashed)),
    );
    if let Ok(mut kept) = LEDGER_PROOFS.lock() {
        kept.get_or_insert_with(HashMap::new)
            .insert(unit_of(parsed), (question, out.clone()));
    }
    out
}

/// **What each unit's last proof says of its calls**, with its path and its
/// text (#5216): the host's hand-through for another file's `--bounds`
/// reasons (ADR-platform-layer-v1); what is read of it is
/// `bounds_callers.nika`'s.
static CALLERS: std::sync::Mutex<Option<HashMap<usize, BoundsCallerFile>>> =
    std::sync::Mutex::new(None);

/// Keeps what `proven` says of `parsed`'s calls, in the file proved here.
fn callers_put(parsed: &Parsed, proven: &Proven) {
    let (path, source) = crate::proofs::placed_here();
    let file = callers_file(path, source, proven);
    if let Ok(mut all) = CALLERS.lock() {
        all.get_or_insert_with(HashMap::new)
            .insert(unit_of(parsed), file);
    }
}

fn callers_file(path: String, source: String, proven: &Proven) -> BoundsCallerFile {
    BoundsCallerFile {
        path,
        source,
        refused: proven.refused.clone(),
        derived: proven.derived.clone(),
        gates: proven.gates.clone(),
    }
}

/// The package's files as `--bounds`'s reasons read them: `parsed`'s own
/// proof first, then what was kept of each file `beside` it.
pub fn callers_of<'a>(
    parsed: &'a Parsed,
    beside: &[&'a Parsed],
    source: &str,
    path: &str,
    proven: &Proven,
) -> (
    Vec<&'a crate::ast::Program>,
    Vec<&'a winnow_grammar::InternerContext>,
    Vec<BoundsCallerFile>,
) {
    let mut programs = vec![&parsed.program];
    let mut words = vec![&parsed.interner];
    let mut files = vec![callers_file(
        String::from(path),
        String::from(source),
        proven,
    )];
    let kept = CALLERS.lock().ok();
    for other in beside.iter().filter(|p| !std::ptr::eq(**p, parsed)) {
        let held = kept
            .as_ref()
            .and_then(|all| all.as_ref()?.get(&unit_of(other)).cloned());
        if let Some(file) = held {
            programs.push(&other.program);
            words.push(&other.interner);
            files.push(file);
        }
    }
    (programs, words, files)
}

/// **Whether this run walks every file afresh** (ADR-prover-loops-v1 D19):
/// `lower-std` does ([`walk_afresh`]) but for the walks its own walker kept
/// ([`walk_as`]), as does a `--locked` or `--search-unproved` build, a run
/// where `CI` is set and one where `NIKAIA_FRESH_WALKS` is, or that counts
/// the walks (`NIKAIA_WORK_LOG`, `NIKAIA_PROVER_COUNTS`); they still keep
/// what they walk. A run that vouches for its cache (`NIKAIA_RUN_WALKS`)
/// shares its own walks (`bounds_walks_read`).
static AFRESH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Every file of this run walked afresh, none taken from the user cache that
/// another walker may have kept.
pub fn walk_afresh() {
    AFRESH.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// **The walker this compiler holds** (`walker_digest.nika`,
/// ADR-prover-loops-v1 D19, #4715), said by a `lower-std` that writes.
static WALKER: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The walks of this run are kept, and taken, under `walker` too.
pub fn walk_as(walker: String) {
    let _ = WALKER.set(walker);
}

/// **What a walk of `parsed` in this run is handed of its package**
/// (`walk_view.nika`, ADR-100 D8): in `lower-std`, which keeps what a walk
/// read by it, and in every run that walks afresh, so that both walk alike.
fn viewed(
    parsed: &Parsed,
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    hashed: &Hashed,
) -> Option<WalkView> {
    use nikaia_compiler::walk_view;
    if WALKER.get().is_none() && !AFRESH.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    let at = hashed.place_of(parsed)?;
    let [published, own, library] = ledgers else {
        return None;
    };
    let source = crate::proofs::unit_text_here(at)?;
    let said = hashed.said[at].get_or_init(|| {
        let count = parsed.interner.len() as u32;
        walk_view::walk_own(
            &parsed.program,
            &parsed.interner,
            count,
            &source,
            parsed.walk_read(count),
            facts,
            &format!("{:?}", crate::proofs::rules_here()),
        )
    });
    let published = walk_view::walk_ledger(published);
    let across = across_of(parsed);
    let found = across.own.as_ref().map(|own| format!("{own:?}"));
    Some(walk_view::walk_view(
        said,
        hashed
            .index
            .get_or_init(|| walk_view::walk_index(&hashed.besides)),
        &hashed.besides,
        at as i64,
        &[
            &published,
            hashed.own_words.get_or_init(|| walk_view::walk_ledger(own)),
            hashed
                .library_words
                .get_or_init(|| walk_view::walk_ledger(library)),
        ],
        &across.foreign.iter().collect::<Vec<_>>(),
        &across.taken,
        &across.returns,
        found.as_deref().unwrap_or(""),
    ))
}

/// What a walk is handed of its package, made by [`viewed`].
pub use nikaia_compiler::walk_view::WalkView;

/// Of `ledgers`, what `view` hands a walk; as they are where there is none.
fn ledgers_seen(
    view: Option<&WalkView>,
    ledgers: &[&nikaia_compiler::ty::Ledger],
) -> Vec<nikaia_compiler::ty::Ledger> {
    view.map_or_else(Vec::new, |view| {
        ledgers
            .iter()
            .enumerate()
            .map(|(at, ledger)| {
                nikaia_compiler::walk_view::walk_view_ledger(view, at as i64, ledger)
            })
            .collect()
    })
}

/// **A file's entry in the user cache's `facts/`** (`facts_kept.nika`,
/// ADR-100 D8): its key, what it holds, and what this walk read.
struct Entry {
    pass: &'static str,
    key: String,
    held: String,
    reads: Vec<nikaia_compiler::facts_kept::FactsRead>,
    numbered: u32,
}

impl Entry {
    /// The entry of `parsed` for `pass`, `None` where this run keeps none
    /// (`walker_facts_key`).
    fn of(
        parsed: &Parsed,
        pass: &'static str,
        hashed: &Hashed,
        view: Option<&WalkView>,
    ) -> Option<Entry> {
        let source = hashed
            .place_of(parsed)
            .and_then(crate::proofs::unit_text_here);
        Entry::over(parsed, pass, source, view?.reads.clone())
    }

    /// The entry of `parsed`, whose text is `source`, for a `pass` that is
    /// handed `reads`.
    fn over(
        parsed: &Parsed,
        pass: &'static str,
        source: Option<String>,
        mut reads: Vec<nikaia_compiler::facts_kept::FactsRead>,
    ) -> Option<Entry> {
        let key = nikaia_compiler::walker_kept::walker_facts_key(
            WALKER.get().map(|walker| &**walker),
            pass,
            std::env::var("NIKAIA_LOWER_CACHE_SALT")
                .unwrap_or_default()
                .into(),
            crate::project::kani_asked(),
            crate::proofs::locked(),
            crate::proofs::searching_unproved(),
            crate::proofs::book_open(),
            parsed.program.items.len() as i64,
            crate::proofs::file_here(),
            source.as_deref(),
        )?;
        let numbered = parsed.next_id.get();
        reads.push(nikaia_compiler::facts_kept::FactsRead {
            name: "numbered".to_text(),
            told: Some(numbered.to_string().into()),
        });
        let held = crate::sysroot::kept_get(&facts_root(), &key).unwrap_or_default();
        Some(Entry {
            pass,
            key,
            held,
            reads,
            numbered,
        })
    }

    /// The answer kept over the same reads, where it agrees with the book.
    fn taken(&self) -> Option<String> {
        let text = nikaia_compiler::facts_kept::facts_taken(&self.held, &self.reads)?;
        let kept = agreed(&text, true)?;
        PASSES.with_pass(self.pass, |_, taken| {
            taken.insert(crate::proofs::file_here());
        });
        Some(kept)
    }

    /// Keeps `text`, where the walk numbered no node (`walker_keeps`).
    fn put(self, parsed: &Parsed, text: String) {
        use nikaia_compiler::facts_kept::{facts_with, facts_woken};
        let woken = facts_woken(&self.held, &self.reads);
        PASSES.with_pass(self.pass, |proved, _| {
            proved.insert(crate::proofs::file_here(), woken);
        });
        if nikaia_compiler::walker_kept::walker_keeps(self.numbered, parsed.next_id.get()) {
            let entry = facts_with(&self.held, self.reads, text);
            crate::sysroot::kept_put(&facts_root(), &self.key, &entry);
        }
    }
}

/// The two ledgers a package's files are proved against, as a kept proof reads
/// them (`prove_kept.nika`): in `lower-std`, which keeps what a proof read, and
/// nothing in any other run or where the files are not proved each on its own
/// (`apart`).
pub fn ledgers_told(
    own: &nikaia_compiler::ty::Ledger,
    library: &nikaia_compiler::ty::Ledger,
    apart: bool,
) -> nikaia_compiler::prove_kept::ProveTold {
    nikaia_compiler::prove_kept::prove_told(own, library, apart && WALKER.get().is_some())
}

/// **The file at `at` proved for the ledger** (`prove_kept.nika`, ADR-100
/// D8): as an earlier run kept it where it was handed the same, else now, and
/// kept. `told` is [`ledgers_told`]; a proof that is kept is handed the part of
/// the package's ledger its file can name.
pub fn required(
    parsed: &Parsed,
    at: i64,
    own: &nikaia_compiler::ty::Ledger,
    library: &nikaia_compiler::ty::Ledger,
    told: &nikaia_compiler::prove_kept::ProveTold,
    claims: &BTreeSet<(i64, i64)>,
    comptimes: &crate::prove::Comptimes,
) -> crate::prove::Proved {
    use nikaia_compiler::prove_kept::{
        ProveLedgered, prove_ledgered_of_text, prove_ledgered_text, prove_part, prove_part_ledger,
        prove_reads,
    };
    let source = crate::proofs::unit_text_here(at as usize).filter(|_| told.kept);
    let part = source.map(|source| {
        let count = parsed.interner.len() as u32;
        let checked = format!("{claims:?}{comptimes:?}");
        let invariants = format!("{:?}", crate::proofs::invariants_here());
        let rules = format!("{:?}", crate::proofs::rules_here());
        let said = format!("{checked}{invariants}{rules}");
        let part = prove_part(told, &parsed.interner, count, &source, &said);
        let reads = prove_reads(
            parsed.walk_read(count),
            &checked,
            &invariants,
            &rules,
            part.told.clone(),
            told.library.clone(),
        );
        (Entry::over(parsed, "requires", Some(source), reads), part)
    });
    let (entry, part) = part.map_or((None, None), |(entry, part)| (entry, Some(part)));
    let kept = entry
        .as_ref()
        .and_then(Entry::taken)
        .and_then(|text| prove_ledgered_of_text(&text));
    if let Some(kept) = kept {
        return crate::prove::Proved {
            published: kept.published,
            asked: kept.asked,
            summaries: kept.summaries,
            ..Default::default()
        };
    }
    let handed = part.map(|part| prove_part_ledger(told, &part, own));
    let mut proved = crate::prove::prove(
        parsed,
        handed.as_ref().unwrap_or(own),
        library,
        claims,
        comptimes,
        false,
        crate::prove::never_run,
        BTreeMap::new,
    );
    if let Some(entry) = entry {
        let found = ProveLedgered {
            published: std::mem::take(&mut proved.published),
            asked: std::mem::take(&mut proved.asked),
            summaries: std::mem::take(&mut proved.summaries),
        };
        let text = prove_ledgered_text(&found);
        entry.put(parsed, format!("{text}recorded\n{}", walk_recorded()));
        proved.published = found.published;
        proved.asked = found.asked;
        proved.summaries = found.summaries;
    }
    proved
}

/// The files each pass proved, with what woke them, and those it took.
type Pass = (BTreeMap<String, String>, BTreeSet<String>);
struct Passes(std::sync::Mutex<BTreeMap<&'static str, Pass>>);
static PASSES: Passes = Passes(std::sync::Mutex::new(BTreeMap::new()));

impl Passes {
    fn with_pass(
        &self,
        pass: &'static str,
        said: impl FnOnce(&mut BTreeMap<String, String>, &mut BTreeSet<String>),
    ) {
        if let Ok(mut all) = self.0.lock() {
            let (proved, taken) = all.entry(pass).or_default();
            said(proved, taken);
        }
    }
}

/// Says with `NIKAIA_LOWER_TIMES` what each pass over a package proved and
/// took since it was last said (`walker_facts_line`).
pub fn passes_said() {
    let all = PASSES.0.lock().map(|mut all| std::mem::take(&mut *all));
    if std::env::var_os("NIKAIA_LOWER_TIMES").is_none() {
        return;
    }
    for (pass, (proved, taken)) in all.unwrap_or_default() {
        eprintln!(
            "{}",
            nikaia_compiler::walker_kept::walker_facts_line(pass, &proved, &taken)
        );
    }
}

/// Where the user cache keeps what a pass read and answered of a file.
fn facts_root() -> std::path::PathBuf {
    orchestrator::cache::Layout::user_cache_dir().join("facts")
}

/// Whether a kept walk may be taken (`bounds_walks_read`).
fn walks_read() -> bool {
    nikaia_compiler::bounds_proven::bounds_walks_read(
        AFRESH.load(std::sync::atomic::Ordering::Relaxed),
        crate::project::kani_asked(),
        crate::proofs::locked(),
        crate::proofs::searching_unproved(),
        crate::proofs::walks_asked(),
    )
}

/// Where the user cache keeps the walks.
fn walks_root() -> std::path::PathBuf {
    orchestrator::cache::Layout::user_cache_dir().join("walks")
}

/// **The key a file's walk is kept under** (ADR-prover-loops-v1 D19): the
/// walk's version `x`, the file proved now, every file of its package with
/// its text, whether a book is open, and what the walk reads of the
/// checker's facts and of the contracts, each hashed twice. Not the compiler: a compiler of the same
/// `x` walks the same. `None` where the package's files are not named here
/// ([`crate::proofs::with_units`]).
fn walk_key(
    parsed: &Parsed,
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    hashed: Option<&Hashed>,
) -> Option<String> {
    walk_key_asked(parsed, &asked_of(facts, ledgers, hashed))
}

/// [`walk_key`] of what the walk reads, worked out ([`asked_of`]).
fn walk_key_asked(parsed: &Parsed, asked: &Asked) -> Option<String> {
    use std::fmt::Write as _;
    let units = crate::proofs::units_digests_here();
    let here = crate::proofs::file_here();
    if units.is_empty() || here.is_empty() {
        return None;
    }
    let version = nikaia_compiler::bounds_proven::WALK_VERSION;
    let major = version.split('.').next().unwrap_or(version);
    // With no book open every question is searched, and the walk can
    // prove more than one that reads a book.
    let mut text = format!(
        "walk {major}\n{here}\n{} {} {}\n",
        parsed.program.items.len(),
        parsed.program.set_aside.len(),
        crate::proofs::book_open()
    );
    for (path, digest) in &units {
        let _ = writeln!(text, "{} {digest}", path.display());
    }
    for [_, one, two] in std::iter::once(&asked.read).chain(&asked.ledgers) {
        let _ = writeln!(text, "{one} {two}");
    }
    // What the package's other files handed it (#1402, #3840).
    let _ = writeln!(text, "{:?}", across_of(parsed));
    Some(nikaia_std::hash::sha256_hex(text.as_bytes()).to_text())
}

/// **What the user cache kept of a walk**, before its line `recorded`,
/// where this run may take it (`walker_kept_text`). Where the build
/// writes the book after (`book_written`), only if the book still holds
/// every answer the walk asked and none of the questions it left open
/// (`proofs::keep_recorded`, as `lower-std`'s cache, #2931), and this
/// walker's `x.y` asked them (`bounds_walk_record_ours`, #4401): those it
/// asked are then marked asked, so the book written is the same. Else the walk is
/// taken as kept: its answers were checked when it was walked, and the walk
/// is trusted by its version (D19), whatever the book holds now; `nikaia
/// test` walks with the test functions' checker facts, so it asks what the
/// build's book lacks.
fn kept_text(entry: Option<&Entry>, key: Option<&str>, book_written: bool) -> Option<String> {
    nikaia_compiler::walker_kept::walker_kept_text(
        entry.map(|entry| entry.key.clone()),
        key.map(String::from),
        walks_read(),
        book_written,
        &mut |key, strict| match entry {
            Some(entry) => entry.taken(),
            None => agreed(&crate::sysroot::kept_get(&walks_root(), key)?, strict),
        },
    )
}

/// The answer of a kept walk's `text` where its record agrees with the open
/// book, or need not ([`kept_text`]).
fn agreed(text: &str, book_written: bool) -> Option<String> {
    let (facts, recorded) = text.split_once("\nrecorded\n")?;
    let ours = nikaia_compiler::bounds_proven::bounds_walk_record_ours(recorded);
    (ours.is_some_and(|recorded| crate::proofs::keep_recorded(&recorded))
        || !nikaia_compiler::bounds_proven::bounds_walk_record_read(book_written))
    .then(|| format!("{facts}\n"))
}

/// What the book was asked so far, marked with this walker
/// (`bounds_walk_recorded`): a kept walk's record.
fn walk_recorded() -> String {
    nikaia_compiler::bounds_proven::bounds_walk_recorded(&crate::proofs::recorded())
}

/// A word of a kept walk: `\`, a space and a line break escaped.
fn walk_word(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            ' ' => out.push_str("\\s"),
            '\n' => out.push_str("\\n"),
            _ => out.push(c),
        }
    }
    out
}

/// A word [`walk_word`] wrote, read back.
fn walk_unword(word: &str) -> String {
    let mut out = String::new();
    let mut chars = word.chars();
    while let Some(c) = chars.next() {
        match (c, c == '\\') {
            (_, true) => match chars.next() {
                Some('s') => out.push(' '),
                Some('n') => out.push('\n'),
                Some(other) => out.push(other),
                None => {}
            },
            (c, false) => out.push(c),
        }
    }
    out
}

/// **A walk as the user cache keeps it**: a line per fact, the questions
/// it asked of the book (`proofs::recorded`) after the line `recorded`.
fn walk_text(proven: &Proven, recorded: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::from("walk 5\n");
    let sets = [
        ("i", &proven.indices),
        ("a", &proven.arithmetic),
        ("n", &proven.nonnegative),
        ("g", &proven.negations),
        ("c", &proven.conversions),
        ("o", &proven.appends_open),
    ];
    for (tag, set) in sets {
        let mut sorted: Vec<&i64> = set.iter().collect();
        sorted.sort();
        let _ = write!(out, "{tag}");
        for at in sorted {
            let _ = write!(out, " {at}");
        }
        out.push('\n');
    }
    let mut bodies: Vec<_> = proven.nonnegative_locals.iter().collect();
    bodies.sort_by_key(|(key, _)| **key);
    for ((start, end, count), names) in bodies {
        let mut names: Vec<&String> = names.iter().collect();
        names.sort();
        let _ = write!(out, "l {start} {end} {count}");
        for name in names {
            let _ = write!(out, " {}", walk_word(name));
        }
        out.push('\n');
    }
    for (at, key) in &proven.calls {
        let _ = writeln!(out, "k {at} {}", walk_word(key));
    }
    for derived in &proven.derived {
        let _ = writeln!(out, "d {}", walk_word(derived));
    }
    for (function, gate) in &proven.gates {
        let _ = writeln!(out, "f {} {}", walk_word(function), walk_word(gate));
    }
    for (callee, proved) in &proven.across {
        let _ = write!(out, "x {}", walk_word(callee));
        for each in proved {
            let _ = write!(out, " {}", walk_word(each));
        }
        out.push('\n');
    }
    for row in &proven.refused {
        let _ = writeln!(out, "r {}", walk_word(row));
    }
    // ADR-367 D4: a fold counter proved below an input length, with it.
    for (at, length) in &proven.below {
        let _ = writeln!(out, "b {at} {length}");
    }
    if !proven.work.is_empty() {
        let _ = writeln!(out, "w {}", walk_word(&proven.work));
    }
    out.push_str("recorded\n");
    out.push_str(recorded);
    out
}

/// A walk [`walk_text`] wrote, before its line `recorded`; `None` where the
/// text is not one.
fn walk_of_text(facts: &str) -> Option<Proven> {
    let mut lines = facts.lines();
    if lines.next()? != "walk 5" {
        return None;
    }
    let mut out = Proven::default();
    for line in lines {
        let mut words = line.split(' ');
        let tag = words.next()?;
        let set = match tag {
            "i" => Some(&mut out.indices),
            "a" => Some(&mut out.arithmetic),
            "n" => Some(&mut out.nonnegative),
            "g" => Some(&mut out.negations),
            "c" => Some(&mut out.conversions),
            "o" => Some(&mut out.appends_open),
            _ => None,
        };
        if let Some(set) = set {
            for word in words {
                set.insert(word.parse().ok()?);
            }
            continue;
        }
        match tag {
            "l" => {
                let start = words.next()?.parse().ok()?;
                let end = words.next()?.parse().ok()?;
                let count = words.next()?.parse().ok()?;
                out.nonnegative_locals
                    .insert((start, end, count), words.map(walk_unword).collect());
            }
            "k" => {
                let at = words.next()?.parse().ok()?;
                out.calls.insert(at, walk_unword(words.next()?));
            }
            "d" => out.derived.push(walk_unword(words.next()?)),
            "r" => out.refused.push(walk_unword(words.next()?)),
            "w" => out.work = walk_unword(words.next()?),
            "f" => {
                let function = walk_unword(words.next()?);
                out.gates.insert(function, walk_unword(words.next()?));
            }
            "x" => {
                let callee = walk_unword(words.next()?);
                out.across.insert(callee, words.map(walk_unword).collect());
            }
            "b" => {
                let at = words.next()?.parse().ok()?;
                out.below.insert(at, words.next()?.parse().ok()?);
            }
            _ => return None,
        }
    }
    Some(out)
}

/// [`proven`] through loops, or the ledger's answer to the same question.
pub fn proven_taken(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
) -> Proven {
    let held = LEDGER_PROOFS
        .lock()
        .ok()
        .and_then(|mut kept| kept.as_mut()?.remove(&unit_of(parsed)));
    if let Some((question, proven)) = held
        && (question == HANDED || question == question_of(parsed, beside, facts, ledgers, None))
    {
        return proven;
    }
    proven(parsed, beside, facts, ledgers, &BTreeSet::new(), true)
}

/// **The ledger's answer, if it answered this question**, left kept: the
/// `--bounds` report asks through loops and without a trace what
/// [`proven_for_lowering`] asked (#2711), and the lowering after it may still
/// take the same proof ([`proven_taken`]). Where the questions differ (the
/// ledger's check runs no prover, so a unit whose `assert`s publish a
/// `requires` or an `ensures` is asked with them only here) it is `None`.
pub fn proven_kept(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    alike: Option<(&Alike, i64)>,
) -> Option<Proven> {
    let kept = LEDGER_PROOFS.lock().ok()?;
    let (question, proven) = kept.as_ref()?.get(&unit_of(parsed))?;
    (*question == question_of(parsed, beside, facts, ledgers, alike.map(|(a, _)| a)))
        .then(|| proven.clone())
}

/// **The report's proof, kept for the lowering after it** (#3114): the
/// ledger's answer where it answered this question ([`proven_kept`]), else a
/// walk through loops whose answer replaces the ledger's, so the lowering,
/// which asks what the report asked, takes it ([`proven_taken`]) rather than
/// walking the unit a third time. The ledger's check types a `String`
/// parameter before `keeps` is inferred, so a parameter `keeps` moves in is
/// a view there and owned here, and its question differs. `alike` is what
/// every walk of the package reads alike, where the caller holds it (#5048).
pub fn proven_kept_or_walked(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    alike: Option<(&Alike, i64)>,
) -> Proven {
    if let Some(kept) = proven_kept(parsed, beside, facts, ledgers, alike) {
        return kept;
    }
    WALKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let out = proven_run(
        parsed,
        beside,
        None,
        alike,
        facts,
        ledgers,
        &BTreeSet::new(),
        true,
        &[],
        false,
        false,
    );
    let question = question_of(parsed, beside, facts, ledgers, alike.map(|(a, _)| a));
    if let Ok(mut kept) = LEDGER_PROOFS.lock() {
        kept.get_or_insert_with(HashMap::new)
            .insert(unit_of(parsed), (question, out.clone()));
    }
    out
}

/// **Where a body stands in its file**: its first statement's bytes and its
/// length. The same file parsed again gives the same key, where an address
/// would differ (#3756). An empty body counts nothing and has none.
pub type BodyKey = (u32, u32, usize);

/// The [`BodyKey`] of `body`.
pub fn body_key(body: &crate::ast::Block) -> Option<BodyKey> {
    let first = body.stmts.first()?;
    Some((first.span.start, first.span.end, body.stmts.len()))
}

/// **A file's proof handed to its lowering with its tests as functions**
/// (ADR-prover-loops-v1 D18, #3756): the file is proved once, with its `test`
/// blocks left in and read as code that may change what it reaches, and the
/// lowering of the same source parsed again with the tests as functions takes
/// that proof. Both parses read the same bytes, so their nodes have the same
/// ids and their bodies the same [`BodyKey`]s; each test function keeps what
/// the walk of its `test` block proved of its own lines, nothing more.
pub fn hand_over(proved: &Parsed, lowered: &Parsed) {
    if let Ok(mut kept) = LEDGER_PROOFS.lock() {
        let map = kept.get_or_insert_with(HashMap::new);
        if let Some((_, proven)) = map.remove(&unit_of(proved)) {
            map.insert(unit_of(lowered), (HANDED.iter().copied().collect(), proven));
        }
    }
    // Both parses have the same nodes, so what it says of its calls is the
    // lowered one's too (#5216).
    if let Ok(mut all) = CALLERS.lock() {
        let map = all.get_or_insert_with(HashMap::new);
        if let Some(file) = map.get(&unit_of(proved)).cloned() {
            map.insert(unit_of(lowered), file);
        }
    }
}

/// **What a unit's walk is handed of the package's other files**
/// (ADR-prover-found-facts-v1 D11, #1402): their candidates its calls are
/// asked about, and what their calls proved of its own; what its own walks
/// over fields and returns found before any file was proved (`own`, from
/// [`found`]) and what the other files' functions are found to return
/// (`returns`, ADR-prover-found-facts-v1 D4, #3840).
#[derive(Clone, Default, Debug)]
pub struct Across {
    pub foreign: Vec<nikaia_compiler::bounds_derived::DerivedFunction>,
    pub taken: BTreeMap<String, Vec<String>>,
    pub own: Option<Found>,
    pub returns: BTreeMap<String, nikaia_compiler::bounds_walk::BoundsReturns>,
}

/// What a file's walks over fields and returns found
/// (`tools/bounds_proven.nika`'s `bounds_found`).
pub use nikaia_compiler::bounds_proven::BoundsFound as Found;

/// **What `parsed`'s walks over fields and returns find** (ADR-prover-found-facts-v1
/// D4, #3840), with the questions kept in its book: worked out for every
/// file of a package before any is proved, so each file's proof takes the
/// other files' found returns and its own (`Across`).
///
/// Kept in the user cache as a file's walk is ([`proven_for_lowering`],
/// ADR-prover-loops-v1 D19), under the same key marked `found`.
pub fn found(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    hashed: &Hashed,
    book_written: bool,
) -> Found {
    use nikaia_compiler::bounds_proven::{bounds_found_of_text, bounds_found_text};
    let key = walk_key(parsed, facts, ledgers, Some(hashed)).map(|key| format!("found-{key}"));
    let view = viewed(parsed, facts, ledgers, hashed);
    let entry = Entry::of(parsed, "panics found", hashed, view.as_ref());
    let kept = kept_text(entry.as_ref(), key.as_deref(), book_written);
    if let Some(kept) = kept.and_then(|text| bounds_found_of_text(&text)) {
        return kept;
    }
    let out = found_seen(
        parsed,
        beside,
        view.as_ref(),
        alike_of(parsed, view.as_ref(), hashed),
        facts,
        ledgers,
    );
    let text = format!("{}recorded\n{}", bounds_found_text(&out), walk_recorded());
    if let Some(key) = key.as_deref() {
        crate::sysroot::kept_put(&walks_root(), key, &text);
    }
    if let Some(entry) = entry {
        entry.put(parsed, text.into());
    }
    out
}

/// [`found`]'s walks, handed the package whole.
pub(crate) fn found_walked(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
) -> Found {
    found_seen(parsed, beside, None, None, facts, ledgers)
}

/// [`found`]'s walks, handed of the package what `view` holds.
fn found_seen(
    parsed: &Parsed,
    beside: &[&Parsed],
    view: Option<&WalkView>,
    alike: Option<(&Alike, i64)>,
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
) -> Found {
    let across = across_seen(parsed, view);
    let (shared, at) = alike_handed(alike);
    let seen = ledgers_seen(view, ledgers);
    let seen: Vec<_> = seen.iter().collect();
    nikaia_compiler::bounds_proven::bounds_found(
        &parsed.program,
        &parsed.interner,
        &beside_seen(parsed, beside, view),
        shared,
        at,
        &across.foreign.iter().collect::<Vec<_>>(),
        &across.taken,
        &across.returns,
        facts,
        if view.is_some() { &seen } else { ledgers },
        &crate::proofs::rules_here(),
        &mut |text, names| crate::prove::condition_nodes(text, names),
        &mut |function, at, how, arena, known, goal| {
            crate::proofs::in_function(function, at as usize, || {
                crate::proofs::ask_walk(arena, known, goal, how)
            })
        },
        &mut |function, at, texts, how| {
            crate::proofs::in_function(function, at as usize, || crate::proofs::walked(texts, how))
        },
        &mut |pass| crate::proofs::walk_passed(parsed, pass),
    )
}

/// **The found returns of `parsed`'s own functions**, one line each, by
/// name (#3840): what the lowering cache keys a file that calls one on
/// (`sysroot_names`), as the callee's body is not in that key.
pub fn found_rows(parsed: &Parsed) -> Vec<(String, String)> {
    across_of(parsed)
        .own
        .map(|own| {
            own.returns
                .iter()
                .map(|(name, found)| (name.clone(), format!("{found:?}")))
                .collect()
        })
        .unwrap_or_default()
}

/// Each unit's [`Across`], set by the package's proof
/// (`panics.nika`) before any of its units is proved there.
static ACROSS: std::sync::Mutex<Option<HashMap<usize, Across>>> = std::sync::Mutex::new(None);

/// Hands `parsed` its [`Across`] for every later proof of it.
pub fn set_across(
    parsed: &Parsed,
    foreign: std::vec::Vec<nikaia_compiler::bounds_derived::DerivedFunction>,
    own: Option<Found>,
    returns: BTreeMap<String, nikaia_compiler::bounds_walk::BoundsReturns>,
) {
    let across = Across {
        foreign: foreign.into(),
        own,
        returns,
        ..Across::default()
    };
    if let Ok(mut all) = ACROSS.lock() {
        all.get_or_insert_with(HashMap::new)
            .insert(unit_of(parsed), across);
    }
}

/// Hands `parsed` what the other files' calls proved of its functions,
/// beside the rest of its [`Across`].
pub fn add_taken(parsed: &Parsed, taken: BTreeMap<String, Vec<String>>) {
    if let Ok(mut all) = ACROSS.lock() {
        all.get_or_insert_with(HashMap::new)
            .entry(unit_of(parsed))
            .or_default()
            .taken = taken;
    }
}

/// The [`Across`] `parsed` was handed, else none.
fn across_of(parsed: &Parsed) -> Across {
    ACROSS
        .lock()
        .ok()
        .and_then(|all| all.as_ref()?.get(&unit_of(parsed)).cloned())
        .unwrap_or_default()
}

/// [`across_of`], of the other files' functions only those `view` hands on.
fn across_seen(parsed: &Parsed, view: Option<&WalkView>) -> Across {
    let across = across_of(parsed);
    match view {
        Some(view) => Across {
            foreign: view.foreign.clone(),
            returns: view.returns.clone(),
            ..across
        },
        None => across,
    }
}

/// What the files `beside` say to a walk of `parsed`, or of it what `view`
/// holds.
fn beside_seen<'a>(
    parsed: &Parsed,
    beside: &[&'a Parsed],
    view: Option<&'a WalkView>,
) -> Vec<&'a nikaia_compiler::bounds_frame::BoundsBeside> {
    match view {
        Some(view) => view.beside.iter().collect(),
        None => beside
            .iter()
            .filter(|p| !std::ptr::eq(**p, parsed))
            .map(|p| p.bounds_beside())
            .collect(),
    }
}

/// What every walk of a package, handed it whole, reads alike (#5048).
pub struct Alike {
    tables: Arc<BoundsShared>,
    /// Each key's part of what the walk reads of the package's ledger with
    /// the library after it, and the sum, worked out by the first question
    /// that reads them ([`opened_reads`]).
    reads: std::sync::OnceLock<KeyReads>,
}

/// Each key's part of what a walk reads of some layers, and the sum
/// ([`ledger_reads`]).
type KeyReads = (HashMap<String, u64>, u64);

/// The tables of the package `units` under its ledger `own` and `library`.
pub fn alike(
    own: &nikaia_compiler::ty::Ledger,
    library: &nikaia_compiler::ty::Ledger,
    units: &[&Parsed],
) -> Alike {
    let besides: Vec<_> = units.iter().map(|unit| unit.bounds_beside()).collect();
    Alike {
        tables: Arc::new(nikaia_compiler::bounds_frame::bounds_shared(
            &[own, library],
            &besides,
        )),
        reads: std::sync::OnceLock::new(),
    }
}

/// The tables every walk of `hashed`'s package reads alike, with
/// `parsed`'s place in them; none where a `view` is all the walk may read.
fn alike_of<'a>(
    parsed: &Parsed,
    view: Option<&WalkView>,
    hashed: &'a Hashed,
) -> Option<(&'a Alike, i64)> {
    if view.is_some() {
        return None;
    }
    let at = place_among(parsed, hashed.units)?;
    let tables = hashed
        .shared
        .get_or_init(|| alike(hashed.ledger, hashed.library, hashed.units));
    Some((tables, at))
}

/// Where `parsed` stands among a package's files.
pub fn place_among(parsed: &Parsed, units: &[&Parsed]) -> Option<i64> {
    units
        .iter()
        .position(|unit| std::ptr::eq(*unit, parsed))
        .map(|at| at as i64)
}

/// The tables a walk is handed and its file's place in them, -1 for none.
fn alike_handed(
    alike: Option<(&Alike, i64)>,
) -> (Arc<nikaia_compiler::bounds_frame::BoundsShared>, i64) {
    match alike {
        Some((alike, at)) => (alike.tables.clone(), at),
        None => (
            Arc::new(nikaia_compiler::bounds_frame::bounds_unshared()),
            -1,
        ),
    }
}

/// The question a handed proof answers: any ([`hand_over`]).
const HANDED: [u64; 1] = [u64::MAX];

/// A unit by its items, under which its proof is kept.
fn unit_of(parsed: &Parsed) -> usize {
    parsed.program.items.as_ptr() as usize
}

/// **What a proof of `parsed` reads**: the unit and the files beside it by
/// address, the facts `tools/bounds_proven.nika` reads, and what
/// `tools/bounds_matched.nika` reads of the ledgers ([`ledger_reads`]), so
/// the lowering, which hands the package's ledger with its dependencies in
/// it, asks what the ledger's proof, handed them apart, answered (#4276).
fn question_of(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    alike: Option<&Alike>,
) -> Vec<u64> {
    question_asked(
        parsed,
        beside,
        facts_read(facts, ledgers)[0],
        opened_reads(ledgers, alike),
    )
}

/// [`question_of`] of what the walk reads of the facts and of the ledgers,
/// worked out ([`facts_read`], [`ledger_reads`]).
fn question_asked(parsed: &Parsed, beside: &[&Parsed], facts: u64, reads: u64) -> Vec<u64> {
    use std::fmt::Write as _;
    use std::hash::Hasher as _;
    let mut files = Digest(std::hash::DefaultHasher::new());
    let _ = write!(files, "{} {}", unit_of(parsed), parsed.program.items.len());
    // What the other files' calls proved, and what they ask (#1402).
    let across = across_of(parsed);
    let _ = write!(files, " {:?}", across.taken);
    // What the walks over fields and returns found, handed (#3840).
    let _ = write!(files, " {:?} {:?}", across.own, across.returns);
    for function in &across.foreign {
        let _ = write!(files, " {:?}", function.name);
    }
    for other in beside.iter().filter(|p| !std::ptr::eq(**p, parsed)) {
        let _ = write!(files, " {}", unit_of(other));
    }
    vec![files.0.finish(), facts, reads]
}

/// **What the walk reads of `layers`**, as one number (#4276): each
/// function by its key, as `bm_key_reads` reads its entries in every
/// layer, hashed apart and summed, one that reads as nothing left out. So
/// two lists that hand the walk the same functions read alike, however
/// they are split into layers: the ledger's proof hands a unit's published
/// contracts, the package's ledger and the library apart, its lowering the
/// package's ledger with the published contracts and the dependencies in
/// it and `std` after; the described functions only the first hands read
/// as nothing. Where `hashed` holds a layer, the layers from it on are read
/// once for every question that reads them (#4224), and only the keys of
/// the layers before it again.
fn ledger_reads(layers: &[&nikaia_compiler::ty::Ledger], hashed: Option<&Hashed>) -> u64 {
    if let Some(known) = hashed
        && let Some(from) = layers.iter().position(|l| std::ptr::eq(*l, known.ledger))
    {
        let tail: Vec<usize> = layers[from..]
            .iter()
            .map(|l| std::ptr::from_ref(*l) as usize)
            .collect();
        let (held, reads) = known
            .reads
            .get_or_init(|| (tail.clone(), reads_from(layers, from)));
        if *held == tail {
            return reads_before(layers, from, reads);
        }
    }
    reads_from(layers, 0).1
}

/// What the walk reads of `key` in every one of `layers`, hashed; 0 where
/// it reads as nothing.
fn key_reads(layers: &[&nikaia_compiler::ty::Ledger], key: &str) -> u64 {
    use std::hash::Hasher as _;
    let entries: Vec<&nikaia_compiler::ty::FnContract> =
        layers.iter().filter_map(|l| l.functions.get(key)).collect();
    let text = nikaia_compiler::bounds_matched::bm_key_reads(key, &entries);
    if text.is_empty() {
        return 0;
    }
    let mut out = std::hash::DefaultHasher::new();
    out.write(key.as_bytes());
    out.write_u8(0xff);
    out.write(text.as_bytes());
    out.finish()
}

/// The [`KeyReads`] of the keys the layers from `from` on have.
fn reads_from(layers: &[&nikaia_compiler::ty::Ledger], from: usize) -> KeyReads {
    let mut each = HashMap::new();
    let mut sum = 0u64;
    for (at, layer) in layers.iter().enumerate().skip(from) {
        for key in layer.functions.keys() {
            if layers[from..at]
                .iter()
                .any(|l| l.functions.contains_key(key))
            {
                continue;
            }
            let read = key_reads(layers, key);
            sum = sum.wrapping_add(read);
            each.insert(key.clone(), read);
        }
    }
    (each, sum)
}

/// The sum over all `layers`, of which `reads` holds those from `from` on:
/// only the keys of the layers before it are read again.
fn reads_before(layers: &[&nikaia_compiler::ty::Ledger], from: usize, reads: &KeyReads) -> u64 {
    let (each, mut sum) = (&reads.0, reads.1);
    let mut seen = HashSet::new();
    for layer in &layers[..from] {
        for key in layer.functions.keys() {
            if seen.insert(key) {
                let before = each.get(key).copied().unwrap_or(0);
                sum = sum
                    .wrapping_sub(before)
                    .wrapping_add(key_reads(layers, key));
            }
        }
    }
    sum
}

/// [`ledger_reads`] of a file's published contracts, its package's ledger
/// and the library, the last two read once for every file `alike` is
/// handed to.
fn opened_reads(layers: &[&nikaia_compiler::ty::Ledger], alike: Option<&Alike>) -> u64 {
    match alike {
        Some(alike) if layers.len() == 3 => {
            let reads = alike.reads.get_or_init(|| reads_from(&layers[1..], 0));
            reads_before(layers, 1, reads)
        }
        _ => ledger_reads(layers, None),
    }
}

/// **What a walk reads of the checker's facts and of each ledger**, each
/// hashed once plain, for [`question_of`], and twice salted, for
/// [`walk_key`] (ADR-prover-loops-v1 D19); one pass for the three
/// (#3942).
struct Asked {
    read: [u64; 3],
    ledgers: Vec<[u64; 3]>,
}

/// [`Asked`] of `facts` and `ledgers`; a ledger `hashed` holds is not read
/// again (#4224).
fn asked_of(
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    hashed: Option<&Hashed>,
) -> Asked {
    Asked {
        read: facts_read(facts, ledgers),
        // **The ledgers before the last read as one** (#4174): a unit's
        // published contracts before the package's ledger ask what the
        // package's ledger with them added asks, as the lowering hands it.
        ledgers: match ledgers.split_last() {
            None => Vec::new(),
            Some((last, [])) => vec![ledger_hashes(&[*last], hashed)],
            Some((last, before)) => vec![
                ledger_hashes(before, hashed),
                ledger_hashes(&[*last], hashed),
            ],
        },
    }
}

/// The facts the walks are handed, and no other (#4776), hashed
/// ([`hashed_thrice`]).
fn facts_read(
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
) -> [u64; 3] {
    use nikaia_compiler::bounds_proven::bp_facts_text;
    hashed_thrice(|out| {
        use std::fmt::Write as _;
        let twins = text_twins_alike(ledgers);
        let _ = out.write_str(&bp_facts_text(facts, twins));
    })
}

/// What `write` writes, hashed plain and twice salted: the salts follow the
/// text, each into a copy of the hasher that read it once.
fn hashed_thrice(write: impl FnOnce(&mut Digest)) -> [u64; 3] {
    use std::hash::Hasher as _;
    let mut out = Digest(std::hash::DefaultHasher::new());
    write(&mut out);
    let salted = |salt: &[u8]| {
        let mut copy = out.0.clone();
        copy.write(salt);
        copy.finish()
    };
    [out.0.finish(), salted(b"one"), salted(b"two")]
}

/// Whether the walk reads a `String` method of `ledgers` as its `str` twin:
/// the last ledger's twins agree (`bm_text_twins_agree`; `std`'s worked out
/// once), and no ledger before it, which would answer first, names either.
fn text_twins_alike(ledgers: &[&nikaia_compiler::ty::Ledger]) -> bool {
    use nikaia_compiler::bounds_matched::{bm_names_text, bm_text_twins_agree};
    static STD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let Some((last, before)) = ledgers.split_last() else {
        return true;
    };
    let agree = if std::ptr::eq(*last, crate::build_state::std_ledger()) {
        *STD.get_or_init(|| bm_text_twins_agree(last))
    } else {
        bm_text_twins_agree(last)
    };
    agree && !before.iter().any(|ledger| bm_names_text(ledger))
}

/// What [`question_of`] and [`walk_key`] read of `layers` read as one
/// ledger: each function by its key, from the first layer that has it,
/// hashed apart ([`function_hashes`]) and summed, so the sum does not
/// depend on how the functions are split into layers. A layer before
/// another holds that one's functions with only their contracts added to
/// (`prove_run::published_only`, #4174), so the signatures the walk reads of
/// every layer are those it reads of the first, and `[published, own]` asks
/// what the lowering's one ledger of both asks. A layer `hashed` holds is
/// not read again, only the functions a layer before it shadows (#4224);
/// `std`'s, the same in every question, worked out once, and the library a
/// package is proved against once for the package (#727).
fn ledger_hashes(layers: &[&nikaia_compiler::ty::Ledger], hashed: Option<&Hashed>) -> [u64; 3] {
    static STD: std::sync::OnceLock<[u64; 3]> = std::sync::OnceLock::new();
    if let [ledger] = layers
        && std::ptr::eq(*ledger, crate::build_state::std_ledger())
    {
        return *STD.get_or_init(|| ledger_sums(ledger));
    }
    if let ([ledger], Some(known)) = (layers, hashed)
        && std::ptr::eq(*ledger, known.library)
    {
        return *known.library_sums.get_or_init(|| ledger_sums(ledger));
    }
    let mut sums = [0; 3];
    for (at, layer) in layers.iter().enumerate() {
        let before = &layers[..at];
        let shadowed = |key: &String, layers: &[&nikaia_compiler::ty::Ledger]| {
            layers.iter().any(|l| l.functions.contains_key(key))
        };
        match hashed.filter(|h| std::ptr::eq(h.ledger, *layer)) {
            Some(known) => {
                added(&mut sums, known.sums, false);
                for (shown, earlier) in before.iter().enumerate() {
                    for key in earlier.functions.keys() {
                        if let Some(c) = layer.functions.get(key)
                            && !shadowed(key, &before[..shown])
                        {
                            added(&mut sums, function_hashes(key, c), true);
                        }
                    }
                }
            }
            None => {
                for (key, c) in layer.functions.iter() {
                    if !shadowed(key, before) {
                        added(&mut sums, function_hashes(key, c), false);
                    }
                }
            }
        }
    }
    sums
}

/// **A ledger's hashes, worked out once** for every question that reads it
/// ([`ledger_hashes`], #4224): the package's ledger, fixed while the
/// package is proved, is read by every unit's questions, and hashing it
/// again for each made the questions quadratic in the package's size.
/// It borrows the ledger, so the ledger cannot change or go while it lives.
pub struct Hashed<'a> {
    ledger: &'a nikaia_compiler::ty::Ledger,
    sums: [u64; 3],
    /// The library the package is proved against, `std`'s ledger with what
    /// the build knows beside it, and its hashes: every unit's questions
    /// read it too, and it is no smaller than `std` (#727).
    library: &'a nikaia_compiler::ty::Ledger,
    library_sums: std::sync::OnceLock<[u64; 3]>,
    /// What the walk reads of the layers from `ledger` on, by their
    /// addresses: each key's part and the sum ([`ledger_reads`]).
    reads: std::sync::OnceLock<ReadsHeld>,
    /// The package's files as its walks read them, and what each says of
    /// itself, of the others and of the ledgers ([`viewed`]).
    units: &'a [&'a Parsed],
    besides: Vec<&'a nikaia_compiler::bounds_frame::BoundsBeside>,
    said: Vec<std::sync::OnceLock<nikaia_compiler::walk_view::WalkOwn>>,
    index: std::sync::OnceLock<nikaia_compiler::walk_view::WalkIndex>,
    own_words: std::sync::OnceLock<nikaia_compiler::walk_view::WalkLedger>,
    library_words: std::sync::OnceLock<nikaia_compiler::walk_view::WalkLedger>,
    /// What every walk handed the package whole reads alike, built by the
    /// first of them ([`alike_of`], #5048).
    shared: std::sync::OnceLock<Alike>,
}

/// The layers' addresses, and what is read of them.
type ReadsHeld = (Vec<usize>, KeyReads);

impl<'a> Hashed<'a> {
    /// The hashes of `ledger`, the package's of `units`, proved against
    /// `library`.
    pub fn of(
        ledger: &'a nikaia_compiler::ty::Ledger,
        library: &'a nikaia_compiler::ty::Ledger,
        units: &'a [&'a Parsed],
    ) -> Self {
        Hashed {
            ledger,
            sums: ledger_sums(ledger),
            library,
            library_sums: std::sync::OnceLock::new(),
            reads: std::sync::OnceLock::new(),
            units,
            besides: units.iter().map(|unit| unit.bounds_beside()).collect(),
            said: units.iter().map(|_| std::sync::OnceLock::new()).collect(),
            index: std::sync::OnceLock::new(),
            own_words: std::sync::OnceLock::new(),
            library_words: std::sync::OnceLock::new(),
            shared: std::sync::OnceLock::new(),
        }
    }

    /// Where `parsed` stands among the package's files.
    fn place_of(&self, parsed: &Parsed) -> Option<usize> {
        place_among(parsed, self.units).map(|at| at as usize)
    }
}

/// Every function of `ledger`, hashed ([`function_hashes`]) and summed.
fn ledger_sums(ledger: &nikaia_compiler::ty::Ledger) -> [u64; 3] {
    let mut sums = [0; 3];
    for (key, c) in ledger.functions.iter() {
        added(&mut sums, function_hashes(key, c), false);
    }
    sums
}

/// `more` added to (or taken from) `sums`, each wrapping.
fn added(sums: &mut [u64; 3], more: [u64; 3], taken: bool) {
    for (sum, more) in sums.iter_mut().zip(more) {
        *sum = if taken {
            sum.wrapping_sub(more)
        } else {
            sum.wrapping_add(more)
        };
    }
}

/// What the walk reads of one function of a ledger (its signature,
/// `ensures`, `ensures_each`, `requires`, `from`, `height`), by its key
/// ([`hashed_thrice`]).
fn function_hashes(key: &str, c: &nikaia_compiler::ty::FnContract) -> [u64; 3] {
    hashed_thrice(|out| {
        use std::fmt::Write as _;
        let _ = write!(
            out,
            "{key:?}{:?}",
            (
                &c.signature,
                &c.ensures,
                &c.ensures_each,
                &c.requires,
                &c.from,
                &c.height
            )
        );
    })
}

/// A hasher written to as text, so a `Debug` form is hashed without being
/// built.
struct Digest(std::hash::DefaultHasher);

impl std::fmt::Write for Digest {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        std::hash::Hasher::write(&mut self.0, s.as_bytes());
        Ok(())
    }
}

/// [`proven`], with the goals of the bytes `trace` (`[from, to]` of the
/// line `--bounds-trace` asks about, #1495) written into `Proven::trace`.
pub fn proven_traced(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    nonnegative: &BTreeSet<i64>,
    through_loops: bool,
    trace: &[i64],
) -> Proven {
    proven_asked(
        parsed,
        beside,
        facts,
        ledgers,
        nonnegative,
        through_loops,
        trace,
        false,
    )
}

/// [`proven_traced`], with each type's rules and why written into
/// `Proven::rules` where `rules` asks (`--asserts`, ADR-369 D5).
#[allow(clippy::too_many_arguments)]
pub fn proven_asked(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    nonnegative: &BTreeSet<i64>,
    through_loops: bool,
    trace: &[i64],
    rules: bool,
) -> Proven {
    proven_run(
        parsed,
        beside,
        None,
        None,
        facts,
        ledgers,
        nonnegative,
        through_loops,
        trace,
        rules,
        false,
    )
}

/// **The indices a proof would rest on what another package may write**
/// ([ADR-prover-found-facts-v1](../../docs/specification/adr/adr-prover-found-facts-v1.md)
/// D3 as amended on 2026-12-17 and on 2026-12-20, #4009, #4221): a second
/// walk, with the `pub` fields of `pub` types made rule candidates; each
/// index it proved by a rule over such a field, with the fields. For the
/// `--bounds` report and the `NK1316` sites alike, so walked once per
/// file ([`OPENED`]), and not through loops: it only names the fields of a
/// site the walk through loops left open. It asks in the book open here, as
/// the first walk does, and keeps its rules there under a phase of its own.
pub fn proven_opened(
    parsed: &Parsed,
    beside: &[&Parsed],
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    alike: Option<(&Alike, i64)>,
) -> BTreeMap<i64, String> {
    let mut question = question_of(parsed, beside, facts, ledgers, alike.map(|(a, _)| a));
    question.push(u64::from(crate::proofs::book_open()));
    let key = unit_of(parsed);
    let held = OPENED.lock().ok().and_then(|all| {
        all.as_ref()?
            .get(&key)
            .filter(|(asked, _)| *asked == question)
            .map(|(_, opened)| opened.clone())
    });
    if let Some(opened) = held {
        return opened;
    }
    let opened = proven_run(
        parsed,
        beside,
        None,
        alike,
        facts,
        ledgers,
        &BTreeSet::new(),
        false,
        &[],
        false,
        true,
    )
    .opened;
    if let Ok(mut all) = OPENED.lock() {
        all.get_or_insert_with(HashMap::new)
            .insert(key, (question, opened.clone()));
    }
    opened
}

/// **What [`proven_opened`] found of each unit**, with the question it
/// answered ([`question_of`], and whether a book was open): the report and
/// the `NK1316` sites read one walk (#4221).
type Opened = (Vec<u64>, BTreeMap<i64, String>);
static OPENED: std::sync::Mutex<Option<HashMap<usize, Opened>>> = std::sync::Mutex::new(None);

#[allow(clippy::too_many_arguments)]
fn proven_run(
    parsed: &Parsed,
    beside: &[&Parsed],
    view: Option<&WalkView>,
    alike: Option<(&Alike, i64)>,
    facts: &nikaia_compiler::check_facts::CheckFacts,
    ledgers: &[&nikaia_compiler::ty::Ledger],
    nonnegative: &BTreeSet<i64>,
    through_loops: bool,
    trace: &[i64],
    rules: bool,
    opened: bool,
) -> Proven {
    let counters = std::cell::RefCell::new(HashMap::new());
    let fold_below = std::cell::RefCell::new(BTreeMap::new());
    let across = across_seen(parsed, view);
    let (shared, at) = alike_handed(alike);
    let seen = ledgers_seen(view, ledgers);
    let seen: Vec<_> = seen.iter().collect();
    let none = Found {
        field_bounds: BTreeMap::new(),
        returning: BTreeSet::new(),
        returns: BTreeMap::new(),
    };
    let all = nikaia_compiler::bounds_proven::bounds_proven(
        &parsed.program,
        &parsed.interner,
        // **Only the other files** (ADR-prover-found-facts-v1 D11): a caller that hands the
        // whole package (`modules.rs`, the emitter's `ContractsHost`) names
        // this file among them, and read beside itself each field it declares
        // is "declared in a file beside", no rule's candidate (#2447).
        &beside_seen(parsed, beside, view),
        shared,
        at,
        &across.foreign.iter().collect::<Vec<_>>(),
        &across.taken,
        across.own.is_some(),
        across.own.as_ref().unwrap_or(&none),
        &across.returns,
        facts,
        if view.is_some() { &seen } else { ledgers },
        nonnegative,
        through_loops,
        crate::project::kani_asked(),
        trace,
        rules,
        opened,
        &crate::proofs::file_here(),
        &crate::proofs::rules_here(),
        &mut |text, names| crate::prove::condition_nodes(text, names),
        &mut |arena, known, goal| crate::proofs::ask(arena, known, goal),
        &mut |function, at, how, arena, known, goal| {
            crate::proofs::in_function(function, at as usize, || {
                crate::proofs::ask_walk(arena, known, goal, how)
            })
        },
        &mut |function, at, texts, how| {
            crate::proofs::in_function(function, at as usize, || crate::proofs::walked(texts, how))
        },
        &mut |pass| crate::proofs::walk_passed(parsed, pass),
        &mut |body, symbols| {
            let Some(key) = body_key(body) else { return };
            let known: HashSet<String> =
                symbols.iter().map(|s| parsed.text(*s).to_text()).collect();
            let at = std::ptr::from_ref(body) as usize;
            // The same body told again (its parameters found floored after
            // the first walk, a walk over again) says what holds now; two
            // bodies that start with the same statement keep only what both
            // know (`{ { … } }`).
            counters
                .borrow_mut()
                .entry(key)
                .and_modify(|(held_at, held): &mut (usize, HashSet<String>)| {
                    if *held_at == at {
                        held.clone_from(&known);
                    } else {
                        held.retain(|n| known.contains(n));
                    }
                })
                .or_insert((at, known));
        },
        &mut |handed| {
            let (sites, below) =
                crate::fold_bound::proven_counters(parsed, &facts.arithmetic, handed);
            fold_below.borrow_mut().extend(below);
            sites
        },
    );
    Proven {
        indices: all.indices.into_iter().collect(),
        arithmetic: all.arithmetic.into_iter().collect(),
        nonnegative: all.nonnegative.into_iter().collect(),
        negations: all.negations.into_iter().collect(),
        conversions: all.conversions.into_iter().collect(),
        appends_open: all.appends_open.into_iter().collect(),
        nonnegative_locals: counters
            .into_inner()
            .into_iter()
            .map(|(key, (_, known))| (key, known))
            .collect(),
        calls: all.calls,
        derived: all.derived,
        gates: all.gates,
        across: all.across,
        refused: all.refused,
        trace: all.trace,
        rules: all.rules,
        opened: all.opened,
        kani_loops: all.kani_loops,
        below: fold_below.into_inner(),
        work: all.work,
    }
}
