//! **Running a grammar while the program is built is not interpretation**
//! (issue #178, Part II 10.2 A).
//!
//! A grammar could be run here by walking the grammar tree this compiler
//! already holds. **It must not be**, and the reason is not the size of the
//! work. `winnow-grammar` is a code **generator**: its model crate parses the
//! grammar language, validates it, and hands the result to a macro that writes
//! a parser. There is no interpreter in it to borrow — so interpreting would be
//! a **second implementation of the same semantics**, and Part II 10.2's
//! promise that one grammar means the same thing at both stages would stop
//! being a property and become a hope. The disagreements would land in the
//! corners — implicit whitespace, repetition bounds, the commit point, frames
//! and resynchronisation, interning, spans — and would present as *this file
//! parsed while the program was built and fails while it runs*, for the same
//! file and the same grammar.
//!
//! So this compiles the **generated** parser and runs it. Then there is one
//! implementation and the agreement is a tautology rather than a claim.
//!
//! **What it costs is a second compilation**, which [ADR-310](../../../docs/specification/adr/adr-310.md)
//! Q4 named. The sub-project is keyed on what went into it, so the cost is paid
//! when the grammar changes rather than on every build. The compiler already
//! emits Rust and already drives Cargo, so the machinery is not new.
//!
//! **And it needs no new security model.** A grammar's action blocks are
//! Nikaia, and [ADR-287](../../../docs/specification/adr/adr-287.md) already
//! says what a build-time body may do; the bytes come from `asset("…")`, which
//! [ADR-310](../../../docs/specification/adr/adr-310.md) already bounds. What
//! is new here is neither the permission nor the input.

#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

use nikaia_compiler::grammar_inside::{
    grammar_inside_gone, grammar_inside_refusal, grammar_inside_without,
};
use nikaia_compiler::grammar_run::{GrammarRunHost, grammar_run_compile_and_run};
use nikaia_std::rt::exec::block_on;

use crate::ast::Item;
use crate::parser::Parsed;
use nikaia_compiler::ty::Ty;

/// Why a grammar could not be run, where the reason is this compiler's rather
/// than the input's: declared in Nikaia (`tools/check_reports.nika`, ADR-294,
/// #125), the checker's report reads it as it is.
pub use nikaia_compiler::check_reports::CheckWall as Wall;

/// One run: which grammar, which rule, and the bytes.
pub struct Ask<'a> {
    pub grammar: &'a str,
    pub rule: &'a str,
    /// The bytes the parser is pointed at.
    pub input: &'a str,
    /// What the rule declares it hands back, for the dump this generates.
    pub result: &'a Ty,
    /// The program's files, a dependency's among them: what an action may
    /// call of a dependency is compiled in as the module the program names
    /// it by ([ADR-321](../../../docs/specification/adr/adr-321.md) D13).
    pub units: &'a [&'a Parsed],
}

/// Where a build compiles the parsers it runs, and the guard against nesting.
///
/// **One per build**, carried with the rest of what a build may do while it
/// builds. A check handed none builds in the shared one, `user_cache_dir()/
/// build-time` ([ADR-321](../../../docs/specification/adr/adr-321.md) D19);
/// [`BuildTimeDir::none`] is for a caller that asks for no place.
#[derive(Debug, Default)]
pub struct BuildTimeDir {
    at: Option<PathBuf>,
    /// **The library build-time code links against**
    /// ([ADR-321](../../../docs/specification/adr/adr-321.md) D3), built the
    /// first time a `comptime` needs it and kept for the rest of the build.
    bundle: std::sync::OnceLock<Result<crate::comptime_run::Bundle, String>>,
    /// What a `comptime`'s run may spend (ADR-321 D7, D10).
    bounds: crate::comptime_run::Bounds,
}

impl BuildTimeDir {
    /// A build with nowhere to compile a parser.
    pub fn none() -> BuildTimeDir {
        BuildTimeDir::default()
    }

    /// Whether there is anywhere to compile a parser.
    pub fn somewhere(&self) -> bool {
        self.at.is_some()
    }

    /// A build that compiles its parsers under `at`.
    pub fn at(at: impl Into<PathBuf>) -> BuildTimeDir {
        // **Absolute**, because Cargo and `rustc` are started elsewhere
        // (ADR-325 D1).
        let at = at.into();
        BuildTimeDir {
            at: Some(std::path::absolute(&at).unwrap_or(at)),
            bundle: std::sync::OnceLock::new(),
            bounds: crate::comptime_run::Bounds::default(),
        }
    }

