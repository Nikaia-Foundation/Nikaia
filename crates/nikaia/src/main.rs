#[allow(unused_imports)]
use nikaia_std::block::names::{String, ToText, Vec, format, vec};
// crates/nikaia/src/main.rs
//
// The whole compiler builds on stable: nothing here needs an unstable feature,
// and the Rust this binary emits needs none either (ADR-001 D1).

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::cell::RefCell;
use std::path::PathBuf;

use nikaia::emit;
use nikaia::manifest::Manifest;
use nikaia::project::{self, Project, Settings};
use nikaia::sysroot::{self, Sysroot};
use nikaia::{diagnostics, interpreter, parser, refuse};
use nikaia_compiler::cli_commands::{self, CliCommandsRefusal};
use nikaia_compiler::project_tests;

/// **The compiler counts its heap like every program** (ADR-testing-v1 D11, #2338):
/// the line `emit_program.nika`'s `EMIT_PROGRAM_COUNTING_HEAP` writes into an
/// emitted program, so `mem::allocations()` counts in the test blocks
/// `nikaia test --std` runs in this process. Host Rust: the binary's root.
#[global_allocator]
static NIKAIA_HEAP: nikaia_std::block::Counting = nikaia_std::block::Counting;

/// The Nikaia compiler: `nikaia build` for a project, `nikaia lower` for one
/// file.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// What to do: a project command (ADR-002 D1), or one of the verbs that
    /// take a single file (ADR-260 D3).
    ///
    /// **There is no `--input`** (D5). It named an argument and not what
    /// happened to it, and three jobs - lowering, interpreting, explaining -
    /// shared its switches; each is a verb now, and the help of each says in
    /// its first sentence what it does and what it does not.
    #[command(subcommand)]
    pub command: Option<Command>,

    /// The machine to build for (ADR-037 D1): `x86_64-linux`,
    /// `aarch64-linux`, `wasm32-unknown`, `aarch64-android`, or any Rust triple
    /// (D9). It decides what `std` can offer and
    /// what a panic does, and nothing about what a program means.
    ///
    /// Overrides `nikaia.toml`'s `[build] target` for this one build; the
    /// default is the machine the compiler runs on where neither says (D5).
    #[arg(long, global = true)]
    pub target: Option<String>,

    /// An optimization that changes nothing a program means, as `NAME:on` or
    /// `NAME:off` (ADR-prover-checks-v2 D1). `skip-free-at-exit:on` leaves
    /// what `main` holds at its end to the operating system; it is `off`
    /// unless the build says `on`.
    ///
    /// May be given more than once; overrides `nikaia.toml`'s
    /// `[build] optimization`.
    #[arg(long, global = true, value_name = "NAME:LEVEL")]
    pub optimization: Vec<String>,

    /// What becomes of a check the compiler proved can never fail, as
    /// `NAME:remove` or `NAME:keep` (ADR-prover-checks-v2 D15).
    /// `proven-bounds-checks` is an index the compiler proved inside its list,
    /// `proven-overflow-checks` a `+`, `-` or `*` it proved stays inside its
    /// type. `remove`, the default, writes it without its check; `keep` keeps
    /// the check. What is proved does not depend on them, and a check nothing
    /// proves stays either way; every build asks a check a loop leaves open
    /// through the loop's invariant (ADR-prover-loops-v1 D14).
    ///
    /// May be given more than once; overrides `nikaia.toml`'s
    /// `[build] checks`.
    #[arg(long, global = true, value_name = "NAME:LEVEL")]
    pub checks: Vec<String>,

    /// The least CPU the program runs on, on `build`, `run` and `test`
    /// ([ADR-002](../../../docs/specification/adr/adr-002.md) D6): the build
    /// may use every instruction of that level, in the program and in `std`.
    /// On x86-64 `x86-64` (the default), `x86-64-v2`, `x86-64-v3` and
    /// `x86-64-v4`; every target takes `native`, the CPU of the machine that
    /// builds.
    #[arg(long, global = true, value_name = "LEVEL")]
    pub cpu: Option<String>,

    /// What a claim the compiler shows false with values is
    /// ([ADR-contracts-v1](../../../docs/specification/adr/adr-contracts-v1.md) D7): `error`,
    /// the default, refuses the program; `warn` builds it and checks the
    /// claim where it is reached.
    ///
    /// The bypass for the day a better prover refutes what an older one let
    /// through. Overrides `nikaia.toml`'s `[build] refuted-claims`.
    #[arg(long, global = true, value_name = "error|warn")]
    pub refuted_claims: Option<String>,

    /// What a claim the compiler did not prove is
    /// ([ADR-contracts-v1](../../../docs/specification/adr/adr-contracts-v1.md) D30): `error`,
    /// the default, refuses the program (`NK1300`); `warn` builds it and
    /// checks the claim where it is reached.
    ///
    /// Overrides `nikaia.toml`'s `[build] unproved-claims`.
    #[arg(long, global = true, value_name = "error|warn")]
    pub unproved_claims: Option<String>,

    /// What an index, an overflow or a division the compiler does not prove
    /// is ([ADR-prover-refusals-v1](../../../docs/specification/adr/adr-prover-refusals-v1.md) D5):
    /// `allow` builds it with its check; `warn`, the default, does too and
    /// warns where the proof would rest on a `pub` field another package may
    /// write (`NK1316`); `error` refuses the program (`NK1313`, `NK1316`).
    ///
    /// Overrides `nikaia.toml`'s `[build] unproved-checks`.
    #[arg(long, global = true, value_name = "allow|warn|error")]
    pub unproved_checks: Option<String>,

    /// What data from outside the program at a raw sink is, unproved and not
    /// allowed (ADR-raw-sinks-1 D3): `warn`, the default, builds it with a
    /// warning; `error` refuses the program.
    ///
    /// Overrides `nikaia.toml`'s `[build] raw-sinks`.
    #[arg(long, global = true, value_name = "error|warn")]
    pub raw_sinks: Option<String>,

    /// Who sets the environment (ADR-397 D4): `operator`, the default,
    /// takes what `env::var` and `env::vars` read as the operator's, but for
    /// the names a CGI host fills; `untrusted` takes all of it as data from
    /// outside, and lets a start with more rights than the caller reach
    /// `main`.
    ///
    /// Overrides `nikaia.toml`'s `[build] environment`.
    #[arg(long, global = true, value_name = "operator|untrusted")]
    pub environment: Option<String>,

    /// Lower for Kani (#2721): the crate opens Kani's features, and each
    /// function whose every index and operation is proved gets a harness
    /// `cargo kani -Z function-contracts -Z loop-contracts` checks; `nikaia
    /// test --kani` runs it on each test program's crate (#3671). Without
    /// it nothing the lowering writes changes.
    #[arg(long, global = true)]
    pub kani: bool,

    /// Allow one raw sink for this build, as `[allow]` does
    /// (ADR-raw-sinks-1 D4, D5, D15): `untrusted-shell`, `untrusted-sql`,
    /// `untrusted-markup`, `untrusted-program`, `untrusted-option`, `untrusted-paths-read`,
    /// `-write`, `-remove` or `-anywhere` (a path key also as `KEY=SOURCE`,
    /// one source), or `PACKAGE:KEY` for a dependency's. May be given more
    /// than once.
    #[arg(long, global = true, value_name = "KEY")]
    pub allow: Vec<String>,

    /// Verify the Borrow Contract Ledger instead of updating it (Part III,
    /// 13.5).
    ///
    /// The ledger is a pure function of source and toolchain, so this compares
    /// bytes: any difference fails the build and prints what changed. The
    /// recommended CI line, and the reason the file is committed.
    #[arg(long, global = true)]
    pub locked: bool,

    /// Lower from scratch, ignoring the build cache (ADR-021).
    ///
    /// The cache is **on**: reusing an unchanged lowering is the difference in
    /// feel between a Nikaia build and a Rust one, and a default nobody types
    /// is not that. This flag exists for the times that matters less than
    /// seeing the emitter run - debugging it, or comparing its output against
    /// what the cache holds.
    #[arg(long, global = true)]
    pub no_cache: bool,

    /// Search again every bounds question `nikaia.proofs` holds no entry for
    /// that checks, whatever its traces say (ADR-270 D19 as amended on
    /// 2026-11-30).
    ///
    /// A trace says that a function's questions without an entry were
    /// searched and not proved, so a build adopts its walk without the
    /// solver. After a change of the prover that can prove what it could
    /// not, run this once and commit the entries it writes. Lowers from
    /// scratch, as `--no-cache` does.
    #[arg(long, global = true)]
    pub search_unproved: bool,

    /// Print which adjacent statements run together and why the rest do not
    /// (ADR-292 D2).
    ///
    /// Nikaia has no `allow_parallel`: the overlap is the default and the
    /// refusals are the compiler's own. That is only fair if the refusals can
    /// be asked about, and this is the asking. Like `--trust`, it explains a
    /// decision rather than changing one.
    #[arg(long, global = true)]
    pub overlaps: bool,

    /// Print which reference count each `Shared` value gets, and why
    /// ([ADR-037](../../../docs/specification/adr/adr-037.md) D7).
    ///
    /// **An explanation and not a switch.** The atomic count is the floor (D6)
    /// and the analysis only ever takes one away, where it can prove nothing
    /// crosses a thread with a value. Nikaia has no way to *ask* for the cheaper
    /// count - D8 enumerates every fallback and answers "would an override
    /// help?" no for all of them - and that is only fair if the fallbacks can be
    /// asked about. This is the asking, and it is what a person reads when they
    /// want the 9 ns back. Like `--trust` and `--overlaps`, it explains a
    /// decision rather than changing one.
    #[arg(long, global = true)]
    pub sharing: bool,

    /// Print which of Part I 6.6's states each view in a signature is in
    /// ([ADR-tether-v1](../../../docs/specification/adr/adr-tether-v1.md) D4).
    ///
    /// **The half of D6 that survived, and the reason the state lands in the
    /// ledger** (D7). The assertion beside it — a word a struct wrote to forbid
    /// a transition — is gone
    /// ([ADR-tether-v1](../../../docs/specification/adr/adr-tether-v1.md) D4); this shows
    /// what the compiler solved without being asked, so a change in a
    /// representation is a ledger diff in review rather than a surprise in a
    /// profile.
    ///
    /// Like `--trust`, `--overlaps` and `--sharing`, it explains a decision
    /// rather than changing one — and today it explains one that changes no
    /// lowering, because only one of the three states is built.
    #[arg(long, global = true)]
    pub tethers: bool,

    /// Print every `assert`, and for each what became of it: proved while the
    /// program was built, a precondition its callers prove, checked by a test
    /// when it runs, or refused
    /// ([ADR-contracts-v1](../../../docs/specification/adr/adr-contracts-v1.md) D6).
    ///
    /// The report is here so that a reader can see what the prover did with
    /// each claim, and ask why one was not proved.
    #[arg(long, global = true)]
    pub asserts: bool,

    /// Print every index into a list and every `+`, `-` and `*` the
    /// optimizations may drop the check of, and for each whether it was proved
    /// or why it is still checked (#389). At the build's
    /// `--checks` levels, `remove` where it names none (ADR-prover-checks-v2 D11, D15).
    ///
    /// Like `--asserts`, it explains a decision rather than changing one.
    #[arg(long, global = true)]
    pub bounds: bool,

    /// Print each syntax construct the file uses, as the parser read it:
    /// one line `Kind::Variant LINE` per use of a variant of `Item`, `Stmt`,
    /// `Expr` and `MatchPattern`, sorted by line (#3666, for the
    /// specification's coverage analysis, #3659).
    #[arg(long, global = true)]
    pub constructs: bool,

    /// Report where a function that builds a list or a tree works in the
    /// memory of the value it consumes, and where it makes a new one: the
    /// line and the reason, then the count of both
    /// ([ADR-views-v5](../../../docs/specification/adr/adr-views-v5.md) D39).
    ///
    /// Like `--asserts`, it explains a decision rather than changing one.
    #[arg(long, global = true)]
    pub reuse: bool,

    /// Print every loop and every recursion of the program, by file and line:
    /// *ends*, with the measure that shows it and where it came from; *meant
    /// to run forever* (`while true`); or *unknown*, with the names it
    /// changes (ADR-termination-v1 D4). Nothing is refused by it, and the
    /// build is the same.
    #[arg(long, global = true)]
    pub terminates: bool,

    /// Print the recursion depth of every function, by file and line: A not
    /// recursive, B dividing, C tail recursion, D linear, E unknown, each
    /// with why (ADR-termination-v1). Nothing is refused by it, and the build
    /// is the same.
    #[arg(long, global = true)]
    pub stack: bool,

    /// Print the streams, `stdout` and `stderr`, that tasks write whole lines
    /// of in any order: `nikaia test` compares the lines of each as a
    /// multiset ([ADR-races-v1](../../../docs/specification/adr/adr-races-v1.md) D8).
    ///
    /// **Hidden: the test runner's hand-through**, the check's list as it is
    /// (ADR-platform-layer-v1); what a person asks is D6's `--races`.
    #[arg(long, global = true, hide = true)]
    pub order_free: bool,

    /// List every place a task and what runs beside it meet: the resource,
    /// both places, the task and what was decided (`refused`, `allowed:
    /// whole lines`, `allowed: commuting`, `allowed: marked`, `unchecked`).
    /// `--races=KIND` keeps one kind (`stdout`, `stderr`, `file`, `shared`,
    /// `lock`, ...), `--races=file:PATH` or `--races=shared:NAME` one
    /// resource ([ADR-races-v1](../../../docs/specification/adr/adr-races-v1.md) D6).
    #[arg(long, global = true, num_args = 0..=1, require_equals = true, default_missing_value = "", value_name = "KIND")]
    pub races: Option<std::string::String>,

    /// With `--races`, keep the rows of one decision: `refused`, `whole
    /// lines`, `commuting`, `marked`, `unchecked`.
    #[arg(long, global = true, value_name = "STATUS")]
    pub races_status: Option<std::string::String>,

    /// With `--races`, keep the rows of one module.
    #[arg(long, global = true, value_name = "M")]
    pub races_module: Option<std::string::String>,

    /// With `--races`, print the rows as JSON.
    #[arg(long, global = true)]
    pub json: bool,

    /// With `lower-std`, print every warning the checker gives each file of
    /// the tools package, one line each with its code (#1625):
    /// `nikaia run scripts/analysis_scale.nika` sums them. Like `--bounds`,
    /// it writes nothing and reads no cache.
    #[arg(long, global = true)]
    pub findings: bool,

    /// Make every warning of the checker an error, as `-D warnings` is for
    /// Rust (#4269): a warning keeps its code and text, and the run fails.
    /// It sets `NIKAIA_DENY_WARNINGS=1` for this run and every run it starts;
    /// `nikaia test` does not deny the warnings of a program whose standard
    /// error a `.stderr` or `.stops` pins.
    #[arg(long, global = true)]
    pub deny_warnings: bool,

    /// With `--bounds`, show for each goal the walk asks on line `LINE`
    /// (`FILE:LINE` for `lower-std`, the file named by the end of its path)
    /// the facts it was asked with, how many the cap on facts dropped, and
    /// the rules between list fields the body uses (#1495). `all`
    /// (`FILE:all`) traces every line, with a census of each goal (#4014);
    /// `asks` (`FILE:asks`) every line, with the record of each walk's asks
    /// (#4140). A development aid: without it, nothing changes.
    #[arg(long, global = true, value_name = "LINE")]
    pub bounds_trace: Option<String>,

    /// Print what a `T::fields` loop was unrolled to, for the types actually
    /// used ([ADR-304](../../../docs/specification/adr/adr-304.md) D9,
    /// [ADR-304](../../../docs/specification/adr/adr-304.md)).
    ///
    /// **The one readability problem every build-time system shares** is that
    /// you cannot see what a function becomes for a given type without
    /// unrolling it in your head. The usual answer is to invent syntax; this
    /// project already has the other one, and `--overlaps`, `--sharing`,
    /// `--tethers` and `--trust` are it. So this is the same information
    /// [ADR-304](../../../docs/specification/adr/adr-304.md) D8's diagnostic
    /// carries, offered **on demand instead of on failure** (D5).
    ///
    /// Like the other four, it explains a decision rather than changing one.
    #[arg(long, global = true)]
    pub comptime: bool,

    /// The file that names the files this build may read while it builds
    /// ([ADR-310](../../../docs/specification/adr/adr-310.md) D5).
    ///
    /// **Without it a build reads nothing** (D1), and that is the whole of why
    /// the default is worth having: *this build reads nothing while building*
    /// is what happens when nothing is passed, rather than a claim somebody has
    /// to make, keep true, and be believed about.
    ///
    /// One path per line, `#` begins a comment. A file has to be named in all
    /// three places — this flag, that list, and the `asset("…")` literal — and
    /// they are deliberately not derivable from one another (D3). Two of the
    /// three are committed, so a change to either is a diff in review; this one
    /// is not, which is what lets a build run with the reads switched off
    /// without editing anything.
    #[arg(long, global = true, value_name = "FILE")]
    pub allow_read_from_list: Option<PathBuf>,

    /// Print where this program's bytes came from and which hash its maps got
    /// (ADR-010 D7).
    ///
    /// The choice is visible, never a mystery: this names every source the
    /// program reads and what each one contributed.
    #[arg(long, global = true)]
    pub trust: bool,
}

