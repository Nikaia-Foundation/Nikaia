//! Every abort points at the Nikaia line.
//!
//! [ADR-300](../../../docs/specification/adr/adr-300.md).
//! [ADR-300](../../../docs/specification/adr/adr-300.md) decides that a
//! diagnostic names the `.nika` file the user wrote, and the compiler keeps that
//! promise everywhere it *reports* something. An abort at run time was the one
//! path where it could not: there is no compiler left to translate anything, so
//! Rust's own message named the generated file and line.
//!
//! **One table and one hook** (D1, D2). The emitter knows both ends of every line
//! it writes and keeps that knowledge in the program rather than throwing it
//! away; the hook runs on every abort path, so the translation goes in one place
//! and reaches an overflow, an index, a division by zero and a written `panic()`
//! at once. A per-case fix would be four fixes and a fifth the day a fifth abort
//! path arrives.
//!
//! **The hook stays pure** ([ADR-297](../../../docs/specification/adr/adr-297.md)
//! D6 requires it to be `sync`): a binary search in a slice reads no file and
//! takes no lock.

/// One row: a line of the generated file, the `.nika` file it came from as an
/// index into its table's `files`, and the `.nika` line.
///
/// Sorted by the generated line, because the lookup is a binary search and the
/// emitter can sort once at compile time instead of the program sorting at every
/// start. **No pointer in a row** (ADR-300 D9): a position-independent program
/// relocates every pointer of a table at its start, so the file is named once
/// in `files`, and a row costs nothing until a stop reads it.
pub type Site = (u32, u32, u32);

/// **A check the compiler proved, at its place** ([ADR-prover-checks-v2](../../../docs/specification/adr/adr-prover-checks-v2.md)
/// D14): the line and column of the generated file where Rust's panic names
/// it, and what was proved of it as the number of its line in its table's
/// `proofs`.
/// Sorted by line, then column.
pub type Proved = (u32, u32, u32);

/// **A package's table, and the tables of the packages it uses** (ADR-300 D9,
/// #1351).
///
/// A package is a crate of its own beside the program (ADR-286 D19), so its
/// lines are lines of *its* generated file, and a line number alone would be
/// looked up in the wrong table. Each library publishes this as
/// `__NIKAIA_PLACES`, `file` being its generated file as `file!()` names it,
/// `files` the `.nika` files its rows name by index,
/// which is how a panic's location names it too; `beside` holds the tables of
/// the packages it uses, so a program reaches every package through the ones
/// it names. An empty `file` is the program's own table in its first form,
/// which answers for any file.
#[derive(Clone, Copy)]
pub struct Places {
    pub file: &'static str,
    pub files: &'static [&'static str],
    pub sites: &'static [Site],
    /// What the compiler proved of the checks at `proved` (D14), each once,
    /// a line each: one text, so the table holds one pointer for them all.
    pub proofs: &'static str,
    /// The places of the checks the compiler proved, kept at `off` (D14).
    pub proved: &'static [Proved],
    pub beside: &'static [&'static Places],
}

impl From<&'static [Site]> for Places {
    fn from(sites: &'static [Site]) -> Places {
        Places {
            file: "",
            files: &[],
            sites,
            proofs: "",
            proved: &[],
            beside: &[],
        }
    }
}
/// **`panic(message)`**: the program says it has reached a state it has no
/// answer for ([Part III A.2](../../../docs/specification/30-nikaia-tooling.md),
/// Part I 1.3).
///
/// A.2 lists *an explicit `panic()`* beside an index out of range and a
/// division by zero: an unrecoverable error, which is a bug in the program
/// rather than something the world did. It is **not** `throw` — what `throws`
/// carries is recoverable and the caller may catch it (Part I 7.1) — and it is
/// not a testing helper either, whatever `assert` turns out to be.
///
/// It hands back **never**, so it stands where a value is wanted: the right of
/// a `??` is the shape [ADR-collections-v4](../../../docs/specification/adr/adr-collections-v4.md) D12
/// writes it in, where a program that knows a key is present says so.
///
/// The message reaches the hook `report_in_nikaia_terms` installed, so what a
/// reader sees is the Nikaia line rather than this file
/// ([ADR-300](../../../docs/specification/adr/adr-300.md) D10).
#[track_caller]
pub fn panic(message: impl std::fmt::Display) -> ! {
    std::panic!("{message}")
}

