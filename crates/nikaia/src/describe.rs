#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/describe.rs
//
// `nikaia describe <crate>` — a draft ledger for a Rust crate's boundary
// ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D2-D4).
//
// ## What it is for
//
// D1 refuses a call into a crate nothing describes and names this command. What
// the command writes is `contracts/<crate>.contracts`, the file every analysis
// then reads at that boundary — the crossing verdict, `keeps`, `sync` and
// `throws` stop failing closed on a call whose signature answers plainly.
//
// ## What it reads, and what it cannot
//
// **The crate's sources**, because D4's better half is not available: rustdoc's
// JSON is unstable, and [ADR-001](../../docs/specification/adr/adr-001.md) D1
// does not give up a stable-only toolchain for it.
//
// **They are read by a grammar written in Nikaia**
// ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D13):
// `crates/nikaia-compiler/src/rust.nika`, lowered ahead of time and reached
// from here as an ordinary Rust module — `nikaia_compiler::rust`, a call and
// nothing else ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D16). What
// stood here before was a hand-written character scanner that matched `pub fn`
// at the start of a line and counted braces without knowing what a brace is;
// on one crate it wrote entries for **four functions that do not exist**
// (`crates/nikaia/tests/describing.rs`).
//
// What is left that it cannot do:
//
//   * an item a **macro** generates is not in the text and is not found. That
//     limit is [ADR-001](../../docs/specification/adr/adr-001.md) D1's and not
//     the parser's: it survives `syn` too, for the reason rustdoc's JSON is out
//     of reach;
//   * a signature this cannot translate is written `?`, which is the absence of
//     a claim and never a guess (D4's own sentence);
//   * a **method** is not described: what an `impl`'s `pub fn` is at a foreign
//     boundary is D4's own question and nothing here asks it. The parser reads
//     them; this does not write them down.
//   * a **macro** is still the only one. The `mod`-path limit is **closed**: a
//     module is a block or a file, `src/foo/bar.rs` is `foo::bar`, and whether
//     a caller may write it is read from the `pub mod foo;` in its parent. A
//     module nothing declares is **not** offered, which is fail-closed and
//     [ADR-010](../../docs/specification/adr/adr-010.md) D1's polarity — the
//     absence is *nobody said this is public*.
//
// Each of those is D5's case: the draft is **committed and reviewed like code**,
// and a `?` in it is a person's to fill. A describer that guessed would put a
// claim in a file nobody wrote, which is the one thing a boundary description
// may not do.
//
// **And the direction that matters more than dropping what is not there**: a
// `pub use` is read, and what it carries out of a private `mod` is offered
// under the name it gives. Refusing a call a crate really answers is
// [Part III C.4](../../docs/specification/30-nikaia-tooling.md), and the
// scanner refused every one of them.
//
// ## Which way it errs
//
// Fail-closed, everywhere the signature is silent: no `touches` (which reads as
// *touches everything*), no `locks` (that column's third answer), and no
// `crosses` (the absence is *nobody said*, never *it may not*). A Rust
// signature cannot tell anybody any of the three, and reading silence as
// "nothing" is the polarity [ADR-010](../../docs/specification/adr/adr-010.md)
// D1 forbids.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use nikaia_compiler::ty::{Ledger, Notes};

use nikaia_compiler::describe::{self, DescribeHost};
use nikaia_compiler::surface;
use nikaia_std::rt::exec::block_on;

/// What a run of the command did, for the line it prints.
#[derive(Debug)]
pub struct Described {
    /// Where the draft was written — empty from [`draft`], which writes
    /// nothing.
    pub path: PathBuf,
    /// The crate's version, as the manifest declares it or `"?"`.
    pub version: String,
    /// How many functions and types the draft carries.
    pub functions: usize,
    pub types: usize,
    /// The names the program writes that no `pub` signature answered — D5's
    /// `?`, named so a reviewer knows what to fill rather than what to find.
    pub unanswered: Vec<String>,
    /// What the describer **saw and did not claim**
    /// ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D8, D10), written
    /// into the file as comments.
    pub notes: Notes,
    /// The crate's own reviewed ledger, where the description was adopted
    /// from one rather than drafted (ADR-rust-boundary-1 D22).
    pub adopted: Option<PathBuf>,
    /// The calls into the package's own Rust that is narrower than
    /// `pub(crate)` (ADR-rust-boundary-1 D24), which got no entry.
    pub narrow: Vec<String>,
}

/// The file a crate ships its reviewed description in, beside its
/// `Cargo.toml` (ADR-rust-boundary-1 D22); its `[sources]` are in `nikaia.derived`.
pub const SHIPPED: &str = "nikaia.contracts";