/// The commands of Part III 13.2: the project's, and the verbs that take one
/// file (ADR-260 D3).
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Lower one `.nika` file to Rust: writes `<file>.rs` and the ledger
    /// beside it, and does not call `rustc`.
    ///
    /// A file inside a project is lowered as a file of that project - its
    /// `[build]` settings and its declared dependencies (ADR-260 D1); a file
    /// outside any project is standalone and has none (D2). To compile and run
    /// a program, use `nikaia build` or `nikaia run`.
    Lower {
        /// The `.nika` file.
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// Where the Rust is written. Defaults to the file with `.rs` for its
        /// extension.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Check one `.nika` file, or the whole project: report the checker's
    /// findings and write nothing. Exits non-zero when something is refused.
    ///
    /// The file is read as `nikaia lower` reads it (its project's settings and
    /// dependencies) and the build cache is not used, so every finding is
    /// reported; no `.rs` and no ledger are written. A report asked with it
    /// (`--asserts`, `--bounds`, `--overlaps`, ...) covers every file of the
    /// package, so one call measures a whole package.
    ///
    /// Without a file, the project the working directory is in: its package,
    /// then every test program `tests/NAME.nika` that is meant to compile
    /// (none with a `NAME.stderr` or `NAME.stops` beside it).
    Check {
        /// The `.nika` file. Without one, the whole project is checked.
        #[arg(value_name = "FILE")]
        file: Option<PathBuf>,
        /// Also run Cargo's `check` on the lowered Rust (#1373): what rustc
        /// refuses in a program the checker accepted is reported as NK1343.
        /// Needs a FILE.
        #[arg(long)]
        rustc: bool,
        /// Write the checker's way through the program into FOLDER, as small
        /// binary files: each expression it entered, in order, with its type
        /// and node number, and the prover's passes beside it, with the
        /// questions each asked. `nikaia run tools/check_json.nika -- FOLDER` makes
        /// JSON of them
        /// ([ADR-check-walk-v1](../../../docs/specification/adr/adr-check-walk-v1.md)).
        /// Needs a FILE.
        #[arg(long, value_name = "FOLDER")]
        walk: Option<String>,
        /// Write the program's syntax tree into FOLDER, as small binary files:
        /// for each source file its nodes, each with its kind, its name or
        /// value, its place and the node number `--walk` names it by. The two
        /// may name the same folder. `nikaia run tools/check_json.nika --
        /// FOLDER` makes JSON of them
        /// ([ADR-check-tree-v1](../../../docs/specification/adr/adr-check-tree-v1.md)).
        /// Needs a FILE.
        #[arg(long, value_name = "FOLDER")]
        tree: Option<String>,
    },
    /// The language server an editor starts (#1347): LSP's JSON-RPC on
    /// standard input and output, until the editor sends `exit`.
    Lsp,
    /// Format `.nika` files in the one style (Part III 13.2,
    /// [ADR-337](../../../docs/specification/adr/adr-337.md)).
    ///
    /// With no file, every `.nika` file of the package the working directory
    /// is in. A file that changes is rewritten and named; one the guard
    /// refuses is named with the reason and left as it is (exit code 1).
    Fmt {
        /// The `.nika` files, or directories to format the `.nika` files of.
        #[arg(value_name = "FILE")]
        files: Vec<PathBuf>,
        /// Write nothing: name each file that would change, and fail if one would.
        #[arg(long)]
        check: bool,
    },
    /// Rewrite `.nika` files and the Nikaia blocks of `.md` files to a new
    /// edition of the language: `views-3` drops `ref` outside `extern "C"`
    /// and writes `keep` where the body keeps a parameter (ADR-views-v5 D4);
    /// `print-throws` writes `throws` on every function that can fail because
    /// it prints (ADR-392).
    Migrate {
        /// The edition to migrate to: `views-3` or `print-throws`.
        // Rust's `String`: a list of names is clap's `PossibleValuesParser`,
        // which hands back that type and no other (#490).
        #[arg(value_parser = ["views-3", "print-throws"])]
        edition: std::string::String,
        /// The files, or directories to migrate the `.nika` and `.md` files of.
        #[arg(value_name = "PATH", required = true)]
        files: Vec<PathBuf>,
    },
    /// Make the edits the checker's warnings suggest (a `.clone()` that
    /// copies nothing new, deleted) in the files named, or in the `.nika`
    /// files under the directories named, and name each edit (#1714).
    Fix {
        /// The files, or directories to fix the `.nika` files of.
        #[arg(value_name = "PATH", required = true)]
        paths: Vec<PathBuf>,
        /// Write nothing: print the diff of each file instead.
        #[arg(long)]
        dry_run: bool,
        /// Make only the edits of this finding (`NK1301`); repeat it for
        /// several. Without it, every finding's edit is made (#2183).
        #[arg(long, value_name = "CODE")]
        only: Vec<std::string::String>,
    },
    /// Print the tasks of a running program built with `[build] task-view =
    /// "yes"`: each task under its starter, running or where it waits
    /// (ADR-tasks-view-v1 D5). The program is sent `SIGQUIT` and keeps running.
    Tasks {
        /// The process number of the program.
        #[arg(value_name = "PID")]
        pid: i64,
    },
    /// Run one `.nika` file in the interpreter; nothing is written and
    /// nothing is compiled.
    ///
    /// The interpreter handles a part of the language (ADR-002 D2), so a
    /// program it runs may still mean more when built.
    Interpret {
        /// The `.nika` file.
        #[arg(value_name = "FILE")]
        file: PathBuf,
    },
    /// Read `rustc --error-format=json` on stdin and report it against the
    /// `.nika` file instead of the emitted Rust (ADR-300); nothing is written.
    ///
    /// The map is not an artifact: the lowering is deterministic, so it is
    /// rebuilt from the file here rather than written out and kept in step.
    /// The Rust it names is the file with `.rs` for its extension, where
    /// `nikaia lower` writes it.
    Explain {
        /// The `.nika` file the Rust was lowered from.
        #[arg(value_name = "FILE")]
        file: PathBuf,
    },
    /// Compile the project in this directory (Part III 13.2).
    ///
    /// `nikaia.toml` is translated to a `Cargo.toml` and `cargo` builds it,
    /// which is how a Nikaia project reaches crates.io without this toolchain
    /// resolving a single version itself (ADR-002 D1).
    Build {
        /// The project directory. Defaults to the working directory, and the
        /// search walks up from there to the nearest `nikaia.toml`.
        #[arg(long)]
        project: Option<PathBuf>,
        /// Build the program's own code optimised: with the target's
        /// `[build.<target>]` table, or at `opt-level = 3` where the project
        /// has none (Part III 13.2, #4243). Without it, a project without a
        /// table builds quickly and runs slowly, at opt-level 0.
        #[arg(long)]
        release: bool,
    },
    /// Build the project with the crates resolved afresh, and record them in
    /// `nikaia.lock` (ADR-021 §5).
    ///
    /// A build writes the crates `nikaia.lock` records as Cargo's lock before
    /// Cargo runs, so a clean checkout builds what was recorded; `update`
    /// drops them, lets Cargo choose the newest the manifest allows, and
    /// records that.
    Update {
        /// The project directory, as for `build`.
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// Build the project as a library and write a binding over it for another
    /// language ([ADR-284](../../../docs/specification/adr/adr-284.md) D26).
    ///
    /// `python` writes `target/nikaia/c-library/<package>/__init__.py`, a
    /// `ctypes` module over the library beside it; `node` writes
    /// `target/nikaia/c-library/node/<package>.c` and a `binding.gyp`, an N-API
    /// module the host's toolchain compiles; `java` writes
    /// `target/nikaia/c-library/java/<package>/<Package>.java`; `js` writes the
    /// WebAssembly build's `<package>.js` and `<package>.d.ts` beside its
    /// `.wasm`, for `target = "wasm32-unknown"`. The library stays the one
    /// artifact: a binding is generated source the host loads.
    Bind {
        /// The language: `python`, `node`, `java` or `js`.
        #[arg(value_name = "LANGUAGE")]
        language: String,
        #[arg(long)]
        project: Option<PathBuf>,
        /// The features of `[features]` the binding carries, with the core,
        /// separated by `,`; without it, `default`'s
        /// ([ADR-393](../../../docs/specification/adr/adr-393.md) D5).
        #[arg(long, value_name = "A,B")]
        features: Option<String>,
    },
    /// Compile the project and run it, or compile and run one `.nika` file.
    ///
    /// Everything after `--` is the program's own arguments. A file outside any
    /// project is built as a project of its own, kept in the user's cache
    /// directory (ADR-260 D4); a file inside one has to be that project's
    /// entry point.
    Run {
        #[arg(long)]
        project: Option<PathBuf>,
        /// One `.nika` file to compile and run instead of the project here.
        #[arg(value_name = "FILE")]
        file: Option<PathBuf>,
        /// Build the program's own code optimised: with the target's
        /// `[build.<target>]` table, or at `opt-level = 3` where the project
        /// has none (Part III 13.2, #4243). Without it, a project without a
        /// table builds quickly and runs slowly, at opt-level 0.
        #[arg(long)]
        release: bool,
        #[arg(last = true)]
        args: Vec<String>,
    },
    /// Run the project's `test` blocks, each in a process of its own
    /// ([ADR-testing-v1](../../../docs/specification/adr/adr-testing-v1.md) D1, D3).
    ///
    /// The program is built once with its tests compiled in; each test then
    /// runs by itself, and a failing one does not stop the others.
    Test {
        #[arg(long)]
        project: Option<PathBuf>,
        /// Run every test at `user-pool = 1` and at the default `user-pool`
        /// (ADR-threads-v3 D2), and fail a test whose outcome differs between
        /// them: a program means the same at both (Part I 1.2), so a
        /// difference is a compiler fault (D7).
        #[arg(long)]
        both_settings: bool,
        /// Write each output test's expectations from what the program did:
        /// `NAME.stdout`, and the files its `NAME.out/` names
        /// ([ADR-testing-v1](../../../docs/specification/adr/adr-testing-v1.md) D8). Only a
        /// run that ended successfully, and at `--both-settings` only one whose
        /// two runs agree. Review the change in version control.
        #[arg(long)]
        bless: bool,
        /// `--bless`, and a test program with no `NAME.stderr` that wrote
        /// something there, warnings included, gets one: for testing the
        /// warnings and errors a program gives.
        #[arg(long)]
        bless_stderr: bool,
        /// Run only the tests whose name holds this text; given more than
        /// once, the tests that hold any of them (#1238).
        #[arg(long = "filter", value_name = "TEXT")]
        filters: Vec<String>,
        /// Run the `test` blocks of the compiler's own `.nika` files
        /// (`crates/nikaia-compiler/src`, its dependencies under their
        /// name), compiled into this binary, in this process: one line per
        /// test and a summary; a failure, or a `--filter` no test matches,
        /// exits non-zero (#2082).
        #[arg(long, conflicts_with_all = ["project", "both_settings", "bless", "bless_stderr"])]
        std: bool,
        /// With `--std`: print the names of the tests it would run, and run none.
        #[arg(long, requires = "std")]
        list: bool,
        /// Run the known defects instead, the test programs of `tests/known/`
        /// (`project_tests_promote_known`): each that passes now moves into
        /// `tests/`, one that fails stays and is no failure of the run.
        #[arg(long, conflicts_with_all = ["std", "bless", "bless_stderr"])]
        known: bool,
        /// With `--known`: the whole report of each known defect that still
        /// fails, as a plain run gives it, not the one line of its reason.
        #[arg(long, requires = "known")]
        details: bool,
        /// Build and run every test program. Without it, a program whose Rust,
        /// packages and `std` are what they were when it last passed is not
        /// built or run again: what it did then is compared with what it
        /// expects now, and the last line says how many were.
        #[arg(long, conflicts_with = "std")]
        run_all: bool,
    },
    /// Re-lower the sysroot's `std` from its `.nika` sources (ADR-002 D4).
    ///
    /// The release step, and the *only* way `std`'s Nikaia half is lowered. It
    /// is a command on this **binary** on purpose: the alternative was
    /// `nikaia-std` linking the compiler as a build dependency, which made Cargo
    /// build the compiler a second time inside every project's `target/`.
    ///
    /// A binary install never needs to run it - the `.rs` ships beside the
    /// `.nika`. A from-source install may.
    ///
    /// With `--bounds`, a development aid (#1053): it writes nothing and reads
    /// no cache, and prints `check --bounds`'s report for each file of the
    /// toolchain's package (`tools/`), each checked with the package beside
    /// it as `lower-std` checks it, at the `--checks` levels given. A
    /// file that check refuses is the line `refused: <path>`. The `runtime`
    /// package and the `std` modules are left out. With `--asserts` too, each
    /// file's `check --asserts` block follows its `--bounds` one (`--asserts`
    /// alone prints only those blocks), so the claims are counted as well.
    /// `nikaia run scripts/proved.nika -- REPORT` sums a saved report.
    ///
    /// With `--walk` it lowers nothing and reads no cache either, and writes
    /// what `check --walk` writes, for the toolchain's package
    /// ([ADR-check-walk-v1](../../../docs/specification/adr/adr-check-walk-v1.md) D8).
    /// With `--tree` it writes what `check --tree` writes, for the same
    /// package, and checks nothing either
    /// ([ADR-check-tree-v1](../../../docs/specification/adr/adr-check-tree-v1.md) D8).
    LowerStd {
        /// The sysroot. Defaults to `NIKAIA_SYSROOT`, or the checkout this
        /// compiler was built from.
        #[arg(long)]
        sysroot: Option<PathBuf>,
        /// Write the checker's way through the compiler's own package into
        /// FOLDER, and no other file.
        #[arg(long, value_name = "FOLDER")]
        walk: Option<String>,
        /// Write the syntax tree of the compiler's own package into FOLDER,
        /// and no other file.
        #[arg(long, value_name = "FOLDER")]
        tree: Option<String>,
    },
    /// Write a draft ledger for a Rust crate's boundary
    /// ([ADR-rust-boundary-1](../../../docs/specification/adr/adr-rust-boundary-1.md) D2).
    ///
    /// The command `NK2504` names. It reads the crate's `pub` signatures,
    /// translates them by Part III 15.2's table, and writes
    /// `contracts/<crate>.contracts` — which is then **committed and reviewed
    /// like code**: what a signature cannot say is written fail-closed, and a
    /// `?` in the draft is a person's to fill (D5).
    Describe {
        /// The crate, under the name a program writes: `hyper-shim` in the
        /// manifest is `hyper_shim` here, because that is the crate name Cargo
        /// makes of the key.
        #[arg(value_name = "CRATE")]
        crate_name: String,
        /// The project directory. Defaults to the working directory, and the
        /// search walks up from there to the nearest `nikaia.toml`.
        #[arg(long)]
        project: Option<PathBuf>,
    },
    /// A development aid (#4032): reads each file with both of the compiler's
    /// grammars and says where their trees differ; with `--piece`, reads it
    /// with one rule of the Nikaia grammar and prints what that gives. Goes
    /// when the compiler parses with the Nikaia grammar (#557).
    #[command(hide = true)]
    Grammars {
        /// The rule each file's text is read with.
        #[arg(long)]
        piece: Option<String>,
        #[arg(value_name = "FILE", required = true)]
        files: Vec<PathBuf>,
    },
    /// Manage the user cache (`~/.cache/nikaia`, or `NIKAIA_CACHE_DIR`).
    Cache {
        #[command(subcommand)]
        action: CacheAction,
    },
}

/// What `nikaia cache` does.
#[derive(Subcommand, Debug)]
pub enum CacheAction {
    /// Empty the user cache. Everything in it is rebuilt on demand.
    Clean,
    /// Remove the entries used longest ago until the cache is within its limit
    /// (`NIKAIA_CACHE_LIMIT`, 8 GiB by default), and say what went. A build
    /// that adds an entry does the same by itself.
    Prune,
}

/// `nikaia grammars`: the files' texts to `parser_compare.nika`.
fn grammars(piece: Option<&str>, files: &[PathBuf]) -> Result<i32> {
    use nikaia_compiler::parser_compare::{parser_compare_files, parser_compare_piece};
    let mut texts = Vec::new();
    for file in files {
        texts.push((
            file.display().to_text(),
            std::fs::read_to_string(file)?.into(),
        ));
    }
    let lines = match piece {
        Some(piece) => parser_compare_piece(&texts, piece),
        None => parser_compare_files(&texts, &mut parser::tree_before_the_passes),
    };
    for line in lines {
        println!("{line}");
    }
    Ok(0)
}

/// `rustc --error-format=json … | nikaia explain x.nika`
///
/// Every message rustc reports about the emitted file is placed back in the
/// `.nika` it came from. The text is left alone: because the lowering is name
/// for name (ADR-grammar-lowering-v1 D2), only the position was ever wrong.
fn explain(input: &std::path::Path, settings: &Settings, source: &str) -> Result<()> {
    use std::io::Read;

    // The same switches the build used, or the map would point into a file this
    // run did not emit - which is why they are resolved once and passed in.
    let parsed = parser::parse_to_ast(source)?;
    let lowered = emit::emit_program(&parsed, settings.build)?;

    let mut rustc_json = std::string::String::new();
    std::io::stdin().read_to_string(&mut rustc_json)?;

    let generated = input.with_extension("rs");
    let path = input.display().to_text();
    let generated = generated.display().to_text();

    let diagnostics = diagnostics::translate(&rustc_json, &lowered.map, source);
    let errors = diagnostics.iter().filter(|d| d.level == "error").count();

    for diagnostic in diagnostics
        .iter()
        .filter(|d| diagnostics::is_about_the_program(d))
    {
        print!(
            "{}",
            diagnostics::render(diagnostic, &path, source, &generated)
        );
    }

    if errors > 0 {
        std::process::exit(1);
    }
    Ok(())
}

/// The explanations a single-file `lower` or `check` was asked for:
/// `check --asserts` answers as `lower --asserts` does.
///
/// `--trust`, `--overlaps` and `--sharing` are explanations, so they are
/// answered before the cache is consulted: a build that reuses a cached
/// lowering still answers the question, and the answer cannot differ from the
/// one that lowering was built with. Through `project::explain`, which is the
/// same function `nikaia build` uses (issue #210, the explain modes), over the
/// program the lowering reads (`project::lower_explaining`): its files are
/// parsed, their ledger inferred and its bounds proved once (#727).
fn explanations(args: &Cli) -> project::Explain {
    project::Explain {
        overlaps: args.overlaps,
        sharing: args.sharing,
        tethers: args.tethers,
        trust: args.trust,
        comptime: args.comptime,
        asserts: args.asserts,
        bounds: args.bounds,
        order_free: args.order_free,
        constructs: args.constructs,
        reuse: args.reuse,
        terminates: args.terminates,
        stack: args.stack,
        races: races_asked(args),
        walk: false,
        tree: false,
    }
}

/// The single-file `rust` backend: one `.nika` entry to one `.rs` file.
///
/// Unchanged by the project build, deliberately. A one-off transformation of a
/// file that belongs to no project is a real thing to want (ADR-021 D11), and
/// it is what every test that drives the emitter uses.
fn lower_to_rust(
    input: &std::path::Path,
    output: Option<&std::path::Path>,
    args: &Cli,
    settings: &Settings,
) -> Result<()> {
    let output_path = output
        .map(std::path::Path::to_path_buf)
        .unwrap_or_else(|| input.with_extension("rs"));

    // **The file as its project reads it** (ADR-260 D1): its package and the
    // dependencies the manifest declares, or - outside a project - the file
    // alone, with none (D2). The cache key gains the dependencies with them:
    // their units are part of the program, and the key is made of the
    // program's sources and paths.
    let packages = project::packages_of_file(input, false)?;
    let lowered = project::lower_explaining(
        input,
        settings,
        args.no_cache,
        &packages,
        args.allow_read_from_list.as_deref(),
        explanations(args),
    )?;
    if let Some(why) =
        nikaia_compiler::project_check::project_check_denied_said(&lowered.moved, None)
    {
        refuse!("{why}");
    }
    std::fs::write(&output_path, &lowered.rust)?;
    eprint!("{}{}", lowered.moved, lowered.notes);

    // The ledger goes beside the output, because that is where a build puts
    // what it produced. Part III 13.5 says the project root, which is where
    // `nikaia build` puts it.
    //
    // This runs on a hit too: `--locked` asks whether the *committed* file
    // still matches, and a cached build has as much to answer for there as a
    // fresh one.
    let ledger_path = output_path.with_file_name("nikaia.contracts");
    project::write_ledger(&ledger_path, &lowered.ledger, args.locked)?;
    project::write_ledger(
        &nikaia::contracts::derived_path(&ledger_path),
        &lowered.derived,
        args.locked,
    )?;

    print!(
        "{}",
        cli_commands::cli_commands_lowered(
            input,
            &output_path,
            &settings.words.target,
            lowered.reused
        )
    );

    Ok(())
}

/// The switches of the command line that ask for a report of their own.
fn reports_named(args: &Cli) -> Vec<String> {
    [
        ("--overlaps", args.overlaps),
        ("--sharing", args.sharing),
        ("--tethers", args.tethers),
        ("--trust", args.trust),
        ("--comptime", args.comptime),
        ("--asserts", args.asserts),
        ("--bounds", args.bounds),
        ("--order-free", args.order_free),
        ("--constructs", args.constructs),
        ("--terminates", args.terminates),
        ("--stack", args.stack),
        ("--races", args.races.is_some()),
        ("--findings", args.findings),
    ]
    .into_iter()
    .filter(|(_, asked)| *asked)
    .map(|(name, _)| name.to_text())
    .collect()
}

/// The sysroot the command line names, or this compiler's own.
fn sysroot_of(named: Option<PathBuf>) -> Sysroot {
    named.map_or_else(Sysroot::resolve, Sysroot::new)
}

/// `nikaia lower-std` (ADR-002 D4): `std`'s `.nika` half to the `.rs` beside it.
fn lower_std(sysroot: Option<PathBuf>) -> Result<i32> {
    let sysroot = sysroot_of(sysroot);
    let changed = sysroot::lower_std(&sysroot)?;
    print!(
        "{}",
        cli_commands::cli_commands_lowered_std(&sysroot.std_dir(), &changed)
    );
    Ok(0)
}

/// `nikaia lower-std --bounds` (#1053): the tools package's `--bounds`
/// report, each file seeing the package, at the `--checks` levels
/// given (each `remove` where none is, ADR-prover-checks-v2 D11, D15). With `--asserts`, each file's
/// `check --asserts` block too, after its `--bounds` one; `--asserts` alone
/// prints those blocks alone. With `--findings`, each file's warnings
/// (#1625), after the others.
fn lower_std_bounds(
    sysroot: Option<PathBuf>,
    checks: &[String],
    reports: [bool; 3],
) -> Result<i32> {
    let sysroot = sysroot_of(sysroot);
    let words = checks.join(",");
    let (bounds, overflow) = project::proven_checks(&words)?;
    let through_loops = project::prove_through_loops(&words);
    print!(
        "{}",
        sysroot::bounds_tools(&sysroot, bounds, overflow, through_loops, reports)?
    );
    Ok(0)
}

/// `nikaia describe <crate>` ([ADR-rust-boundary-1](../../../docs/specification/adr/adr-rust-boundary-1.md) D2).
///
/// **What it prints is what a reviewer does next**, which is the whole reason
/// the command exists rather than the file appearing during a build: the draft
/// is read before it is believed, and a line that only said *written* would
/// leave the reader to find out what is in it.
fn describe(crate_name: &str, project: Option<PathBuf>) -> Result<i32> {
    let start = match project {
        Some(directory) => directory,
        None => std::env::current_dir().context("finding the working directory")?,
    };
    // The project and what is said are `cli_commands_describe_root` and
    // `cli_commands_described` (`tools/cli_commands.nika`).
    let root = cli_commands::cli_commands_describe_root(&start)
        .map_err(|error| refusal(error.into(), &RefCell::new(None)))?;
    let written = nikaia::describe::describe(&root, crate_name)?;
    let described = cli_commands::CliDescribed {
        adopted: written.adopted,
        path: written.path,
        version: written.version,
        functions: written.functions as i64,
        types: written.types as i64,
        unanswered: written.unanswered,
        promises: !written.notes.about_the_crate.is_empty(),
        proposed: written.notes.about_a_function.len() as i64,
        narrow: written.narrow,
    };
    print!(
        "{}",
        cli_commands::cli_commands_described(crate_name, &described)
    );
    Ok(0)
}

/// `nikaia build` and `nikaia run` (Part III 13.2).
fn project_command(args: &Cli, command: &Command) -> Result<i32> {
    let release = matches!(
        command,
        Command::Build { release: true, .. } | Command::Run { release: true, .. }
    );
    let (subcommand, directory, program_args) = match command {
        Command::Build { project, .. } => ("build", project.clone(), Vec::new()),
        Command::Update { project } => ("update", project.clone(), Vec::new()),
        Command::Bind {
            language,
            project,
            features,
        } => {
            if let Some(why) = cli_commands::cli_commands_bind_refusal(language) {
                refuse!("{why}");
            }
            let start = match project {
                Some(directory) => directory.clone(),
                None => std::env::current_dir().context("finding the working directory")?,
            };
            let mut project = Project::open(&start, args.target.as_deref())?;
            // `--features` on a program is the drive's `NK1346` (ADR-393 D5).
            let program = features.is_some() && project.settings.words.artifact != "rust-library";
            if !project.settings.library() && !program {
                refuse!(
                    "`nikaia bind` writes a binding over a library: set `artifact = \"c-library\"` \
                     in `[build]` (ADR-284 D4, D26)."
                );
            }
            project.settings.words.bind = Some(language.clone());
            project.settings.words.bind_features = features.as_deref().map(|list| {
                list.split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_text)
                    .collect()
            });
            project
                .settings
                .optimize(&args.optimization, &args.checks)?;
            project.settings.choose_cpu(args.cpu.as_deref())?;
            return drive(args, &project, "build", &[]);
        }
        Command::Run {
            project: None,
            file: Some(file),
            args: program_args,
            ..
        } => {
            // **Run again unchanged, the program runs at once** (#2421):
            // nothing is read, checked or lowered.
            if !reports_asked(args).asked()
                && let Some(code) = project::run_again(
                    file,
                    args.target.as_deref(),
                    args.no_cache,
                    args.allow_read_from_list.as_deref(),
                    &|settings| {
                        settings.words.release = release;
                        command_line_settings(args, settings)
                    },
                    program_args,
                )
            {
                return Ok(code);
            }
            let project = project::project_for_file(
                file,
                args.target.as_deref(),
                args.no_cache,
                args.allow_read_from_list.as_deref(),
                &|settings| {
                    settings.words.release = release;
                    command_line_settings(args, settings)
                },
            )?;
            return drive(args, &project, "run", program_args);
        }
        Command::Run {
            project: Some(_),
            file: Some(_),
            ..
        } => refuse!(
            "`nikaia run` takes a file or `--project`, not both: the file decides its \
             project (ADR-260 D1)."
        ),
        Command::Run { project, args, .. } => ("run", project.clone(), args.clone()),
        Command::Test {
            std: true,
            list,
            filters,
            ..
        } => {
            let filters: std::vec::Vec<std::string::String> =
                filters.iter().map(|f| std::format!("{f}")).collect();
            // Every std package's list (ADR-testing-v1 D16): `runtime` and
            // `parser_runtime` (#3931) are no dependency of the compiler's
            // package, so their lists are handed in, as this crate's own.
            let runtime = nikaia_std::runtime::nikaia_tests()
                .into_iter()
                .map(|(name, run)| (std::format!("runtime::{name}"), run))
                .chain(
                    nikaia_std::parser_runtime::nikaia_tests()
                        .into_iter()
                        .map(|(name, run)| (std::format!("parser_runtime::{name}"), run)),
                )
                .chain(
                    nikaia::nikaia_tests()
                        .into_iter()
                        .map(|(name, run)| (std::format!("nikaia::{name}"), run)),
                )
                .collect();
            let passed = nikaia_compiler::nikaia_run_tests(&filters, *list, runtime);
            std::process::exit(if passed { 0 } else { 1 });
        }
        Command::Test {
            project,
            both_settings,
            bless,
            bless_stderr,
            filters,
            known,
            details,
            run_all,
            ..
        } => {
            return test_command(
                args,
                project.clone(),
                *both_settings,
                (*bless || *bless_stderr).then_some(*bless_stderr),
                filters,
                known.then_some(*details),
                *run_all,
            );
        }
        Command::LowerStd {
            sysroot,
            walk,
            tree,
        } if walk.is_some() || tree.is_some() => {
            let asked = reports_named(args);
            let switch = if walk.is_some() { "--walk" } else { "--tree" };
            if let Some(why) = cli_commands::cli_commands_walk_refusal(switch, &asked) {
                refuse!("{why}");
            }
            let sysroot = sysroot_of(sysroot.clone());
            if let Some(folder) = tree {
                sysroot::tree_std(&sysroot, folder)?;
            }
            if let Some(folder) = walk {
                sysroot::walk_std(&sysroot, folder)?;
            }
            return Ok(0);
        }
        Command::LowerStd { sysroot, .. } if args.terminates || args.stack => {
            nikaia::bounds::walk_afresh();
            let sysroot = match sysroot {
                Some(root) => Sysroot::new(root.clone()),
                None => Sysroot::resolve(),
            };
            print!(
                "{}",
                sysroot::recursion_toolchain(&sysroot, [args.terminates, args.stack])?
            );
            return Ok(0);
        }
        Command::LowerStd { sysroot, .. } if args.bounds || args.asserts || args.findings => {
            nikaia::bounds::walk_afresh();
            return lower_std_bounds(
                sysroot.clone(),
                &args.checks,
                [args.bounds, args.asserts, args.findings],
            );
        }
        Command::LowerStd { sysroot, .. } => {
            // **`lower-std` takes no walk another walker kept**
            // (ADR-prover-loops-v1 D19): the books it writes are the walk's
            // of this compiler. Its own it keeps apart (`bounds::walk_as`).
            nikaia::bounds::walk_afresh();
            return lower_std(sysroot.clone());
        }
        Command::Grammars { piece, files } => return grammars(piece.as_deref(), files),
        Command::Describe {
            crate_name,
            project,
        } => return describe(crate_name, project.clone()),
        Command::Lower { .. }
        | Command::Cache { .. }
        | Command::Check { .. }
        | Command::Fmt { .. }
        | Command::Lsp
        | Command::Migrate { .. }
        | Command::Fix { .. }
        | Command::Tasks { .. }
        | Command::Interpret { .. }
        | Command::Explain { .. } => {
            unreachable!("the single-file verbs are dispatched by `run`")
        }
    };

    let start = match directory {
        Some(directory) => directory,
        None => std::env::current_dir().context("finding the working directory")?,
    };

    let mut project = Project::open(&start, args.target.as_deref())?;
    project
        .settings
        .optimize(&args.optimization, &args.checks)?;
    project.settings.choose_cpu(args.cpu.as_deref())?;
    project.settings.refutations(
        args.refuted_claims.as_deref(),
        args.unproved_claims.as_deref(),
    )?;
    project.settings.checks(args.unproved_checks.as_deref())?;
    project
        .settings
        .sinks(args.raw_sinks.as_deref(), &args.allow)?;
    project.settings.environment(args.environment.as_deref())?;
    project.settings.kani(args.kani);
    project.settings.words.release = release;
    drive(args, &project, subcommand, &program_args)
}