/// **A false `assert`**
/// ([ADR-contracts-v1](../../../docs/specification/adr/adr-contracts-v1.md) D1): unrecoverable,
/// as a `panic` is, and saying what only the compiler knew - the claim as it
/// was written and the value of each operand of its comparison, by the name
/// it was written with. The hook above puts the `.nika` line in front.
///
/// ```text
/// src/tally.nika:4: the program stopped: assertion failed: an empty line is blank
///     assert(blank == 1; message: "an empty line is blank")
///     blank is 2
/// ```
#[track_caller]
pub fn assertion_failed(
    written: &str,
    message: Option<&dyn std::fmt::Display>,
    operands: &[(&str, Option<String>)],
) -> ! {
    std::panic!("{}", failed_claim(written, message, operands))
}

/// **A false `assume`, in a build that removes no checks**
/// ([ADR-contracts-v1](../../../docs/specification/adr/adr-contracts-v1.md) D26): stops as a false
/// `assert` does, saying it was an assumption.
#[cold]
#[track_caller]
pub fn assumption_failed(
    written: &str,
    message: Option<&dyn std::fmt::Display>,
    operands: &[(&str, Option<String>)],
) -> ! {
    let mut text = failed_claim(written, message, operands);
    text.replace_range(.."assertion failed".len(), "assumption failed");
    std::panic!("{text}")
}

/// The text [`assertion_failed`] stops with.
fn failed_claim(
    written: &str,
    message: Option<&dyn std::fmt::Display>,
    operands: &[(&str, Option<String>)],
) -> String {
    let mut text = String::from("assertion failed");
    if let Some(message) = message {
        text.push_str(&format!(": {message}"));
    }
    text.push_str(&format!("\n    {written}"));
    for (name, value) in operands {
        if let Some(value) = value {
            text.push_str(&format!("\n    {name} is {value}"));
        }
    }
    text
}

/// **An operand of a claim, printed where it can be**
/// ([ADR-contracts-v1](../../../docs/specification/adr/adr-contracts-v1.md) D1).
///
/// The compiler writes `(&&Operand(&x)).shown()` for each operand of a false
/// `assert`'s comparison, and does not know whether `x`'s type prints: an
/// integer literal's type is settled only below. Method lookup answers it -
/// [`ShownByDebug`] is found first and exists only where the type is `Debug`;
/// [`ShownByNothing`], one reference further down, is the answer otherwise, and
/// the operand is left out of the message rather than the program refused.
pub struct Operand<'a, T: ?Sized>(pub &'a T);

/// The operand prints as the language below writes it: `2`, `"abc"`, `'x'`.
pub trait ShownByDebug {
    fn shown(self) -> Option<String>;
}

impl<T: std::fmt::Debug + ?Sized> ShownByDebug for &&Operand<'_, T> {
    fn shown(self) -> Option<String> {
        Some(format!("{:?}", self.0))
    }
}

/// The operand does not print, and the message says nothing about it.
pub trait ShownByNothing {
    fn shown(self) -> Option<String>;
}

impl<T: ?Sized> ShownByNothing for &Operand<'_, T> {
    fn shown(self) -> Option<String> {
        None
    }
}

/// Install the hook that translates an abort's location.
///
/// **What it does not do is the important half.** A location the table does not
/// know is handed to the hook that was installed before this one - which is
/// Rust's own - so a program is never worse off than it was. The table covers
/// the lines the emitter wrote *from* a Nikaia line; a panic inside `std`'s own
/// Rust, or inside a foreign crate, has no Nikaia line to name and should say so
/// in the words of whoever wrote it.
///
/// `table` is the program's own lines, or with the packages it uses their
/// tables beside it ([`Places`]).
pub fn report_in_nikaia_terms(table: impl Into<Places>) {
    let table = table.into();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // Before standard error (ADR-output-buffering-v1 D3.3, D5.6).
        crate::io::out_panicked();
        let at = info.location();
        let site = at.and_then(|at| find(&table, at.file(), at.line()));
        let Some((file, line)) = site else {
            return previous(info);
        };
        // **The name the run was given the file as** (#2449): the
        // launcher's, read where a panic names a place and not before - a
        // program that never panics never walks its environment for it; std
        // has no way to change the variable in between. Which file it renames
        // is `runtime/abort_lines.nika`'s.
        let shown = std::env::var(crate::env::SHOWN_VAR).unwrap_or_default();
        let shown = crate::runtime::shown_file(file, &shown);
        let file = shown.as_deref().unwrap_or(file);
        // **A check the compiler proved names the proof** where it fails
        // (ADR-prover-checks-v2 D14); the choice is Nikaia's
        // (`runtime/abort_lines.nika`), this hands the place through.
        let said = said(info);
        let said = at
            .and_then(|at| proved(&table, at.file(), at.line(), at.column()))
            .and_then(|what| crate::runtime::proof_failed(what, &said))
            .map(|named| format!("{named}"))
            .unwrap_or(said);
        // **A task's panic ends the task** (ADR-net-serve-v1 D12), and the sentence
        // says which ended.
        if crate::task::in_a_task() {
            eprintln!("{file}:{line}: a task stopped: {said}");
            crate::task::panicked_at(format!("{file}:{line}"));
        } else {
            eprintln!("{file}:{line}: the program stopped: {said}");
        }
    }));
}