    /// The same, with other bounds on what a `comptime`'s run may spend.
    pub fn bounded(self, bounds: crate::comptime_run::Bounds) -> BuildTimeDir {
        BuildTimeDir { bounds, ..self }
    }

    /// Where this build-time directory builds, where it has a place at all.
    pub fn place(&self) -> Option<&Path> {
        self.at.as_deref()
    }

    /// What a `comptime`'s run may spend here.
    pub fn bounds(&self) -> crate::comptime_run::Bounds {
        self.bounds
    }

    /// **The stamp of the bundle a `comptime`'s program links against**
    /// (`ComptimeBundle::stamp`), building the bundle where it is not yet;
    /// `None` where there is nowhere to build or the bundle does not build.
    pub fn bundle_stamp(&self) -> Option<String> {
        let at = self.at.as_ref()?;
        self.bundle
            .get_or_init(|| crate::comptime_run::bundle(at))
            .as_ref()
            .ok()
            .map(|bundle| bundle.stamp.clone())
    }

    /// **Compile and run a `comptime`'s program**
    /// ([ADR-321](../../../docs/specification/adr/adr-321.md) D1): what it
    /// printed, or why it did not (`crate::comptime_run`).
    pub fn run_comptime(&self, program: &str, name: &str) -> Result<String, Wall> {
        let Some(at) = &self.at else {
            return Err(Wall::NowhereToBuild);
        };
        let bundle = self
            .bundle
            .get_or_init(|| crate::comptime_run::bundle(at))
            .as_ref()
            .map_err(|detail| Wall::DidNotBuild {
                detail: detail.clone(),
            })?;
        crate::comptime_run::run(at, bundle, program, name)
    }

    /// Run `ask`'s rule over `ask`'s file, in a parser compiled from `parsed`.
    ///
    /// `parsed` is the file the **grammar** was declared in, which need not be
    /// the file the `comptime` stands in: a program's files share one namespace
    /// (Part I 9.1) and each owns the interner its symbols resolve in.
    pub fn run(&self, parsed: &Parsed, ask: &Ask<'_>) -> Result<String, Wall> {
        let Some(at) = &self.at else {
            return Err(Wall::NowhereToBuild);
        };
        // **A grammar run inside a grammar run is refused**, because the inner
        // one would compile a compiler. The sub-project carries no item-level
        // `comptime`, so what reaches here is one inside a body.
        // **Whatever build-time directory it names**: lowering a file beside
        // the grammar checks it with a directory of its own, and two files
        // whose `dsl` blocks run each other's grammars would nest for ever.
        if let Some(outer) = running().into_iter().next() {
            return Err(Wall::InsideAnother { outer, inner: None });
        }
        let host = Host {
            parsed,
            ask,
            refused: RefCell::new(None),
            building: RefCell::new(None),
        };
        let mut inside = running();
        inside.push(ask.grammar.to_text());
        let outcome = running_within(inside, || {
            block_on(grammar_run_compile_and_run(&host, at, ask.input))
        });
        // **The driver's own refusal comes back as it was**: the lowered
        // function sees only that the driver threw, and the host kept why.
        match (host.refused.into_inner(), outcome) {
            (Some(wall), _) => Err(wall),
            (None, outcome) => outcome.map_err(|thrown| thrown.split().0),
        }
    }
}

thread_local! {
    /// **The grammar runs this thread is inside of**, outermost first.
    /// **One per thread** (#5432):
    /// the files of a program are checked side by side, and a run of another
    /// file's grammar is beside this one, not around it. A run's own workers
    /// take it along ([`crate::comptime_run::Carried`]).
    static RUNNING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// The grammar runs this thread is inside of.
pub(crate) fn running() -> Vec<String> {
    RUNNING.with(|held| held.borrow().clone())
}

/// `run` inside the grammar runs `inside`, and what was set before put back
/// after, where `run` panics too.
pub(crate) fn running_within<R>(inside: Vec<String>, run: impl FnOnce() -> R) -> R {
    struct Before(Vec<String>);
    impl Drop for Before {
        fn drop(&mut self) {
            RUNNING.with(|held| held.replace(std::mem::take(&mut self.0)));
        }
    }
    let _before = Before(RUNNING.with(|held| held.replace(inside)));
    run()
}

/// **One parser is built and run at a time** (#5432): two files that run the
/// same grammar share its directory and its binary. Taken once the
/// sub-program is written, so no run waits for one that is inside it; Cargo
/// holds its target directory for one build anyway.
static BUILDING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// What the lowered build and run (`tools/grammar_run.nika`, GR) asks of the
/// compiler: the driver, the manifest and the two directories.
struct Host<'a> {
    parsed: &'a Parsed,
    ask: &'a Ask<'a>,
    /// Why the driver refused, handed back after the run.
    refused: RefCell<Option<Wall>>,
    /// [`BUILDING`], held from the driver on until the run is over.
    building: RefCell<Option<std::sync::MutexGuard<'static, ()>>>,
}