/// A project's `build` or `run`, with the switches this command line set.
/// The command line's settings for `nikaia run <file>` and `check --rustc`,
/// applied before the file is first checked (#1565).
fn command_line_settings(args: &Cli, settings: &mut Settings) -> Result<()> {
    settings.optimize(&args.optimization, &args.checks)?;
    settings.choose_cpu(args.cpu.as_deref())?;
    settings.refutations(
        args.refuted_claims.as_deref(),
        args.unproved_claims.as_deref(),
    )?;
    settings.checks(args.unproved_checks.as_deref())?;
    settings.sinks(args.raw_sinks.as_deref(), &args.allow)?;
    settings.kani(args.kani);
    settings.environment(args.environment.as_deref())
}

fn drive(args: &Cli, project: &Project, subcommand: &str, program_args: &[String]) -> Result<i32> {
    project.drive(
        subcommand,
        program_args,
        args.no_cache,
        args.locked,
        reports_asked(args),
        args.allow_read_from_list.as_deref(),
    )
}

/// What `--races` keeps, handed to the report as `project_check_races`
/// reads it (ADR-races-v1 D6): the kind or `kind:resource`, the status,
/// the module and the format, split by `\u{1f}`; `false` where it is not
/// asked.
fn races_asked(args: &Cli) -> bool {
    let Some(kind) = &args.races else {
        return false;
    };
    let _ = project::RACES_ASKED.set(std::format!(
        "{kind}\u{1f}{}\u{1f}{}\u{1f}{}",
        args.races_status.as_deref().unwrap_or(""),
        args.races_module.as_deref().unwrap_or(""),
        if args.json { "json" } else { "text" },
    ));
    true
}