/// Write `contracts/<crate>.contracts` for the crate the program calls.
pub fn describe(root: &Path, crate_word: &str) -> Result<Described> {
    if crate_word == "crate" {
        return describe_own(root);
    }
    if let Some(adopted) = adopt(root, crate_word)? {
        return Ok(adopted);
    }
    let (ledger, mut written) = draft(root, crate_word)?;
    let directory = root.join(crate::project::CONTRACTS);
    std::fs::create_dir_all(&directory).with_context(|| format!("{}", directory.display()))?;
    let path = directory.join(format!("{crate_word}.contracts"));
    std::fs::write(
        &path,
        nikaia_compiler::ledger_text::description_text(
            &ledger,
            crate_word,
            &written.version,
            &written.notes,
        ),
    )
    .with_context(|| format!("{}", path.display()))?;
    // **And what it was written from, beside it** (ADR-251 D1): the crate's
    // sources by hash, which `sources_that_moved` compares a later build with.
    let derived = crate::contracts::derived_path(&path);
    std::fs::write(
        &derived,
        nikaia_compiler::ledger_text::derived_text(&ledger),
    )
    .with_context(|| format!("{}", derived.display()))?;
    written.path = path;
    Ok(written)
}

/// **`nikaia describe crate`** (ADR-rust-boundary-1 D27): the package's own
/// Rust, drafted by `describe_own` in Nikaia, written as
/// `contracts/crate.contracts`, or beside it as `crate.draft.contracts`
/// where a reviewed one is there: never over it (D5).
fn describe_own(root: &Path) -> Result<Described> {
    let manifest = crate::manifest::Manifest::read(&root.join("nikaia.toml"))
        .with_context(|| format!("{}/nikaia.toml", root.display()))?;
    let Some(rust_root) = manifest
        .file()
        .rust_library
        .as_ref()
        .and_then(|t| t.root.clone())
    else {
        bail!(
            "`nikaia describe crate` describes the package's own Rust, and this package has none: its `nikaia.toml` names no `[rust-library] root`."
        );
    };
    let own = block_on(describe::describe_own(
        root,
        &rust_root,
        crate::project::CONTRACTS,
        &Host,
    ))
    .map_err(|thrown| anyhow::anyhow!("{thrown}"))?;
    let mut ledger = crate::ledger_columns::ledger_empty();
    ledger.inference = "described-from-signatures".to_text();
    ledger.sources = own.sources;
    ledger.functions = own.drafted.functions;
    let directory = root.join(crate::project::CONTRACTS);
    std::fs::create_dir_all(&directory).with_context(|| format!("{}", directory.display()))?;
    let reviewed = directory.join("crate.contracts");
    let path = if reviewed.exists() {
        directory.join("crate.draft.contracts")
    } else {
        reviewed
    };
    let version = manifest.file().version.to_string();
    let notes = own.drafted.notes;
    std::fs::write(
        &path,
        nikaia_compiler::ledger_text::description_text(&ledger, "crate", &version, &notes),
    )
    .with_context(|| format!("{}", path.display()))?;
    let derived = crate::contracts::derived_path(&path);
    std::fs::write(
        &derived,
        nikaia_compiler::ledger_text::derived_text(&ledger),
    )
    .with_context(|| format!("{}", derived.display()))?;
    Ok(Described {
        path,
        version,
        functions: ledger.functions.len(),
        types: 0,
        unanswered: own.drafted.unanswered,
        notes,
        adopted: None,
        narrow: own.narrow,
    })
}

/// **The crate's own reviewed ledger, where it ships one** (ADR-rust-boundary-1 D22):
/// `nikaia.contracts` beside the `Cargo.toml` of a `path` dependency, copied
/// into `contracts/<crate>.contracts` with its `nikaia.derived`. Nothing where
/// the crate ships none, and the caller drafts.
///
/// **Checked before it is copied, as the build checks the copy** (D5): a
/// ledger that names another version than the crate's, or whose recorded
/// sources hash differently from the crate's own, describes code that is no
/// longer there, and is refused rather than believed.
fn adopt(root: &Path, crate_word: &str) -> Result<Option<Described>> {
    let manifest = crate::manifest::Manifest::read(&root.join("nikaia.toml"))
        .with_context(|| format!("{}/nikaia.toml", root.display()))?;
    let (declared, value) = rust_dependency(&manifest, crate_word)?;
    let Some(path) = value.get("path").and_then(toml::Value::as_str) else {
        return Ok(None);
    };
    let shipped = without_dots(&root.join(path)).join(SHIPPED);
    if !shipped.is_file() {
        return Ok(None);
    }
    let text =
        std::fs::read_to_string(&shipped).with_context(|| format!("{}", shipped.display()))?;
    let Some(ledger) = crate::contracts::read_beside(&shipped) else {
        bail!(
            "`{declared}` ships {}, and it doesn't read as a ledger. Fix it in the crate, \
             or remove it so that `nikaia describe` drafts a description for this project.",
            shipped.display()
        );
    };
    let sources = crate_sources(root, &value, crate_word, &declared)?;
    // **The checks are Nikaia's** (`tools/describe.nika`, #125): the version
    // the `# crate:` header names, the `[sources]` beside it and their hashes
    // against the crate's own.
    let derived = crate::contracts::derived_path(&shipped);
    if let Some(refusal) = describe::describe_adopt_refusal(
        &declared,
        crate_word,
        &shipped,
        &derived,
        &text,
        &sources.version,
        &ledger,
        &sources.files,
    ) {
        bail!("{refusal}");
    }

    let directory = root.join(crate::project::CONTRACTS);
    std::fs::create_dir_all(&directory).with_context(|| format!("{}", directory.display()))?;
    let path = directory.join(format!("{crate_word}.contracts"));
    std::fs::write(&path, &text).with_context(|| format!("{}", path.display()))?;
    let copy = crate::contracts::derived_path(&path);
    std::fs::copy(&derived, &copy).with_context(|| format!("{}", copy.display()))?;

    let unanswered = describe::describe_unanswered(
        &names_the_program_writes(root, crate_word)?,
        crate_word,
        &ledger,
    );
    Ok(Some(Described {
        path,
        version: sources.version,
        functions: ledger.functions.len(),
        types: ledger.types.len(),
        unanswered,
        notes: Notes::empty(),
        adopted: Some(shipped),
        narrow: Vec::new(),
    }))
}