impl GrammarRunHost for Host<'_> {
    fn driver(&self) -> Result<String, Box<dyn std::error::Error>> {
        let program = driver(self.parsed, self.ask).map_err(|wall| {
            let message = wall.to_text();
            *self.refused.borrow_mut() = Some(wall);
            message
        })?;
        let building = BUILDING.lock().unwrap_or_else(|held| held.into_inner());
        *self.building.borrow_mut() = Some(building);
        Ok(program)
    }

    fn manifest(&self, key: &str, program: &str) -> String {
        manifest(key, program)
    }

    fn shared_target(&self) -> PathBuf {
        crate::project::build_time_tree().0
    }

    fn build_target(&self) -> String {
        crate::project::build_time_tree().1
    }

    fn where_tools_start(&self) -> PathBuf {
        orchestrator::cache::Layout::where_tools_start()
    }

    fn unique_beside(&self, path: &Path) -> PathBuf {
        crate::comptime_run::unique_beside(path)
    }
}

/// The sub-project's manifest.
///
/// **Its own workspace**, because it lives under a `target/` that may be inside
/// one: a member Cargo did not expect is an error about a file nobody wrote.
/// The dependencies are the ones a generated program already gets
/// (`project::runtime_dependencies`), so the parser compiled here is the parser
/// the program links.
fn manifest(key: &str, program: &str) -> String {
    let dependencies = crate::project::runtime_dependencies_for(program);
    nikaia_compiler::grammar_decode::gr_manifest(key, &dependencies)
}