/// The reports the command line asked a build for.
fn reports_asked(args: &Cli) -> project::Explain {
    project::Explain {
        overlaps: args.overlaps,
        sharing: args.sharing,
        tethers: args.tethers,
        trust: args.trust,
        comptime: args.comptime,
        asserts: args.asserts,
        bounds: args.bounds,
        order_free: args.order_free,
        constructs: args.constructs,
        reuse: args.reuse,
        terminates: args.terminates,
        stack: args.stack,
        races: races_asked(args),
        walk: false,
        tree: false,
    }
}

/// `nikaia test` ([ADR-testing-v1](../../docs/specification/adr/adr-testing-v1.md) D1, D3, [ADR-contracts-v1](../../docs/specification/adr/adr-contracts-v1.md) D7): the test build and the program, each built once, then
/// every test run against them. The steps are `cli_commands_test`
/// (`tools/cli_commands.nika`); the project and the tests read from it stay
/// here, behind `TestHost`.
#[allow(clippy::too_many_arguments)]
fn test_command(
    args: &Cli,
    directory: Option<PathBuf>,
    both_settings: bool,
    bless: Option<bool>,
    filters: &[String],
    known: Option<bool>,
    run_all: bool,
) -> Result<i32> {
    // `Some(stderr)` under `--bless`, `stderr` being `--bless-stderr`.
    let (bless, bless_stderr) = (bless.is_some(), bless.unwrap_or(false));
    // `Some(details)` under `--known`, `details` being `--details`.
    let (known, details) = (known.is_some(), known.unwrap_or(false));
    let start = match directory {
        Some(directory) => directory,
        None => std::env::current_dir().context("finding the working directory")?,
    };
    let mut project = Project::open(&start, args.target.as_deref())?;
    project
        .settings
        .optimize(&args.optimization, &args.checks)?;
    project.settings.choose_cpu(args.cpu.as_deref())?;
    project.settings.refutations(
        args.refuted_claims.as_deref(),
        args.unproved_claims.as_deref(),
    )?;
    project.settings.checks(args.unproved_checks.as_deref())?;
    project
        .settings
        .sinks(args.raw_sinks.as_deref(), &args.allow)?;
    project.settings.environment(args.environment.as_deref())?;
    project.settings.kani(args.kani);
    let filters = filters.to_vec();
    let wanted = |name: &String| project_tests::project_tests_wanted(name, &filters);
    // Under `--known` the known defects alone run (`project_tests_known`).
    // The listing reads what a test build does, its directories called `tests`
    // among it.
    let packages = || project::packages_of(&project.manifest, &project.root, false, true);
    let (mut tests, mut outputs, mut program_tests) = if known {
        (Vec::new(), Vec::new(), project::known_tests(&project.root)?)
    } else {
        (
            nikaia::modules::Program::tests_of(&project.entry(), &packages()?, true)?,
            project::output_tests(&project.root)?,
            project::program_tests(&project.root)?,
        )
    };
    tests.retain(|test| wanted(&test.title));
    outputs.retain(|output| wanted(&output.name));
    program_tests.retain(|program| wanted(&program.name));
    let host = TestHost {
        args,
        start: &start,
        tests,
        outputs,
        program_tests,
        root: &project.root,
        run_all,
        failed: RefCell::new(None),
    };
    let done = cli_commands::cli_commands_test(
        &host,
        &project.root,
        !host.tests.is_empty(),
        !host.outputs.is_empty(),
        !host.program_tests.is_empty(),
        both_settings,
        bless,
        bless_stderr,
        &filters,
        known,
        details,
    );
    done.map_err(|error| refusal(error, &host.failed))
}