/// The same draft, **without writing it**.
///
/// Split out because the interesting assertion is the file's *contents* and
/// every test that made one would otherwise have to write into a tree and take
/// it back out again — including the one that matters most, which reads the
/// repository's own `examples/foreign-runtime/shim` and would have to put the
/// reviewed file back afterwards.
pub fn draft(root: &Path, crate_word: &str) -> Result<(Ledger, Described)> {
    let manifest = crate::manifest::Manifest::read(&root.join("nikaia.toml"))
        .with_context(|| format!("{}/nikaia.toml", root.display()))?;
    let (declared, value) = rust_dependency(&manifest, crate_word)?;
    let sources = crate_sources(root, &value, crate_word, &declared)?;

    let wanted = names_the_program_writes(root, crate_word)?;
    let mut surface = surface::empty();
    let mut hashes = BTreeMap::new();
    for (relative, text) in &sources.files {
        hashes.insert(
            relative.clone(),
            String::from(orchestrator::cache::sha256_hex(text.as_bytes())),
        );
        // **Read by the grammar, offered by `tools/surface.nika`** (ADR-rust-boundary-1
        // D3-D4): this drives the two and hands the items between them.
        let items = nikaia_compiler::rust::file(text)
            .map_err(|error| anyhow::anyhow!("{relative}: {error}"))?;
        surface::read_items(&mut surface, relative, &items);
    }
    surface::resolve(&mut surface);

    // **What the description holds is Nikaia's** (`tools/describe.nika`,
    // #125): the entries, the types they name and what the describer saw and
    // did not claim ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D8,
    // D10). The header is this file's.
    let drafted = describe::drafted(&surface, crate_word, &wanted);
    let mut ledger = crate::ledger_columns::ledger_empty();
    ledger.inference = "described-from-signatures".to_text();
    ledger.sources = hashes;
    describe::describe_into(&mut ledger, &drafted);
    let (unanswered, notes) = (drafted.unanswered, drafted.notes);

    let described = Described {
        path: PathBuf::new(),
        version: sources.version,
        functions: ledger.functions.len(),
        types: ledger.types.len(),
        unanswered,
        notes,
        adopted: None,
        narrow: Vec::new(),
    };
    Ok((ledger, described))
}

/// The manifest's declaration for this crate, under the name a program writes.
///
/// The key is the manifest's and the word is Cargo's, which is the translation
/// D1 already makes: `hyper-shim` in the manifest is `hyper_shim` in a program.
fn rust_dependency(
    manifest: &crate::manifest::Manifest,
    crate_word: &str,
) -> Result<(String, toml::Value)> {
    // **Which entry, and the refusals, are Nikaia's** (`tools/describe.nika`,
    // #125); the `toml` value Cargo is handed is this crate's.
    let key = describe::describe_rust_dependency(manifest.file(), crate_word)
        .map_err(|thrown| anyhow::anyhow!("{thrown}"))?;
    match manifest.dependencies().get(&key) {
        Some(crate::manifest::Dependency::Rust(value)) => Ok((key, value.clone())),
        _ => unreachable!("`{key}` was answered as a Rust crate"),
    }
}

/// The crate's `.rs` files, by their path inside the crate.
struct Sources {
    version: String,
    files: BTreeMap<String, String>,
}