/// Install the hook a library inside a WebAssembly module panics through
/// (ADR-284 D35): a panic there traps, and nothing is left to unwind into a
/// status, so the hook hands `keep` what it said, with its `.nika` site where
/// `table` knows it, before the trap. `keep` is the library's own
/// `last_error` (a platform primitive, ADR-platform-layer-v1); the host's
/// binding reads it once the trap reached it.
pub fn report_to_the_caller(table: impl Into<Places>, keep: fn(crate::block::Text)) {
    let table = table.into();
    std::panic::set_hook(Box::new(move |info| {
        let at = info.location();
        let said = said(info);
        let said = at
            .and_then(|at| proved(&table, at.file(), at.line(), at.column()))
            .and_then(|what| crate::runtime::proof_failed(what, &said))
            .map(|named| format!("{named}"))
            .unwrap_or(said);
        let told = match at.and_then(|at| find(&table, at.file(), at.line())) {
            Some((file, line)) => format!("{file}:{line}: the library stopped: {said}"),
            None => format!("the library stopped: {said}"),
        };
        keep(crate::block::Text::from(told));
    }));
}

/// The `.nika` file and line for line `generated` of the generated file
/// `file`: in the table of the package that file is, else in the program's.
pub(crate) fn find(places: &Places, file: &str, generated: u32) -> Option<(&'static str, u32)> {
    for beside in places.beside {
        if let Some(site) = find(beside, file, generated) {
            return Some(site);
        }
    }
    if places.file.is_empty() || places.file == file {
        // The `.nika` lines are Nikaia (`runtime/abort_lines.nika`, #2120): it
        // gives the entry's place in the table, read here without a copy.
        let at = crate::runtime::lookup(places.sites, i64::from(generated), &mut |site: &Site| {
            i64::from(site.0)
        })?;
        let (_, file, line) = places.sites[usize::try_from(at).ok()?];
        return Some((places.files.get(usize::try_from(file).ok()?)?, line));
    }
    None
}

/// What the compiler proved of the check at `line` and `column` of the
/// generated file `file`, where it proved one there (D14): looked up in the
/// table `find` reads that file's lines in.
fn proved(places: &Places, file: &str, line: u32, column: u32) -> Option<&'static str> {
    for beside in places.beside {
        if let Some(what) = proved(beside, file, line, column) {
            return Some(what);
        }
    }
    if places.file.is_empty() || places.file == file {
        let key = crate::runtime::place_key(i64::from(line), i64::from(column));
        let at = crate::runtime::lookup(places.proved, key, &mut |place: &Proved| {
            crate::runtime::place_key(i64::from(place.0), i64::from(place.1))
        })?;
        let (_, _, proof) = places.proved[usize::try_from(at).ok()?];
        return places.proofs.lines().nth(usize::try_from(proof).ok()?);
    }
    None
}

/// What the panic said, in the two shapes a payload comes in.
///
/// `panic!("…")` with no arguments is a `&str`; one with arguments is a `String`.
/// Anything else is something no Nikaia program can produce, and "it stopped" is
/// then the honest whole of what is known.
fn said(info: &std::panic::PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    if let Some(text) = payload.downcast_ref::<&str>() {
        return (*text).to_string();
    }
    if let Some(text) = payload.downcast_ref::<String>() {
        return text.clone();
    }
    "aborted".to_string()
}