/// What a command written in Nikaia threw, as the error it was before the
/// move: a refusal stays a refusal, a failure a plain error, a host step's
/// error itself.
fn refusal(
    error: Box<dyn std::error::Error>,
    failed: &RefCell<Option<anyhow::Error>>,
) -> anyhow::Error {
    let thrown = error
        .downcast_ref::<nikaia_std::error::Raised>()
        .and_then(|raised| raised.inner().downcast_ref::<CliCommandsRefusal>());
    match thrown {
        Some(CliCommandsRefusal::Refused(why)) => nikaia::refused!("{why}"),
        Some(CliCommandsRefusal::Failed(why)) => anyhow::anyhow!("{why}"),
        Some(CliCommandsRefusal::Host) | None => failed
            .borrow_mut()
            .take()
            .unwrap_or_else(|| anyhow::anyhow!("{error}")),
    }
}

/// `result` for the Nikaia side, its error kept in `failed` to be handed back.
fn held<T>(
    result: Result<T>,
    failed: &RefCell<Option<anyhow::Error>>,
) -> std::result::Result<T, Box<dyn std::error::Error>> {
    result.map_err(|error| {
        let said = format!("{error:#}");
        *failed.borrow_mut() = Some(error);
        said.into()
    })
}

/// What `cli_commands_test` asks of the compiler: the command line, the
/// project's directory and the tests read from it.
struct TestHost<'a> {
    args: &'a Cli,
    start: &'a std::path::Path,
    tests: Vec<nikaia::modules::TestCase>,
    outputs: Vec<project::OutputTest>,
    program_tests: Vec<project::ProgramTest>,
    root: &'a std::path::Path,
    /// `--run-all`.
    run_all: bool,
    failed: RefCell<Option<anyhow::Error>>,
}