/// The whole sub-program, written by `tools/grammar_run.nika`'s
/// `grammar_run_driver` (#125): what stays here is choosing the files it
/// lowers, which are the program's syntax, and lowering them.
fn driver(parsed: &Parsed, ask: &Ask<'_>) -> Result<String, Wall> {
    use nikaia_compiler::comptime_tree as tree;
    let without_main_and_constants = |unit: &Parsed| {
        unit.keeping(|item| match item {
            // **The program's `main` is not this program's** — the driver
            // below is.
            Item::Fn { name, .. } => name.map(|n| unit.text(n) != "main").unwrap_or(true),
            // **And its constants are not needed**, which is also what stops
            // this recursing: a grammar run happens in a `comptime`
            // initialiser, and the sub-project has none to evaluate.
            Item::Comptime { .. } => false,
            _ => true,
        })
        // **The sub-program owns what the program views**
        // ([ADR-179](../../../docs/specification/adr/adr-179.md) D3): a rule
        // action builds a `Vec`, so a struct field the program declares
        // `&[T]` is a `Vec[T]` here. The dump below is generated from the
        // **program's** declaration and reads a run either way, which is what
        // keeps the two sides one crossing rather than two opinions.
        .growing()
    };
    // **The package's other files** (ADR-321 D13): a package is one
    // namespace (Part I 9.1), so an action may call a function a file beside
    // the grammar's declares. Each without its `main` and its `comptime`s, as
    // the grammar's own file is.
    let package: Vec<&Parsed> = ask
        .units
        .iter()
        .copied()
        .filter(|u| u.package == parsed.package && !std::ptr::eq(*u, parsed))
        .collect();
    let mut all: Vec<Parsed> = std::iter::once(parsed)
        .chain(package.iter().copied())
        .map(without_main_and_constants)
        .collect();
    // **And without what reads a constant** (#528): a function or a test that
    // names one would name what this program does not declare.
    let constants = crate::comptime_run::constants_of(std::iter::once(parsed).chain(package));
    let _ = crate::comptime_run::without_readers(&mut all, constants);
    let in_package = all.len();
    all.extend(
        ask.units
            .iter()
            .filter(|u| u.package.is_some() && u.package != parsed.package)
            .map(|u| u.keeping(|_| true)),
    );
    // **And without what the grammar does not reach** (#5014): a function
    // with a `comptime` of its own reads a value this program does not hold.
    for unit in &mut all {
        tree::comptime_methods_apart(&mut unit.program.items);
    }
    let pieces: Vec<_> = all
        .iter()
        .map(|unit| tree::comptime_pieces(&unit.program.items, &unit.interner))
        .collect();
    let kept = tree::comptime_reach_of_grammar(&pieces, ask.grammar.into());
    for (unit, kept) in all.iter_mut().zip(&kept) {
        tree::comptime_items_kept(&mut unit.program.items, kept);
    }
    let mut others = all.split_off(in_package);
    // **And without what runs a grammar** (#5434), which `grammar_inside_gone`
    // chooses.
    let gone = running_gone(&all, &others, parsed.package.as_deref());
    if let Some(wall) = grammar_inside_refusal(&gone, ask.grammar, ask.rule) {
        return Err(wall);
    }
    if !gone.is_empty() {
        let own = all.iter_mut().map(|unit| (unit, None));
        let theirs = others.iter_mut().map(|unit| {
            let package = unit.package.clone();
            (unit, package)
        });
        for (unit, package) in own.chain(theirs) {
            let items = &mut unit.program.items;
            grammar_inside_without(items, &unit.interner, package.as_deref(), &gone);
        }
    }
    let beside = all.split_off(1);
    let items = all.pop().expect("the grammar's own file");
    let host = Driver {
        parsed,
        items,
        beside,
        others,
        ledger: std::cell::OnceCell::new(),
        packages: std::cell::OnceCell::new(),
    };
    nikaia_compiler::grammar_run::grammar_run_driver(
        &host,
        &parsed.interner,
        &parsed.aliases,
        &parsed.program,
        crate::build_state::std_ledger(),
        ask.result,
        ask.grammar,
        ask.rule,
    )
    // **Every refusal the driver throws is a `Wall`**, handed back as it was.
    .map_err(|thrown| thrown.split().0)
}

/// What `grammar_inside_gone` says of the package's files `own` and the
/// dependencies' `others`, with the method calls the checker resolved.
fn running_gone(
    own: &[Parsed],
    others: &[Parsed],
    home: Option<&str>,
) -> std::collections::BTreeMap<String, String> {
    let units: Vec<&Parsed> = own.iter().chain(others).collect();
    let views: Vec<_> = units.iter().map(|unit| unit.view()).collect();
    grammar_inside_gone(&views, home, &mut |package: &str| {
        let theirs: Vec<&Parsed> = if package.is_empty() {
            own.iter().collect()
        } else {
            let of = |unit: &&Parsed| unit.package.as_deref() == Some(package);
            others.iter().filter(of).collect()
        };
        let packages = crate::comptime_run::by_package(&others.iter().collect::<Vec<_>>());
        let library =
            crate::comptime_run::with_packages(crate::build_state::std_ledger(), None, &packages);
        let (_, checked) = crate::contracts::infer_package_checked(&theirs, &library);
        checked.into_iter().flat_map(|file| file.methods).collect()
    })
}

/// The files a grammar run's driver lowers: the grammar's own without its
/// `main` and constants, the package's files beside it, and the dependencies.
struct Driver<'a> {
    parsed: &'a Parsed,
    items: Parsed,
    beside: Vec<Parsed>,
    /// **A dependency's files, for the actions that call them** (D13). The
    /// grammar's own package is the program here, and the program's own
    /// files are not visible from a dependency's grammar.
    others: Vec<Parsed>,
    /// The package's ledger over the grammar's file and those beside it, and
    /// the dependencies' under their names, inferred when first asked for.
    ledger: std::cell::OnceCell<std::sync::Arc<nikaia_compiler::ty::Ledger>>,
    /// Each dependency's ledger, by its name, derived when first asked for.
    packages: std::cell::OnceCell<std::collections::BTreeMap<String, nikaia_compiler::ty::Ledger>>,
}