/// Where the crate's sources are, and every `.rs` under its `src/`.
///
/// **A `path` dependency only**, and that is this step's honest scope rather
/// than a gap: a version dependency's sources are in Cargo's registry cache,
/// under a layout this compiler does not resolve — [ADR-002](../../docs/specification/adr/adr-002.md)
/// D1 hands versions to Cargo and never resolves one itself, and a describer
/// that guessed at that cache's shape would be resolving one.
///
/// The path is **relative to `nikaia.toml`**
/// ([ADR-286](../../docs/specification/adr/adr-286.md) D16), as a Nikaia
/// package's is and as anybody would guess. It used to be relative to the
/// generated manifest, which put this reader and Cargo in two different
/// directories for one crate's sources — and only this one had a test.
fn crate_sources(root: &Path, value: &toml::Value, crate_word: &str, key: &str) -> Result<Sources> {
    // **Where the sources are, the refusals and the walk are Nikaia's**
    // (`tools/describe.nika`, #125); the `toml` value's `version` and `path`
    // are read here, and the crate's `Cargo.toml` by `Host::cargo_version`.
    let text = |key: &str| value.get(key).and_then(toml::Value::as_str);
    let found = block_on(describe::describe_crate_sources(
        root,
        text("version"),
        text("path"),
        crate_word,
        key,
        &Host,
    ))
    .map_err(|thrown| anyhow::anyhow!("{thrown}"))?;
    Ok(Sources {
        version: found.version,
        files: found.files,
    })
}

/// **Every description this build reads**, those of each package of `roots`,
/// the program's own first, for the cache key
/// ([ADR-rust-boundary-1](../../docs/specification/adr/adr-rust-boundary-1.md) D5,
/// [ADR-021](../../docs/specification/adr/adr-021.md) D7).
///
/// Empty where the project describes nothing, which is most of them. The files
/// are read in sorted order and their *paths* hash beside their contents, so a
/// description that is deleted misses the key as surely as one that is edited.
///
/// **Why this exists at all**: the file is hand-edited on purpose — D5 says the
/// draft is committed and reviewed like code — and until this it did not reach
/// the cache key, so a reviewer's edit took effect only after the build
/// directory was thrown away. It failed **open**: a description that *dropped*
/// a claim was seen, because a refused build records nothing, while one that
/// *added* a claim hit an entry recorded before the word was there.
pub fn descriptions_beside(roots: &[PathBuf]) -> String {
    block_on(describe::describe_descriptions_beside(roots))
}

/// **Where a described crate's sources are**, for a reader other than the
/// describer: the hash rule compares what a description recorded against what
/// is there now, and *where is there* is this one question.
///
/// `None` for anything this cannot answer — a crate the manifest does not
/// declare, one declared by version, one whose directory is not there. Each of
/// those is an absence rather than a difference, and a refusal may not rest on
/// one ([ADR-281](../../docs/specification/adr/adr-281.md) D34).
pub fn crate_root(root: &Path, crate_word: &str) -> Option<PathBuf> {
    let manifest = crate::manifest::Manifest::read(&root.join("nikaia.toml")).ok()?;
    describe::describe_crate_root(root, manifest.file(), crate_word)
}

/// A path with its `.` and `..` components walked off, without asking the
/// filesystem whether any of it exists (`tools/describe.nika`, #125).
fn without_dots(path: &Path) -> PathBuf {
    describe::describe_without_dots(path)
}

/// The crate's own version, from its `Cargo.toml`.
fn cargo_version(crate_root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(crate_root.join("Cargo.toml")).ok()?;
    let document: toml::Value = toml::from_str(&text).ok()?;
    Some(document.get("package")?.get("version")?.as_str()?.to_text())
}

/// The names of this crate every `.nika` of the project writes, without the
/// crate word in front.
///
/// [`crate::foreign::qualified_names`] is the walk, which is the one `NK2504`
/// runs: what the refusal asks is which crates a program reaches into, and this
/// asks which names of one — the same walk, read one segment further.
fn names_the_program_writes(root: &Path, crate_word: &str) -> Result<BTreeSet<String>> {
    // **The walk is Nikaia's** (`tools/describe.nika`, #125); the parser and
    // the names it writes are this crate's.
    Ok(block_on(describe::describe_names_the_program_writes(
        root,
        crate_word,
        crate::project::CONTRACTS,
        &Host,
    )))
}

/// **What `tools/describe.nika` asks of the compiler**: the names a `.nika`
/// text writes, read by the parser and `foreign::qualified_names`.
struct Host;

impl DescribeHost for Host {
    fn cargo_version(&self, crate_root: &Path) -> Option<String> {
        cargo_version(crate_root)
    }

    fn qualified_names(&self, text: &str) -> Option<Vec<String>> {
        let parsed = crate::parser::parse_to_ast(text).ok()?;
        Some(
            crate::foreign::qualified_names(&parsed)
                .into_keys()
                .collect(),
        )
    }
}