impl TestHost<'_> {
    fn build_once(&self, testing: bool, variant: &str) -> Result<(i32, Option<PathBuf>)> {
        let args = self.args;
        let mut built = Project::open(self.start, args.target.as_deref())?;
        built.settings.words.tests = testing;
        built.variant = Some(variant.to_text());
        built.settings.optimize(&args.optimization, &args.checks)?;
        built.settings.choose_cpu(args.cpu.as_deref())?;
        built.settings.refutations(
            args.refuted_claims.as_deref(),
            args.unproved_claims.as_deref(),
        )?;
        built.settings.checks(args.unproved_checks.as_deref())?;
        built
            .settings
            .sinks(args.raw_sinks.as_deref(), &args.allow)?;
        built.settings.environment(args.environment.as_deref())?;
        built.settings.kani(args.kani);
        built.drive_to(
            "build",
            &[],
            args.no_cache,
            args.locked,
            project::Explain::default(),
            args.allow_read_from_list.as_deref(),
        )
    }
}

impl cli_commands::CliTestHost for TestHost<'_> {
    fn build(
        &self,
        testing: bool,
        variant: &str,
    ) -> std::result::Result<(i32, Option<PathBuf>), Box<dyn std::error::Error>> {
        held(self.build_once(testing, variant), &self.failed)
    }

    fn run_tests(
        &self,
        test_builds: &[(String, PathBuf)],
        programs: &[(String, PathBuf)],
        settings: &[String],
        bless: bool,
        bless_stderr: bool,
        known: bool,
        details: bool,
    ) -> std::result::Result<i32, Box<dyn std::error::Error>> {
        let suite = project::Suite {
            tests: &self.tests,
            test_builds,
            outputs: &self.outputs,
            programs,
            root: self.root,
            programs_of_their_own: &self.program_tests,
            settings,
            bless,
            bless_stderr,
            known,
            details,
            run_all: self.run_all,
            taken: std::cell::Cell::new(0),
        };
        held(project::run_tests(&suite), &self.failed)
    }
}