impl Driver<'_> {
    /// The grammar's file and those beside it.
    fn package(&self) -> Vec<&Parsed> {
        std::iter::once(&self.items)
            .chain(self.beside.iter())
            .collect()
    }

    /// The dependencies' files.
    fn others(&self) -> Vec<&Parsed> {
        self.others.iter().collect()
    }

    fn packages(&self) -> &std::collections::BTreeMap<String, nikaia_compiler::ty::Ledger> {
        self.packages
            .get_or_init(|| crate::comptime_run::by_package(&self.others()))
    }

    fn ledger(&self) -> &std::sync::Arc<nikaia_compiler::ty::Ledger> {
        self.ledger.get_or_init(|| {
            let library = crate::comptime_run::with_packages(
                crate::build_state::std_ledger(),
                None,
                self.packages(),
            );
            let own = crate::contracts::infer_package(&self.package(), &library);
            std::sync::Arc::new(crate::comptime_run::with_packages(
                &own,
                None,
                self.packages(),
            ))
        })
    }
}

impl nikaia_compiler::grammar_run::GrammarDriverHost for Driver<'_> {
    fn lowered_own(&self) -> Result<String, Box<dyn std::error::Error>> {
        // The bundle it links has the allocator already.
        let build = crate::emit::Build {
            counts_heap: false,
            ..Default::default()
        };
        // **What an action calls stands in another file too** (#5013): a file
        // alone is lowered against its own ledger, any other against all.
        let lowered = if self.beside.is_empty() && self.others.is_empty() {
            crate::emit::emit_program(&self.items, build)
        } else {
            crate::emit::emit_program_beside(&self.items, &self.package(), build, self.ledger())
        };
        lowered
            .map(|emitted| emitted.rust)
            .map_err(|error| format!("{error:#}").into())
    }

    fn beside(&self) -> i64 {
        i64::try_from(self.beside.len()).unwrap_or(i64::MAX)
    }

    fn lowered_beside(&self, index: i64) -> Result<String, Box<dyn std::error::Error>> {
        let index = usize::try_from(index)?;
        let all = self.package();
        let ledger = self.ledger();
        let provenance =
            crate::trust::trust_analyse(self.parsed, crate::build_state::std_ledger()).provenance;
        let unit = &crate::comptime_run::without_foreign(&self.beside[index], ledger);
        crate::emit::emit_module_body_at(
            unit,
            &all,
            crate::emit::Build::default(),
            provenance,
            ledger,
            &std::sync::Arc::new(nikaia_compiler::ty::Ledger::blank()),
            false,
            // The run's own sub-program computes nothing itself (#2153).
            &crate::assets::Reads::none().building_nowhere(),
            None,
            std::collections::BTreeMap::new(),
            crate::emit::PackageTables::default(),
        )
        .map(|body| body.rust)
        .map_err(|error| format!("{error:#}").into())
    }

    fn dependency_modules(&self) -> Option<String> {
        let provenance =
            crate::trust::trust_analyse(self.parsed, crate::build_state::std_ledger()).provenance;
        crate::comptime_run::dependency_modules(
            &self.others(),
            self.packages(),
            crate::emit::Build::default(),
            provenance,
        )
    }
}

/// **Reading back what the sub-program wrote.**
///
/// The encoder is generated above and this reads it — two halves of one format,
/// which is the shape [`crate::fixed`] already carries a warning about. What
/// holds them together is not care but a test that **runs** a program: a
/// decoder that agreed with a generator it never met would prove nothing.
///
/// The form is s-expressions, one per shape a build-time value has:
/// `(i 42)`, `(f 1.5)`, `(b true)`, `(s "…")`, `(l …)`, `(t Name (field …) …)`
/// and `(v Ty Variant …)`. Text carries Rust's escapes, which is the set the
/// rest of this compiler reads.
///
/// **A variant's tag is two words and not one**, which is the whole of what
/// the one defect here was: `(v Shade Odd)` read the type and then read the
/// variant from the *same* position, so the variant came back empty and the
/// payload loop met an `O`. A separator between two words has to be skipped by
/// whoever reads the second one.
pub fn decode(text: &str) -> Result<nikaia_compiler::build_values::BuildValue, Wall> {
    match nikaia_compiler::grammar_decode::gr_decode(text) {
        nikaia_compiler::grammar_decode::GrDecoded::Value(value) => Ok(value),
        nikaia_compiler::grammar_decode::GrDecoded::Unreadable(detail) => {
            Err(Wall::Unreadable { detail })
        }
    }
}
