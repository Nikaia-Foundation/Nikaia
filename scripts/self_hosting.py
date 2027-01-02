#!/usr/bin/env python3
"""How much of the compiler is written in Nikaia (ADR-294 D4).

Stage 1 of ADR-001 D4 is Nikaia compiling Nikaia, and ADR-294 reaches it a
module at a time. This counts where the road stands: the lines of the
toolchain that are Rust (`crates/nikaia/src`), the lines that are Nikaia (the
`.nika` files under `crates/nikaia-compiler/src/` the toolchain calls), and the
share of the second in both.

A line is one that says something: blank lines and lines that are only a
comment are not counted in either language, so a well-commented module does
not move the number and a moved one is measured by its code.

Usage:
    scripts/self_hosting.py           print the table and the share
    scripts/self_hosting.py --share   print the share alone, as `N.N %`
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUST = ROOT / "crates" / "nikaia" / "src"
TOOLS = ROOT / "crates" / "nikaia-compiler" / "src"
# The logic layer and the solvers the compiler depends on (ADR-270 D1, #2020).
LOGIC = ROOT / "packages" / "logic" / "src"


def source(name):
    """Where one of the toolchain's `.nika` files lives: the compiler, or the
    package `logic` it depends on."""
    path = TOOLS / name
    return path if path.exists() else LOGIC / name

# The toolchain's Nikaia, and the Rust module each one took the place of or
# serves.
COMPILER_NIKA = {
    "spelling.nika": "check: *did you mean* (0.0.238)",
    "check_view_ends.nika": "check: where a list of views ends on each path through a statement (#5077)",
    "dsl.nika": "dsl: a body's parameters, the shadow types, the drivers and the check of a call (0.0.248, 0.0.335)",
    "rust.nika": "describe: reading a crate's Rust (ADR-rust-boundary-1)",
    "fixed.nika": "fixed: FNV-1a and CHD (0.0.250)",
    "template.nika": "emit::template: the HTML scan (0.0.252)",
    "ledger.nika": "contracts: reading a ledger back, whole, and writing a signature in its spelling (0.0.258, 0.0.292, 0.0.333)",
    "manifest.nika": "manifest: what nikaia.toml may say (0.0.260)",
    "ast.nika": "ast: the syntax tree (ADR-294, 0.0.275)",
    "fold.nika": "fold: a constant's value (ADR-294 D11, 0.0.278), on integers.nika's arithmetic (0.0.420)",
    "trust.nika": "contracts::trust: what --trust says (0.0.281), and which maps keep the fast hash (0.0.743)",
    "ty.nika": "contracts::ty, the ledger's records and what the checker asks of a type (ADR-294, 0.0.285-295)",
    "sources.nika": "describe: the files a crate is read from (0.0.308)",
    "paths.nika": "describe: a crate's module paths and `pub use` (0.0.309)",
    "crossing.nika": "describe: what crosses a thread, and the notes (0.0.311, 0.0.316)",
    "signature.nika": "describe: a Rust signature in the ledger's words (0.0.314, 0.0.316)",
    "surface.nika": "describe: what a crate offers (0.0.315)",
    "findings.nika": "a refusal a check of the toolchain reports, as one record (0.0.320)",
    "traits.nika": "traits: an impl against the trait it implements (0.0.320)",
    "throws.nika": "contracts::throws: the error sets' fixpoint, what a `throw` names, and the walk of what a body throws (0.0.321, 0.0.341), and the graph over a unit with the checker's method calls (0.0.396)",
    "locks.nika": "contracts::locks: which functions can open a lock, the fixpoint (0.0.322), the walk, the doors and the graph over a unit (0.0.395)",
    "touch.nika": "contracts::touch: when two resources force an order, the touches fixpoint (0.0.324), what a body reaches and the graph over a unit (0.0.397)",
    "calls.nika": "contracts::sync::reached: what a call resolves to, for every analysis (0.0.325)",
    "foreign.nika": "the walk of the tree, for foreign, contracts::trust, contracts::locks, contracts::keep, contracts::keeps, contracts::touch and contracts::sync (0.0.334-0.0.343)",
    "names.nika": "contracts::order and contracts::send: every name an expression or a statement mentions (0.0.338, 0.0.340)",
    "specbook.nika": "specbook: the specification's blocks and the readings a block can have (0.0.344)",
    "rustc_words.nika": "diagnostics: a rustc message in the words the program wrote, and how a message is set down (0.0.345, 0.0.346)",
    "parse_notes.nika": "parser: a parse error's reading, the text half (0.0.347)",
    "diffs.nika": "project: what changed in a ledger, and an output test's difference (0.0.350)",
    "project_check.nika": "project: the refusal summary of check, the switches that make a finding a warning, the --locked texts (P2)",
    "cli_commands.nika": "commands: `nikaia test`'s builds per setting and the run of its tests, the project `describe` works for and what it says, what `lower` and `lower-std` say, the languages `bind` binds (M9)",
    "project_features.nika": "project: the features of a rust-library, their roots, what each reaches, the cfg of each item, the optional dependencies and the Cargo [features] table (ADR-393 D2-D3, D6)",
    "project_drive.nika": "project: a build's and a run's steps, the members lowered in order, the gen files and switches, the toolchain refusals, the fast path, direct run or cargo run, the c-library outputs (P5c)",
    "project_write.nika": "project: the ledger and the proofs written, or under --locked compared (C1)",
    "project_lower.nika": "project: a lowering's steps, the cache hit's replay, the published contracts merged into the ledger, the notes (P5b)",
    "project_members.nika": "project: a build's packages, a dependency's renames, the members and the order they are lowered in, a package's crate root (P4a); a build's foreign boundary: the crates it declares, their descriptions and sources that moved, the proofs' digest (P4b)",
    "project_settings.nika": "project: the build settings' words, what `--refuted-claims`, `--unproved-claims`, `--optimization` and `artifact` may say, the cache key of a build, the CPU level's Cargo configuration and RUSTFLAGS, the panic strategy (P1)",
    "project_tests.nika": "project: the test runner's discovery of output tests and test programs, what they expect, the refusal test, the verdict line (P3a)",
    "sysroot_cache.nika": "sysroot: the sysroot's paths, the CPU levels and native's key, the tools package as files, lower-std's cache keys and entries (S2)",
    "sysroot_package.nika": "sysroot: the tools package assembled from the lowered files: the refusals of a file, its interface without bodies, pub(crate) on the items another module calls, each file's facade and the index (S1)",
    "walker_kept.nika": "bounds: the key `lower-std` keeps a walk under for itself, and when it takes one (new, #4715)",
    "walker_digest.nika": "bounds: which walker a compiler holds, by the declarations its walks reach (new, #4715)",
    "types.nika": "types: a name declared twice, a bound naming no trait, a type nothing declares (0.0.354)",
    "views.nika": "views: where a naked view parameter's view ends up, NK2302 and the buffer the emitter names (0.0.355)",
    "render.nika": "diagnostics: a finding laid out on the lines it is about, each place underlined, and NK2202's message (0.0.356, 0.0.358), a relayed rustc message, laid out (0.0.748)",
    "boundaries.nika": "diagnostics: a backend mismatch at a boundary said as the stale ledger it is (0.0.358)",
    "diagnostics.nika": "diagnostics: a backend message placed on its .nika line, its words and notes in this language, the internal error noticed (M3)",
    "threads.nika": "contracts::send: whether a value may cross a thread, to our own code or to code nothing describes (0.0.361)",
    "order.nika": "contracts::order: a statement reduced to an operation or the reason it cannot be, and whether two statements, or a run of them, keep their order, and the `--overlaps` report (0.0.362-0.0.364)",
    "tether.nika": "contracts::tether: the states a signature's views solve to, a parse that views its input, a body that makes a buffer of its own (0.0.374), the --tethers report (0.0.752)",
    "maps.nika": "contracts::maps: which map positions of a `pub` signature are one map and what the body puts into each, the `maps` ledger lines and the hidden-parameter shape (R-2; the Rust adapter keeps `Seeds`)",
    "type_rules.nika": "type_rules: a struct's rules read and built as `assert`s, which types a file changes outside their methods, which rules a method keeps (R-3; the Rust adapter keeps the in-place rewrites)",
    "one_variant.nika": "one_variant: an enum of one variant written by its type's name, rewritten to the long form after parsing, and NK1252 for one of several (ADR-patterns-v1, #4023; the Rust adapter raises the refusal)",
    "parser_leaves.nika": "parser: the whitespace skip's state - runs, doc comments, comment places (R-4; the Rust adapter keeps the grammar)",
    "sharing.nika": "contracts::sharing: the reasons a count stays atomic, the decisions and their report, the slot keys, what holds a `Shared` and what a hull lowers to, the classes the handles join and what each one gets, and what the walk asks of one expression (0.0.375, 0.0.377, 0.0.387), and the walk that joins every handle into its allocation class (0.0.401)",
    "keep.nika": "contracts::keep: which types hold a view and why one cannot go into a handle, the methods that keep, drop, take or own, the keeping method's key, a callee's and a local's name (0.0.376)",
    "modules.nika": "modules: the names a file declares, and the refusal for a `use` that names a path, a name twice, or a package the file cannot reach (0.0.379); what a build says about its `pub` functions' pausing, and a test build's dispatcher (0.0.409); a program's dependency ledgers merged, its groups and paths (M1)",
    "tiers.nika": "text_tiers: what a method's name says about the text it hands back, and which containers text is followed into (0.0.383)",
    "lends.nika": "contracts::keeps: whether a callee lends a parameter, whether a ledger says a type copies, and whether a value moves (0.0.384), and the least fixpoint of what each function keeps (0.0.399)",
    "parse_numbers.nika": "parser: a number as it is read - the four spellings, the separator, a scale - and every way it is refused (0.0.744)",
    "interpreter.nika": "interpreter: what `nikaia interpret` walks and says of `main` (0.0.744)",
    "parse_errors.nika": "parser: a parse error in the reader's words - what was expected, the mistake where it was made, the notes (0.0.747)",
    "parse_findings.nika": "parser: a parse error, NK1307, a source too long and a grammar-copy refusal as findings, and the line a refusal travels as (#557 step 4b)",
    "tree_build.nika": "parser: what the grammar's actions build the tree with - the postfix steps, the folds of a head and its tails, a lambda's parameters, a guarded jump (0.0.749)",
    "node_numbers.nika": "parser: the numbering pass - every parsed node its id, in input order and dense, and the span table by number (ADR-383)",
    "parsed_tree.nika": "parser: the aliases a file declares, and a file's declared types with their views written back as lists (0.0.751)",
    "libraries.nika": "libraries: the linker flags a package may be handed from `pkg-config`'s words, and the flags as `rustc` takes them (0.0.742)",
    "assets.nika": "assets: why a read at build time is refused and the way out, the allowlist's lines, a path that leaves the root, the entries nothing read (0.0.389)",
    "sync.nika": "contracts::sync: the greatest fixpoint of which functions keep their claim to be `sync`, the ones only their lambdas pause, and the shortest way to a pause (0.0.390), the walk of what a body does to its claim and the check of what a `sync` function may not call (0.0.398)",
    "escapes.nika": "build_time: what the `\\` in a written literal means, the escape nothing names, and a value spelled back as a literal (0.0.391)",
    "dump.nika": "grammar_run: the encoder a grammar run at build time prints its result with, written from the declaration (0.0.392)",
    "describe.nika": "describe: what a description holds - the entries, the types they name, what the describer saw and did not claim (0.0.394)",
    "keeps.nika": "contracts::keeps: what a body does with each of its parameters - the walk, what one expression keeps, and the method candidates (0.0.400)",
    "buffers.nika": "contracts::keep: where each buffer lives - the walk that follows a view to every place it leaves, and the plan of keeps and refusals (0.0.404)",
    "text_tiers.nika": "text_tiers: what a declared `String` is below - the walk of every value's kind of text into the positions it reaches, the fixpoint over them, and where a value is handed into a mixed one; and a name's alias spelled out (0.0.405)",
    "text_tiers_write.nika": "text_tiers: the nodes the tier pass replaces - a value handed into a mixed position wrapped, the ids a clone shares made its own, a `comptime` `String` made a view - and the walk that does it (#4024)",
    "ledger_text.nika": "contracts: a ledger as it is written out - `nikaia.contracts`, the record of what it was derived from, and a description's header - and the `throws` list a diagnostic quotes (0.0.406)",
    "declared.nika": "contracts: what a declaration says before any body is read - the type a `.nika` declaration names, and the entry a function's and a trait method's declaration makes (0.0.407, 0.0.408), and an enum's cases and a struct's fields (0.0.745)",
    "ledger_items.nika": "contracts: what the ledger's item loop reads off a declaration - the types a file declares, an impl head's parameters, a literal, the entries of an extern block and a grammar, a build-time value as the literal both languages spell alike, and the ensures of an expression function (0.0.750)",
    "ledger_defaults.nika": "contracts: the value of one attribute (ADR-331 D6, D8) and the options whose default is an expression to evaluate (ADR-option-default-v1 D1)",
    "ledger_ops.nika": "contracts: what a build does with a package's ledger as a whole - the entries it publishes, whether it may be believed against its sources, and taking it in under the names a caller writes (0.0.408)",
    "contracts_core.nika": "contracts: a ledger with its header, a contract read back with the record beside it, a call's arguments and a `sync`'s source (M16)",
    "written.nika": "check: an expression or a pattern written back the way the source wrote it, for an `assert`'s failure and a refusal's quote (0.0.410)",
    "check_words.nika": "check: the words its refusals are made of - an article, a count, a list of names, the nearest spelling, the note on a word another language reserves - and which lookups lend their key (0.0.411)",
    "check_types.nika": "check: what it asks of one type by itself - whether it moves or copies, a view of it and what a view is of, what a hull holds and what goes into one, lists, collections and text, and the way out of a mismatch (0.0.412), and what a `for` binds (0.0.415)",
    "check_calls.nika": "check: what it reads off a callee's signature - the arguments a call passes, what the receiver's and the arguments' types bind, and what a sequence a call hands back is as a whole (0.0.415)",
    "integers.nika": "build_time: an integer while the program is built - a magnitude and a sign - and what the evaluator does with two of them (0.0.416), asked with `checked_` (ADR-315, 0.0.420)",
    "build_values.nika": "build_time: what a build-time expression comes to - a number, a truth value, text, a list, a tuple, a variant or a struct - and what an operator and an index make of them (0.0.417)",
    "check_numbers.nika": "check: a number and the type it has to fit - NK1116, said of an Integer and of a fold past the 65 bits (0.0.426)",
    "bounds_basic.nika": "bounds: the loop over a list's own length that makes an index check unneeded (ADR-prover-checks-v2 D3), which methods keep a list's length, and whether a body binds a name again (0.0.428, 0.0.429)",
    "bounds_body.nika": "bounds: what a loop's body does - a break that leaves it, the lists a turn pushes onto once, and the names a deferred body changes (ADR-prover-walk-v1 D1, 0.0.431)",
    "bounds_derived.nika": "bounds: a private function's preconditions, derived from what every call site in the package proves (ADR-prover-found-facts-v1 D11, #1331)",
    "bounds_frame.nika": "bounds: each function's frame, what it may write through `mut self` and its `mut` parameters, over the call graph to a fixed point (ADR-prover-found-facts-v1 D12, #1328)",
    "bounds_rules.nika": "bounds: rules between a struct's private list fields, read off the source, checked against every method that writes them, and used as facts (ADR-contracts-v1 D21, #1330)",
    "bounds_shape.nika": "bounds: what the aggressive walk reads off a body once - its constants, unsigned names, the lists whose every write it sees and their aliases (ADR-prover-found-facts-v1 D1, 0.0.436)",
    "bounds_report.nika": "bounds: the `--bounds` report - the sites of a file's items, grammars and folds walked, sorted and laid out with their reasons (S2)",
    "cexport_model.nika": "cexport: the entry points of a library C calls and the shapes that cross the boundary, read off the declarations (0.0.746)",
    "cexport.nika": "cexport: the wrapper around each entry point and the header (0.0.746)",
    "cexport_mirror.nika": "cexport: an `extern` struct or enum as C lays it out (0.0.746)",
    "cexport_python.nika": "cexport: `nikaia bind python`'s ctypes module (0.0.746)",
    "cexport_node.nika": "cexport: `nikaia bind node`'s entries, module and binding.gyp (0.0.746)",
    "cexport_node_text.nika": "cexport: the fixed C of the N-API module (0.0.746)",
    "logic_lia.nika": "logic: the reference solver's types, the bounds of a query, the elimination and the certificate it ends on (0.0.754)",
    "logic_search.nika": "logic: the search with a split on demand, the checker, and models (0.0.754)",
    "logic_normal.nika": "logic: a query in normal form, certificates and models as text (0.0.754)",
    "logic_smtlib.nika": "logic: a query as SMT-LIB 2, and a script read back (0.0.754)",
    "logic_alethe.nika": "logic: a proof as Alethe (0.0.754)",
    "logic_horn.nika": "logic: a loop as Horn clauses, its SMT-LIB HORN text, and an invariant checked by three queries (0.0.1000)",
    "prover_loops.nika": "prove: a while loop as the logic layer's loop problem, closed forms and intervals, an invariant checked by three queries (0.0.1000)",
    "grammar_decode.nika": "grammar_run: what a grammar run at build time printed read back, and the text of the sub-program and its manifest (0.0.755)",
    "grammar_types.nika": "parser: a grammar rule that takes types copied once per list of type arguments (ADR-grammar-typed-read-v2 D1)",
    "grammar_run.nika": "grammar_run: a grammar run's sub-project written, built with Cargo and run over its input (GR)",
    "comptime_driver.nika": "comptime_run: the sub-program's main and its site table, and the bundle it links against (0.0.757)",
    "comptime_bundle.nika": "comptime_run: the run bundle built with Cargo and its fingerprint, the build-time sub-program compiled with rustc and run (K3b)",
    "comptime_tree.nika": "comptime_run: the sub-program's tree - the file without its main and constants, the constants as literals, the value function - and the callee a refused run is blamed on (K1, K2)",
    "build_eval.nika": "build_time: the evaluator of a build-time expression - calls, loops, text, structs, variants and a grammar run (0.0.760)",
    "bounds_kept.nika": "bounds: a file's walk as the text the user cache keeps, and read back (ADR-prover-loops-v1 D19)",
    "bounds_matched.nika": "bounds: what a grammar alternative's bindings matched, and what a callee's ledger entry ensures (0.0.763)",
    "prove_run.nika": "prove: the rounds of walks and runs for claims, the integer comptimes, a checked model of a refuted claim, whether one contract implies another, the ledger with what was published (owner experiment)",
    "proofs_answers.nika": "proofs: a question asked through the book, its key, the entry read back where it checks or searched and recorded, the loops' invariants by place, the file written and compared (owner experiment)",
    "proofs_book.nika": "proofs: nikaia.proofs as text, read back and rendered (0.0.763)",
    "check_flow.nika": "check: what the checker keeps while it walks one body - the flags of the walk, the method sets, the read index, the open numbers and the unsigned slots (0.0.814)",
    "check_fallible.nika": "check: a method call or loop that can fail or pause, a deref seen through, the cleanup a type holds (0.0.819)",
    "check_boxes.nika": "check: what a pattern asks of a boxed part (NK1193) and a match that misses a case (NK1151) (0.0.821)",
    "check_parts.nika": "check: a read extended by a field, a fold part that may pause, a field that holds code (0.0.821)",
    "check_numbers3.nika": "check: the open numbers a body leaves, decided by their uses (0.0.821)",
    "check_lambdas.nika": "check: what a kept lambda captures: hulls and the values it takes (0.0.823)",
    "check_numbers4.nika": "check: the open numbers a value is made of (0.0.823)",
    "check_reads.nika": "check: a view compared with a value, a lookup key lent, a map read kept, reads, casts (0.0.819)",
    "check_places.nika": "check: a jump with no loop, a door written wrong, an owned place, the match over several errors (0.0.819)",
    "check_host.nika": "check: the services the checker asks of the compiler (CheckHost) and the seven functions below the core that needed them (0.0.818)",
    "check_state.nika": "check: the records the checker's state holds - a name in scope, what was taken or read of a path, a way out, a body that repeats - and the questions each answers (0.0.774)",
    "check_walk.nika": "check: the expressions and the blocks an expression or a statement holds, for the checker's walks (0.0.774)",
    "check_decls.nika": "check: what the program declares - structs, enums, bounds, grammars - and what a type is called to the checker (0.0.775)",
    "check_imports.nika": "check: what a `use` may name, a grammar's names and a `sync(f)` (0.0.775)",
    "check_scope.nika": "check: the names in scope and the function a written name resolves to (0.0.775)",
    "check_refusals.nika": "check: refusals that need a name, a type or two and nothing else of the walk (0.0.775)",
    "check_names.nika": "check: a reserved word used as a name, a module used without its line, a bit operator on something with no bits (0.0.775)",
    "check_patterns.nika": "check: what a `match` arm's pattern binds, and to what type (0.0.775)",
    "check_values.nika": "check: whether a value is taken away or copied, and a value handed to a callee that keeps it (0.0.775)",
    "check_access.nika": "check: what a name reaches - private fields, options, struct literals, patterns that bind unevenly (0.0.775)",
    "check_literals.nika": "check: tables, an index computed at build time, a thrown value and a C handle (0.0.775)",
    "check_buildtime.nika": "check: values built at build time, lists, constructors and the members of a reflected field or variant (0.0.775)",
    "check_with.nika": "check: `asset`, `with`, a missing field, a `catch` over nothing and a statement after a jump (0.0.775)",
    "check_shapes.nika": "check: the shape of an expression, a pattern or a type - where a place roots, what a `const` is called, whether a block leaves (0.0.775)",
    "check_lookups.nika": "check: what a name in an expression stands for, and how the checker learns what the program and `std` declare (0.0.775)",
    "check_boundary.nika": "check: what a declared type is called below, what a field of a `const` may be, where a `??` lends (0.0.775)",
    "check_pauses.nika": "check: a call that may pause where a lock is held, a lambda runs on every core, a grammar acts or a function is `sync` (0.0.776)",
    "check_doors.nika": "check: a lock inside a lock, a file read under a lock, a name shared by cores, a `set` that reads what it writes (0.0.776)",
    "check_buildtime2.nika": "check: a `comptime` that the build may not run, ran past a bound or depends on itself (0.0.776)",
    "check_takes.nika": "check: what was taken, what was read after, what a loop or a lambda takes again, and a part of a `mut` parameter not given back (0.0.786)",
    "check_widen.nika": "check: which integer type holds both, where a value widens, where text stands for a file's name, and the reports of NK1102, NK1157 and NK1200 (0.0.787)",
    "check_reports.nika": "check: a bound an argument does not meet, a change to a binding not declared mut, a grammar that did not run, an escape, a handle of one value and a std name without its module (0.0.788)",
    "emit_ops.nika": "emit: the operators, the jumps, the numbers and the indices the emitter asks about (0.0.789)",
    "emit_text.nika": "emit: string literals, format strings, f-string formats and the spelling of a type and a literal (0.0.789)",
    "emit_items.nika": "emit: the extern parameters, results and handles, the foreign traits, declared errors and the sum of a throws list (0.0.789)",
    "emit_walk.nika": "emit: every expression inside a block or an expression, and the holes of a template (0.0.789)",
    "emit_reach.nika": "emit: which pausing functions reach which, and so which futures are infinitely sized (0.0.790)",
    "emit_locals.nika": "emit: the locals of a body that are never negative (0.0.790)",
    "emit_order.nika": "emit: the order of a block's statements, an unconditional write before the ifs that cannot tell (0.0.1194)",
    "check_consts.nika": "check: a computed value as the program holds it, and whether it crosses as the fixed type its declaration names (0.0.791)",
    "check_exprs.nika": "check: eight reports about one expression, said in its own words (0.0.791)",
    "emit_calls.nika": "emit: whether a call pauses or can fail, the errors a set of branches throws, and whether a function returns an Either (0.0.792)",
    "check_facts.nika": "check: the facts the checker leaves for the emitter, one struct (0.0.794)",
    "parsed_view.nika": "check: what the checker reads of a parsed file, borrowed (0.0.812)",
    "check_items.nika": "check: the questions asked of a file's items - what it declares, extern types, placeholders, the heads and traits nothing declares, the types that hold themselves (0.0.812)",
    "emit_out.nika": "emit: the text being written and the map of where each run of it came from (0.0.796)",
    "check_fields.nika": "check: a field read through ?., a ?. or ?? over a value never absent (0.0.798)",
    "check_texts.nika": "check: text and bytes built where a typed position asks for them (0.0.798)",
    "check_numbers2.nika": "check: two number types in one operation, array literals and collect by use (0.0.799)",
    "emit_state.nika": "emit: what the emitter looks at, what it works out first, and the places the walk writes to (0.0.800)",
    "emit_sums.nika": "emit: the error names the emitter can write, the generated error sums and the failure channel of a function (0.0.801)",
    "emit_types.nika": "emit: boxed members, types that carry a view, extern handles, field defaults and shared-handle arguments (0.0.801)",
    "emit_exprs.nika": "emit: code and changed arguments, the wrap that fits a slot, casts, slices and never-negative expressions (0.0.802)",
    "emit_misc.nika": "emit: method pauses and failures, pausing cycles, boxed bindings, shape walks, handle types and reserved names (0.0.802)",
    "check_grammar.nika": "check: the type a grammar pattern's result has, and the names a rule's pattern binds (0.0.803)",
    "emit_kinds.nika": "emit: where a statement stands, lifetimes, pointers, methods, refusals, the build and the two halves of the flow (0.0.807)",
    "emit_below.nika": "emit: grammar entries, text of both kinds, variants, paused scopes, whether a branch can fail, paths and written names (0.0.810)",
    "emit_keeps.nika": "emit: the keeps a function declares and hands, tethered types and the fields of a struct of views (0.0.810)",
    "emit_entry.nika": "emit: the program's own main, the main the runtime starts and the types that hold one handle per buffer (0.0.811)",
    "emit_function_body.nika": "emit: the body of a function, the `Ok` of a `throws` one, the keeps and the exit call of `main` (E10-3)",
    "emit_function.nika": "emit: a function's signature, its seeds, lifetimes and settle point (E10-4)",
    "emit_grammar.nika": "emit: the grammars, their copy over bytes, the options of a par_fold entry and each rule (E10-1)",
    "emit_item.nika": "emit: one item of a unit, its impl bridges, trait and extern declarations (E11-1)",
    "emit_pattern.nika": "emit: a grammar pattern in the backend's syntax, list, bytes and repeats (E11-2)",
    "emit_program.nika": "emit: a unit's text, preamble, shadow types, items, handle types and `fn main` (E11-3)",
    "emit_expr.nika": "emit: the expression family, `expr` and its wraps and the dispatch over every kind (E11-4a)",
    "emit_stmt.nika": "emit: statements and blocks, the settle point, the one-line block and the fast-hash map and what one statement writes (E11-4b)",
    "emit_tables.nika": "emit: which structs and enums hold a view into the input, and the view-holding fields of each struct that holds two or more (E11-5)",
    "emit_needs.nika": "emit: what a program's preamble has to say (`emit::Needs`), and the abort table of its lines (E12-1)",
    "emit_holes.nika": "emit: the holes of a literal as their readers read them, and the names a walk through them finds (E12-2)",
    "emit_contracts.nika": "emit: the emitter's state of one file against existing contracts - the check's facts, what is proved of them, the file's and the package's tables (M7)",
    "emit_fold.nika": "emit: a fold and a par_fold of a grammar pattern, step and merge (E10-2)",
    "emit_host.nika": "emit: the host trait the emitter's core asks of the Rust side, and the first moved methods: a cast's operand, a bare range, an index (0.0.816)",
    "emit_seeds.nika": "emit: the map-position seeds: the writer (`EmitSeedsPlace`, the written type's text), the `EmitSeedsTables` with its type queries, and the reader's decisions: the counting fixpoint, the barrier closure, the hands test, and the AST walks of the reader (#867, E12-3a; `analyse_with` stays Rust, behind `EmitSeedsHost`)",
    "emit_core_types.nika": "emit: how a type is written, the tethered wrapper, the pointer an extern parameter takes and the words that crossing threads decides (0.0.818)",
    "emit_core_below.nika": "emit: the small questions below the core: held `?.` receivers, resize fills, call options, what a catch guards, keeps, map keys, reflected reads (0.0.820)",
    "emit_core_leaves.nika": "emit: the leaves of the core: keys, postfix bases, operands, string literals, f-strings, call options, guards, grammar entries, html templates, blocks and ifs (0.0.822)",
    "emit_core_reads.nika": "emit: the reads of the core: held receivers and indices, comparisons against a length, receivers, field calls, index reads, overlap and select (0.0.824)",
    "emit_core_match.nika": "emit: the match of the core: patterns as written, the boxed parts they look inside, arm bodies, matches! for yes-or-no, match over a sum (0.0.825)",
    "check_send.nika": "check: what a task or a call nothing describes is handed (NK2501, NK2502, NK2503) (0.0.826)",
    "check_numbers5.nika": "check: the constant a name or sum comes to and the type a number must fit (0.0.826)",
    "check_binds.nika": "check: putting a name into scope, a tuple taken apart, the boundary a lambda or task crosses (0.0.826)",
    "check_arms.nika": "check: arms that meet at T? and a lambda that ends in text (0.0.826)",
    "check_notes.nika": "check: small refusals and warnings: NK2703, NK2402, NK2403, NK1118, lambda parameter (0.0.827)",
    "check_kinds.nika": "check: comptime bounds, a count beside its buffer, update blocks, a variant on a T? (0.0.827)",
    "check_arith.nika": "check: arithmetic on something that has none, a value of no known type (NK1191, NK1245) (0.0.827)",
    "check_simd.nika": "check: std::simd's vectors - lane types and counts, lane operators, a shuffle's constant indices (NK1296-NK1299, ADR-377)",
    "check_main.nika": "check: what main's parameters may be, the command line (NK1273, NK1274) (0.0.983)",
    "check_extern.nika": "check: what crosses to C: entry points, extern structs and enums (NK1237-NK1240, NK1145) (0.0.827)",
    "check_members.nika": "check: a member nothing writes down (NK1171) (0.0.827)",
    "check_core_pilot.nika": "check: the pilot of the core: grammar_call, NK1162, instantiations, NK1131 (U-c0) (0.0.828)",
    "emit_core_args.nika": "emit: the arguments and the call of the core: args, called (0.0.827)",
    "emit_core_calls.nika": "emit: the calls of the core: call, call_inner, method_call, the MethodCall arm (0.0.830)",
    "emit_core_places.nika": "emit: the places of the core: SafeMethod, Field, SafeField, Index, Cast, StructLit, With, Tuple, ListLit (0.0.831)",
    "check_visit.nika": "check: the walk outside the blocks, with the hole of a literal left to the host (0.0.X) (0.0.831)",
    "check_walks.nika": "check: the branches of an overlap, a guard inside a box, what a claim reaches (NK2104, NK1194) (0.0.X) (0.0.831)",
    "check_task_pauses.nika": "check: what a task keeps across a pause (NK2501) (0.0.X) (0.0.831)",
    "check_name_in_text.nika": "check: a file's name in an f-string used as text (NK1201) (0.0.X) (0.0.833)",
    "check_may_fail.nika": "check: a written call to something that can fail (NK2605, NK2402) (0.0.X) (0.0.833)",
    "check_references.nika": "check: who writes the reference at a call (NK1137), a lent coalesce, a name given back (0.0.X) (0.0.833)",
    "check_expect.nika": "check: expect, expect_kept (0.0.834)",
    "emit_core_flow.nika": "emit: the flow of the core: Closure, Binary, Coalesce, TryCatch, Try, Return, Break, Throw, Spawn (0.0.835)",
    "emit_build.nika": "emit: the build switch reentrancy-check, the target triples Rust knows (E12-4a) (0.0.X)",
    "check_compare.nika": "check: whether a type compares, NK1188 NK1164 NK1247 NK1249 NK2204 NK2605, lent parts (0.0.894)",
    "check_overflow.nika": "check: an operation on constants that overflows, the wrap a slot takes, unsigned slots, moved refusals (0.0.900)",
    "tail_calls.nika": "check: which self calls at a function's end start its body again (#4761)",
    "emit_tail_calls.nika": "emit: a self call at a function's end written as a loop (#4761)",
    "tail_holes.nika": "check: which self calls inside the value handed back fill a hole (ADR-tail-calls-v1 D2)",
    "emit_tail_holes.nika": "emit: a self call inside the value handed back written as a loop (ADR-tail-calls-v1 D2)",
    "tail_adds.nika": "check: which self calls something is added to, or that are multiplied (ADR-tail-calls-v1 D5)",
    "emit_tail_adds.nika": "emit: a recursion that adds to its own result written as a loop (ADR-tail-calls-v1 D5)",
    "check_arguments.nika": "check: the count and the types of what a call passes (C-5h, arguments) (0.0.905)",
    "check_copies.nika": "check: which declared types derive Copy, what the types beside are made of (0.0.900)",
    "check_collect.nika": "check: the program's structs, enums and bounds collected before the walk (0.0.900)",
    "check_arm_leaves.nika": "check: the leaves of a choice, arms asked one by one, map keys, handing over (0.0.901)",
    "check_core_leaves.nika": "check: the leaves of the core: NK1131 fields, kept lambdas, literals by use, holes, lambdas, returns, assert (U-c1) (0.0.907)",
    "check_core_comptime.nika": "check: a comptime wherever it stands, and a dsl block over a grammar (U-c2) (0.0.910)",
    "check_core_args.nika": "check: a call's arguments, access_all and update_all, list literals, called fields (U-c3) (0.0.912)",
    "check_core_call.nika": "check: a free call, tuples and list literals (U-c4) (0.0.916)",
    "check_core_call_on.nika": "check: a method call on a known receiver, and `?.` (U-c5) (0.0.922)",
    "check_core_method.nika": "check: a method call, `x.m(…)` and `x?.m(…)` (U-c6) (0.0.924)",
    "check_core_stmt.nika": "check: a statement and a block (U-c7) (0.0.927)",
    "check_core_places.nika": "check: fields, struct literals, `with`, an index, a cast and a range (U-c9) (0.0.930)",
    "check_core_flow.nika": "check: `match`, `if`, `select`, `overlap`, `catch` and `unsafe` (U-c8) (0.0.943)",
    "check_core_ops.nika": "check: `a op b`, `??`, the lambda and `spawn` (U-c10) (0.0.948)",
    "check_core_expr.nika": "check: the hub `expr`, the dispatcher and the remaining arms (U-c11) (0.0.954)",
    "check_narrow.nika": "check: what a test proves not `null` (ADR-382, U-d0) (0.0.959)",
    "check_crossings.nika": "check: what the core crossed back into Rust for (U-d1) (0.0.968)",
    "check_attributes.nika": "check: attributes, their marks and arguments (U-d2)",
    "check_function.nika": "check: shape walks and comparisons collected before the bodies (U-d4)",
    "check_program.nika": "check: the program walk, shape-walk instantiations and unrolled turns (U-d5)",
    "check_walked.nika": "check: the walk's settling and the unrolling report (U-d6)",
    "check_claims.nika": "check: claims refused, unproved and assumed in `std` (C7-r1)",
    "check_glue.nika": "check: what `check/mod.rs` decided itself, a `'…'` as rustc reads it and the dump name of an accepted program (M17)",
    "check_defaults.nika": "check: defaults, attribute arguments, item constants and folds (U-d3)",
    "fold_bound.nika": "fold bound: the fewest bytes a rule takes, the most steps a fold takes, the merge and the counters' invariant (ADR-367)",
    "fmt.nika": "fmt: the printer of `nikaia fmt`, over the tokens with the comments the parser records (ADR-337, #101)",
    "view_changes.nika": "view_changes: a change in place under a view still used (NK2305) and the give-ups - a new value as a binding of its own, or into the frame's keep (0.0.1260)",
    "given_up.nika": "view_changes: the buffers given a new value in a nested block while a view only the checker knows is still used, put into the keep plans (#5725)",
    "panics.nika": "ledger: whether a function can panic (ADR-async-v7 D35) (0.0.1356)",
    "migrate_print_throws.nika": "migrate: print-throws writes throws on every function that prints and its callers (ADR-392) (0.0.1357)",
    "spread.nika": "a tuple spread in a call: the call written out with the widths the checker found, its value bound once (0.0.1828)",
    "written_choice.nika": "a choice between lambdas a callee only runs, written as the one lambda it is",
    "check_spread.nika": "check: how wide the tuple of a spread is, and NK1355 for a spread that has none or stands beside another (0.0.1828)",
    "check_reflect_fn.nika": "check: a function handed to `[F: Fn]`, the copy made per function and what it knows of its parameters and result (0.0.1832)",
}


def code_lines(path):
    count = 0
    block = False
    for line in path.read_text(encoding="utf-8").splitlines():
        stripped = line.strip()
        if block:
            if "*/" in stripped:
                block = False
            continue
        if not stripped or stripped.startswith("//"):
            continue
        if stripped.startswith("/*"):
            block = "*/" not in stripped
            continue
        count += 1
    return count


def generated(path):
    """What `lower-std` writes into `crates/nikaia/src` from its `.nika`
    (ADR-294 D23): counted in neither language."""
    return path == RUST / "lowered.rs" or (RUST / "lowered") in path.parents


def measure():
    rust = sum(code_lines(p) for p in sorted(RUST.rglob("*.rs")) if not generated(p))
    nika = {name: code_lines(source(name)) for name in COMPILER_NIKA}
    # The Nikaia moved within `crates/nikaia` (ADR-294 D23), named with its
    # crate: a file there may have the name of one of the compiler's.
    for p in sorted(RUST.rglob("*.nika")):
        nika[f"crates/nikaia: {p.relative_to(RUST)}"] = code_lines(p)
    total = rust + sum(nika.values())
    share = 100.0 * sum(nika.values()) / total if total else 0.0
    return rust, nika, share


def share_text():
    return f"{measure()[2]:.1f} %"


def main():
    rust, nika, share = measure()
    if "--share" in sys.argv[1:]:
        print(f"{share:.1f} %")
        return
    print(f"{'Rust, crates/nikaia/src':<44} {rust:>7}")
    for name, lines in nika.items():
        what = COMPILER_NIKA.get(name, "crates/nikaia (ADR-294 D23)")
        print(f"{'Nikaia, ' + name:<44} {lines:>7}   {what}")
    print(f"{'Nikaia in all':<44} {sum(nika.values()):>7}   {share:.1f} % of the toolchain")


if __name__ == "__main__":
    main()