/// What the manifest still accepts and the compiler no longer reads.
///
/// A note rather than a failure: [ADR-303](../../docs/specification/adr/adr-303.md)
/// D5 moved `cleanup-deadline` to the runtime configuration file, and a
/// manifest written to the specification that documented it must not stop
/// compiling because of the move. The note is what makes the move discoverable
/// instead of silent.
fn report_moved_keys(manifest: &Manifest) {
    for note in manifest.notes() {
        eprintln!("note: {note}");
    }
}

/// **What a verb that takes one file does with it** (ADR-260 D3).
enum Verb<'a> {
    Lower { output: Option<&'a std::path::Path> },
    Check { rustc: bool, walk: bool, tree: bool },
    Interpret,
    Explain,
}

/// The settings a verb reads `input` with: its project's, then the command
/// line's.
fn file_settings(args: &Cli, input: &std::path::Path) -> Result<Settings> {
    // Resolved before anything is read, so a mistyped switch - in the manifest
    // or on the command line - fails on its own account rather than after a
    // compile. A target the toolchain cannot build for is refused here too:
    // emitting code for a different machine than the one named would be worse
    // than any name this switch replaced (ADR-037 D1).
    let manifest = Manifest::find(input)?;
    report_moved_keys(&manifest);
    let mut settings = Settings::resolve(&manifest, args.target.as_deref())?;
    settings.optimize(&args.optimization, &args.checks)?;
    settings.refutations(
        args.refuted_claims.as_deref(),
        args.unproved_claims.as_deref(),
    )?;
    settings.checks(args.unproved_checks.as_deref())?;
    settings.sinks(args.raw_sinks.as_deref(), &args.allow)?;
    settings.environment(args.environment.as_deref())?;
    settings.kani(args.kani);
    if let Some(missing) = settings.build.target.unbuildable(settings.library()) {
        refuse!(
            "cannot build for `{}` yet: {missing}",
            settings.build.target.triple()
        );
    }
    Ok(settings)
}

/// The single-file verbs: `nikaia lower`, `interpret` and `explain`.
fn single_file(args: &Cli, input: &std::path::Path, verb: Verb<'_>) -> Result<()> {
    let settings = file_settings(args, input)?;
    let source = std::fs::read_to_string(input)?;

    match verb {
        Verb::Explain => explain(input, &settings, &source),
        Verb::Interpret => {
            let parsed = parser::parse_to_ast(&source)?;
            let interpreter = interpreter::Interpreter::new(parsed.interner.clone());
            interpreter.run(&parsed);
            Ok(())
        }
        Verb::Lower { output } => lower_to_rust(input, output, args, &settings),
        Verb::Check { rustc, walk, tree } => {
            let packages = project::packages_of_file(input, false)?;
            project::lower_explaining(
                input,
                &settings,
                true,
                &packages,
                args.allow_read_from_list.as_deref(),
                project::Explain {
                    walk,
                    tree,
                    ..explanations(args)
                },
            )?;
            if rustc {
                let project = project::project_for_file(
                    input,
                    args.target.as_deref(),
                    args.no_cache,
                    args.allow_read_from_list.as_deref(),
                    &|settings| command_line_settings(args, settings),
                )?;
                let code = drive(args, &project, "check", &[])?;
                if code != 0 {
                    std::process::exit(code);
                }
            }
            println!("Checked {}", input.display());
            Ok(())
        }
    }
}

/// **A refusal leaves quietly; a failure of this compiler keeps its backtrace.**
///
/// `main` used to be `-> Result<()>`, so Rust's own reporting printed
/// `Error: {:?}` for everything - and anyhow's `Debug` carries the backtrace where
/// `RUST_BACKTRACE` is set. For a program that does not compile that is this
/// compiler's internals on a user's screen after the diagnostics had already said
/// what was wrong (`diagnostics::Refused`). For a compiler that cannot read a file
/// the frames are the most useful thing there is, so those are untouched.
pub fn main() -> std::process::ExitCode {
    // **The compiler's own output by line** (ADR-output-buffering-v1 D1): its
    // tools print through `std`'s buffer and it ends at many
    // `process::exit`s, none of them the runtime's end path, so nothing
    // is held where it could be lost.
    nikaia_std::io::out_set(Some(true));
    let code = main_run();
    let _ = nikaia_std::io::out_flush();
    // What this run added to the user cache is held to its limit (#724).
    nikaia::cache_settle();
    prover_counts();
    code
}

/// `NIKAIA_PROVER_COUNTS`: what the prover's extra work came to (ADR-359
/// D2, D6, D13), counted.
fn prover_counts() {
    if std::env::var_os("NIKAIA_PROVER_COUNTS").is_some() {
        let (runs, second, divisors) = nikaia::prove::totals();
        let (loop_claims, loop_queries) = nikaia::prove::loop_totals();
        let (searched, read, unfound, outside) = nikaia::prove::invariant_totals();
        eprintln!(
            "prover: {runs} calls run for claims, {second} claims asked a second time, {divisors} divisors asked, {loop_claims} claims asked through a loop with {loop_queries} loop queries, {searched} invariants searched, {read} read from nikaia.proofs, {unfound} searches found none, {outside} invariants searched outside a build, {} units walked through loops",
            nikaia::bounds::walked_through_loops()
        );
        eprintln!(
            "handed: {} of the ledger's proofs taken by the check",
            nikaia::prove::handed_total()
        );
    }
}

fn main_run() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprint!("{}", diagnostics::error_text(&error));
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    // Cargo owns the wrapper's argument list, so this cannot be a flag or a
    // subcommand: the marker in the environment is the only channel available,
    // and it is read before `clap` sees an argument list it would not
    // recognise (ADR-002 D1).
    if std::env::var_os(project::WRAPPER_MARKER).is_some() {
        let code = project::wrapper_main()?;
        std::process::exit(code);
    }

    let mut args = Cli::parse();
    // **`--deny-warnings` reaches every nested run through the environment**
    // (#4269): Cargo's wrapper and a test's own `nikaia` read the variable,
    // and this crate sets no variable of its own process, so it runs itself
    // again with it set.
    if args.deny_warnings && !nikaia_compiler::project_check::project_check_denying() {
        let exe = std::env::current_exe().context("finding this compiler")?;
        let status = std::process::Command::new(exe)
            .args(std::env::args_os().skip(1))
            .env(
                nikaia_compiler::project_check::project_check_deny_var(),
                "1",
            )
            .status()
            .context("running this compiler with warnings denied")?;
        std::process::exit(status.code().unwrap_or(1));
    }
    // A walk taken from the cache searches nothing (ADR-270 D19 as amended
    // on 2026-11-30).
    args.no_cache |= args.search_unproved;
    nikaia::proofs::set_search_unproved(args.search_unproved);
    if let Some(asked) = &args.bounds_trace {
        nikaia::bounds_report::trace_at(asked.clone());
    }

    let Some(command) = &args.command else {
        refuse!(
            "Nothing to do. Run `nikaia build` inside a project, or \
             `nikaia lower <file.nika>` for a single file. `nikaia --help` lists \
             every command."
        );
    };
    match command {
        Command::Lower { file, output } => single_file(
            &args,
            file,
            Verb::Lower {
                output: output.as_deref(),
            },
        ),
        Command::Check {
            file,
            rustc,
            walk,
            tree,
        } => {
            if let Some(folder) = walk {
                let _ = project::WALK_FOLDER.set(folder.clone().into());
            }
            if let Some(folder) = tree {
                let _ = project::TREE_FOLDER.set(folder.clone().into());
            }
            let (rustc, walk, tree) = (*rustc, walk.is_some(), tree.is_some());
            if let Some(file) = file {
                return single_file(&args, file, Verb::Check { rustc, walk, tree });
            }
            let host = project::CheckProject {
                settings: &|input| file_settings(&args, input),
                allowlist: args.allow_read_from_list.as_deref(),
                want: explanations(&args),
            };
            let one_file = match (rustc, walk, tree) {
                (true, _, _) => Some("--rustc"),
                (_, true, _) => Some("--walk FOLDER"),
                (_, _, true) => Some("--tree FOLDER"),
                _ => None,
            };
            let code = nikaia_compiler::project_check::project_check_project(&host, one_file)
                .map_err(|error| anyhow::anyhow!("{error}"))?;
            std::process::exit(code);
        }
        Command::Lsp => {
            let code =
                nikaia_std::rt::exec::block_on(nikaia_compiler::lsp::lsp_serve(&project::Lsp))
                    .map_err(|error| anyhow::anyhow!("{error}"))?;
            std::process::exit(code as i32);
        }
        Command::Fmt { files, check } => {
            let start = std::env::current_dir().context("finding the working directory")?;
            let code = nikaia_std::rt::exec::block_on(nikaia_compiler::fmt::fmt_run(
                &nikaia::fmt::Host,
                &start,
                files,
                *check,
            ))
            .map_err(nikaia::fmt::thrown)?;
            std::process::exit(code);
        }
        Command::Migrate { edition, files } => {
            let code = match edition.as_str() {
                "print-throws" => nikaia::migrate::print_throws(files)?,
                _ => nikaia::migrate::run(files)?,
            };
            std::process::exit(code);
        }
        Command::Fix {
            paths,
            dry_run,
            only,
        } => {
            let named: Vec<String> = paths
                .iter()
                .map(|path| path.display().to_string().into())
                .collect();
            let code = nikaia_std::rt::exec::block_on(nikaia_compiler::fix::fix_run(
                &project::Lsp,
                &named,
                *dry_run,
                &only
                    .iter()
                    .map(|code| code.to_uppercase().into())
                    .collect::<Vec<String>>(),
            ))
            .map_err(|error| anyhow::anyhow!("{error}"))?;
            std::process::exit(code as i32);
        }
        Command::Tasks { pid } => {
            // The signal, the wait and the read are `tasks_view_show`
            // (`compiler/tasks_view.nika`).
            let dump =
                nikaia_std::rt::exec::block_on(nikaia_compiler::tasks_view::tasks_view_show(*pid))
                    .map_err(|error| anyhow::anyhow!("{error}"))?;
            print!("{dump}");
            Ok(())
        }
        Command::Interpret { file } => single_file(&args, file, Verb::Interpret),
        Command::Explain { file } => single_file(&args, file, Verb::Explain),
        Command::Cache {
            action: CacheAction::Clean,
        } => {
            let dir = orchestrator::cache::clean()
                .with_context(|| "emptying the user cache".to_text())?;
            println!("emptied {}", dir.display());
            Ok(())
        }
        Command::Cache {
            action: CacheAction::Prune,
        } => {
            nikaia::cache_prune().map_err(|thrown| anyhow::anyhow!("{}", thrown.split().0))?;
            Ok(())
        }
        command => {
            let code = project_command(&args, command)?;
            nikaia::cache_settle();
            prover_counts();
            std::process::exit(code);
        }
    }
}
