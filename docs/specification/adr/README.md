# Architecture Decision Records

A record here states one decision **as it stands today**: the rule, the
reasoning that makes it the answer, and the number that decided it where a
number did. It is not a diary. It carries no account of how the decision was
reached, no version that built it and no progress report.

**A topic has one record, and a change makes its next version**
([ADR-decision-records-v2](adr-decision-records-v2.md)). The record is named
`ADR-<topic>-v<n>`. When a decision of the topic is added, changed or withdrawn,
the next version states all the topic's decisions in their current form, the
previous version moves to [`docs/history/adr/`](../../history/adr/), and every
live citation moves with it; nothing live cites an archived record
(`scripts/check-adr-refs.nika` refuses it). A decision that stays keeps its `Dn`.
Only wording, typos, dead links and the **Built** column are changed in place.
The live record is the one to read and the one to cite; a version cited in an
old commit message is still read, in the history.

The records of the earlier schemes (`ADR-338`, `ADR-regex-1`) keep their
names until something changes them; a change to one of them consolidates its
topic into a `-v` record (D4). Until then such a record may still carry
*Changed by ADR-MMM Dn* notes from before.

**Finding the history.** The archive's
[README](../../history/adr/README.md) maps every archived decision to the live
decision that now holds it. What changed in a live record, and when, is its
`git log`; what changed in the compiler is [`CHANGELOG.md`](../../../CHANGELOG.md);
what was tried and measured on the way is in the [notes](../..).

## What goes where

| | holds | does not hold |
| :--- | :--- | :--- |
| the [specification](..) | what the language *is*: the rule, the syntax, the guarantee | why that rule won, what the alternatives were, what anything cost |
| **an ADR** (here) | one current decision, the reasoning that settles it, and the number that decided it | how it was reached, whether or when it was built |
| the [notes](../..) and `CHANGELOG.md` | what was tried and measured, how, and what changed when | anything normative |
| [`docs/history/adr/`](../../history/adr/) | records replaced by a consolidating record, kept for the route to a decision | anything normative; no live file cites them |

A measurement belongs in an ADR only as *the number that decided it*, with the
method in the notes. A spec section states the rule; a reader who only wants to
write Nikaia never has to open a record. The full rule is
[`docs/README.md`](../../README.md) §2.

## Writing a record

Start from [`TEMPLATE.md`](TEMPLATE.md): one question, how other languages and
tools answer it, every option weighed against the four weights of
[ADR-258](adr-258.md), the decision as numbered rules, and what it costs. The
header is **Status**, **Date**, **Answers** and **Supersedes / Related**; it has
no `Built:` line and no target version. The template also lists what does not
belong in a record: progress, the route to the decision, the state of other
lists.

A change to a decision makes the next version of its topic's record, as above.
The partial changes from before that scheme are listed under
[What supersedes what](#what-supersedes-what).

## The index

**Status** is *Accepted* or *Open* (nothing decided yet). **Built** says
whether the compiler does what the record decides: `yes`, `no`, or
`partly: <what is missing>`. An ADR is a decision, and a decision is not an
implementation.

### Compiler and toolchain architecture

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [proof-kani-v1](adr-proof-kani-v1.md) | A second check of the prover: in a Kani mode of its own (byte-identical output without it) the emitter writes the prover's loop invariants, callers' facts and frames as Kani contracts on the unchanged `for` loops, as obligations, never assumptions; loops Kani's contracts do not cover are unwound and reported; a run on `main` builds the suite with debug assertions on and runs Kani over the tests' crates; a failure is a prover defect | Accepted | no |
| [registry-1](adr-registry-1.md) | Nikaia packages leave crates.io for a registry of their own: a Git index whose versions arrive by pull request (metadata only, checked by `nikaia registry check` building the pinned commit); a canonical `nkpkg` archive hashed with SHA-256; ownership proved by the commit and kept by a signing key in the index; the newest compatible version solved with ADR-270's logic package, semver checked from API and ledger, a cooling period; mirrors are a file layout anyone hosts; two versions of a package side by side where no public edge joins them; replaces ADR-286 D23-D27 if accepted | Open | no |
| [decision-records-v2](adr-decision-records-v2.md) | A topic has one live record, `ADR-<topic>-v<n>` (one to three lowercase words, general first; `n` its version); a change in substance makes the next version, the previous goes to the history, a decision that stays keeps its `Dn`; earlier records are consolidated when changed; names are claimed under Reserved numbers; `check-adr-refs.nika` refuses two live versions of a topic | Accepted | partly: the rename tool and the move of `check-adr-refs` to Nikaia (#904) |
| [355](adr-355.md) | List patterns `[]`, `[x]`, `[a, .., z]`, `[h, ..rest]` (the rest a view `ref Array[T]`); `..` in a tuple or variant is the remaining values; one `..` per pattern (`NK1258`); a list `match` needs `else` | Accepted | yes |
| [352](adr-352.md) | `null` is a pattern in a `match` over a `T?`: the other arms match the `T` (a bare name binds it, a literal compares with it); an unguarded `null` arm and a catch-all make it complete; `null` over a value that is never `null` is `NK1256` | Accepted | yes |
| [382](adr-382.md) | A test that proves a local, a parameter or a path of fields from one (`p.name`, `self.cache`) is not `null` makes it a `T` where the proof holds: the rest of an `&&`, the right of `||` over `x == null`, the branch, a `while` body, the rest of a block after an early exit; a write to the name, or an assignment or `mut` hand-over of the path or a prefix, takes it back (`NK1102` names it); not a path: `v[i].f`, `f().x`; an enum's value is bound by `match` only | Accepted | built |
| [349](adr-349.md) | `E::V(..)` matches a variant whatever values it carries, as `..` is the rest of a struct's fields; refused on a variant without values and wherever it is not alone in the brackets (`NK1255`); a positional rest is decided by ADR-355 D3 | Accepted | yes |
| [348](adr-348.md) | What `main` still holds at its end is freed by default; `optimization = "skip-free-at-exit:on"` leaves its memory to the operating system, while every value still dies and every cleanup runs; no `Drop` in `std` has an effect outside the process. | Accepted | yes |
| [347](adr-347.md) | An enum with exactly one variant is written by its type's name, `Exit(c)` for `Exit::Code(c)`, at the value and in a pattern; a bare name in a pattern still binds; the short form of an enum with several variants is `NK1252` |
| [346](adr-346.md) | Every task error has a receiver: an unbound `spawn` is detached; a bound `TaskHandle` must be taken by `join`, `join(within:)`, `detach` or `cancel`, or handed on (`NK2109`); `join` throws the body's errors; `join(within:)` cancels on time-out and throws `task::TimedOut`; a detached task's error is logged, a fatal one sets the exit status at `main`'s end; supervisors do not restart a fatal error; `task::scope` hands errors on as `overlap`. | Accepted | in part (#605) |
| [345](adr-345.md) | A type is fatal where `impl Fatal for T` says so; a `catch` takes a fatal error only in a `match` arm naming its type, and otherwise it passes on (`throws`, `NK2605`); `process::exit(code)` throws the fatal `process::Exit(code)`, which ends `main` with the code on ADR-343 D1's ordered path; in a task it ends the task; `NK2607` and the ledger's `exits` are retired. | Accepted | yes, but a task's failure reaching its joiner is a lowering defect (#605) |
| [yaml-1](adr-yaml-1.md) | The official package `yaml` is `packages/yaml/` with its own version; a grammar over `ref Bytes` builds a tree whose strings are views of the input and whose nodes carry spans; YAML 1.2 core schema (`yes` is a string), a duplicate key an error, `<<` merged only on request; events are a walk of the tree in the yaml-test-suite's vocabulary; limits (depth, alias expansion, size) on by default; tests its own, then the suite vendored byte for byte with a pass list; the serde_yaml facade waits on #978, `stream` on #978 and the lowering of winnow-grammar's `#[stream]` | Accepted | no |
| [344](adr-344.md) | Official packages live in `packages/<name>/` with their own version; `json::read[T]` reads into the caller's struct with a decoder generated at build time, matched by ADR-database-v1 D16-D18 (`NK1250`); a JSON Schema is a build-time input `T` is checked against (`NK1251`); `json::Value` for text of unknown shape; `json::write[T]` writes. | Accepted | no |
| [343](adr-343.md) | `process::exit(code)` ends `main` now with that code on the path a normal end of `main` takes: cleanups run, unjoined tasks run out under `cleanup-deadline`; a code outside `0..=255` panics, a constant one is refused; code that may end the program (a ledger column, derived over calls) is refused in a task (`NK2607`). | Accepted | partly: D1-D4 (#603), a callback's function type carries no `exits` yet |
| [chain-loop-v1](adr-chain-loop-v1.md) | A chain is one loop the compiler writes: a list's `map` whose result goes straight into the next step runs element by element with it, with no list between; a chain over a sequence is lowered as the loop a person would write, with no step library (a producer's own consumer first, two levels over buffers, producers as cursors, measured against what it replaces); a chain kept as a value is a state type the compiler writes, two chains joined by `if` an enum of their states; where a chain's lambdas touch nothing, the order they run in and which panic stops it are not fixed, an overflow may stop it after its last element, and a filter's conditions may be read without a branch; what can be slower than today's code is measured first. | Accepted | partly: D1 (#595); D6 and D7 not yet (#2899) |
| [traits-order-v1](adr-traits-order-v1.md) | `Eq` and `Ord` are traits of the language, always in scope; a bound on them gives the body the operators, and `a < b` on an unbounded `T` is `NK1248`; a bound is answered by an `impl` or, for the language's own types and declared types' equality, by the walk; a program writes `impl Eq`/`impl Ord` for the types it declares (`NK1249` otherwise); an ordered map's key is `Ord`; `Ordering` has Rust's `then`, `then_with`, `reverse` and `is_eq`…`is_ge`, lowered to `std::cmp::Ordering`'s methods | Accepted | partly: D7-D9 (#1873) |
| [340](adr-340.md) | Every `Expr` node carries a `u32` id, given right after the parse (ADR-383), unique within a parsed file; a clone keeps its id, a node the compiler builds takes a new one; two trees that differ only in ids are equal; the id replaces the address keys, the ordinals and `at` as a key, so the code that keys on an expression can be written in Nikaia. | Accepted | no |
| [383](adr-383.md) | The grammar gives no ids: a numbering pass over the finished tree, right after the parse and before ADR-347's rewrite, gives every parsed node its id, dense and in input order, the same on any number of cores; a node carries its span until then and the pass writes the span table; one walk per file and per hole | Accepted | yes |
| [384](adr-384.md) | `Entry::or_default` and `Seq::cloned` (`iter().cloned()`) are in `std`: the Rust calls the C1a move needs, `NK1171` today | Accepted | no (#1082) |
| [prover-walk-v1](adr-prover-walk-v1.md) | The walk keeps the linear facts that hold at each point of a body (lets, assignments, conditions by polarity, lengths, in the order the lowering runs) and asks the solver with at most 48 facts, those connected to the goal; a field path and an element are names of the walk while nothing can change them; a shift's count is a goal; `x % n`, a product's interval and a counted `push` loop are bounds; a length is below 2^60 where elements take space and at most 2^63 - 1 always; a `std` sequence's ledger entry may state its count (`ensures_count`) | Accepted | partly: D2, D11 and D12 not built (#383); D13 and D14 not built (#1053) |
| [386](adr-386.md) | `drain()` is on every map and set (`BTreeMap`, `HashSet`, `BTreeSet`) as on `Vec` and `HashMap`: the receiver is taken, a `for` binds owned elements, the sorted ones in key order | Accepted | no (#1130) |
| [387](adr-387.md) | A view of a type that copies is copied wherever the value is wanted (a typed `let`, an argument, a `return`, a field, a `push`), not only at a call by a name (ADR-233 D4); a view of a type that does not copy is still refused | Accepted | no (#1107) |
| [389](adr-389.md) | `immutable` binds a value nothing reachable from it ever changes (a `SharedMut`, `Locked` or channel end in its reach is refused, `NK1331`); a task reads it without a copy or a count; at item level it is evaluated once, on first access, thread-safe, and its initializer may not throw | Accepted | no |
| [390](adr-390.md) | A subtraction's `-` is on the line of what it subtracts from: a `-` at the start of a line begins what is written there (a negative number, a negation), the rule ADR-135 D3 and ADR-317 made for `[` and `(`. | Accepted | yes |
| [prover-found-facts-v1](adr-prover-found-facts-v1.md) | The compiler finds what a program's data holds and what its functions need and change, never written and never published: a bound on every value a list holds (a `let`, a field, a parameter, a map, a list of lists, a returned list), its end a constant, a length or a linear term of one length (D15); lists as long as each other or a fixed multiple; a call's result against its arguments, and a length a callee changes against itself before the call (D16); a private function's preconditions from all its callers, and every function's frame from its body; the proofs kept in `nikaia.proofs` | Accepted | partly: facts across calls (D4); D11-D14 not built; D15 not built (#1790); D16 not built (#1929) |
| [392](adr-392.md) | Writing output can fail and says so: `println`, `print`, `eprintln` and `eprint` throw `io::IoError` and never panic; a function that prints says `throws` or catches; `nikaia migrate print-throws` moves the programs | Accepted | no |
| [393](adr-393.md) | A package becomes a Rust library: `artifact = "rust-library"` writes the lib crate `nikaia_<name>` over `nikaia-std`; `[features]` name roots (a module or a `pub` item), the compiler derives the `#[cfg]`, implications and optional dependencies; features only add, act on a rust-library and `nikaia bind`, and each builds alone and with all (`NK1344`-`NK1347`); `[rust-library] root`/`native` splice hand-written Rust in as the crate root, the lowered items under `native` (`NK1348`) |
| [394](adr-394.md) | Where a program is `unsafe` is listed: a ledger column per function, `--unsafe` over the program and every dependency, and `unsafe-sites = "none"` to refuse it in a package | Accepted | no |
| [prover-refusals-v1](adr-prover-refusals-v1.md) | A check nobody writes that the compiler shows fails for a value the program reaches is an error (`NK1207`), a divisor shown zero too, and a divisor's check is never dropped; a package may refuse every unproved index, overflow and division (`unproved-checks = "error"`); an index, a divisor or an overflow that outside data reaches is proved or refused (`NK1302`, `NK1303`), the way out a guard where the data arrives, and a `pub` function states what its body needs | Accepted | partly: D1 built for an index, a divisor and an overflow of `+ - *` (#1476), not for a compound assignment's overflow (`x += k`); D2-D4 yes; D6-D13 not built (#1572) |
| [397](adr-397.md) | The environment is the operator's (`env::var`, `env::vars` trusted, no marker at the call), except the names a CGI host fills (`HTTP_*`, RFC 3875's meta-variables), which are untrusted; a privileged start (setuid, capabilities) ends before `main` unless `[build] environment = "untrusted"` makes the whole environment untrusted; limits: a job runner's variables, `sudo` `env_keep`, argument parsing (#1939) | Accepted | no |
| [398](adr-398.md) | Untrusted text that reaches the log (`eprint`, `eprintln`, `panic`, `assert`, an uncaught error) is escaped: control characters, line separators, bidirectional controls and the backslash, in string-literal form; per value by provenance, never refused; `text::escape_control` for a log the program writes itself | Accepted | no |
| [399](adr-399.md) | Every word of the command line is untrusted (`cli::args`, `main`'s parameters), as standard input, files and the environment are: an `assert` about a `cli::args()` value is `NK1202`, `main`'s preconditions stay checked where the words arrive; its maps get the keyed hash, the log escapes it; `trusted: true` at the source | Accepted | no |
| [400](adr-400.md) | A test sees whether an operation allocated through `std::mem`: `mem::allocations()` counts the calling thread's allocations, `mem::usage()` gives its bytes in use, both read before and after; no address of a value is readable | Accepted | no |
| [401](adr-401.md) | A program names the thread it runs on with `std::thread::id() -> thread::Id`: an opaque id with `==` and hash, no arithmetic or number; inside a counter taken on first use, never reused, not the OS id or an address; a thread, not a task; `std::thread` holds nothing else | Accepted | no |
| [402](adr-402.md) | A `time::Duration` has `saturating_add`, `saturating_sub`, `saturating_mul(int)` (below zero is no time, past the longest stays there), `min` and `max`, as the integers do; `n.nanos()` is the sixth constructor; plain `+ - *` stay checked | Accepted | no |
| [403](adr-403.md) | A program in a package's `tests/` sees the package's private names by the same paths as its public ones, as a `test` block does; nothing else does, and a test reaching a name publishes nothing; std's Nikaia packages (`runtime`, `compiler`) have such a `tests/`, run by `nikaia test` and the suite | Accepted | no |
| [raw-sinks-1](adr-raw-sinks-1.md) | Data from outside the program at a raw sink (`db::raw`, `html::Raw`, a path under `fs::Root::Anywhere`) is proved from its type or a guard, or the manifest's `[allow]` admits it, else `NK1308`; every boundary escapes by default; a dependency's exception builds only where the application allows it for that package (`NK1309`); `raw-sinks = "warn"` checks at run time; `std` runs no shell, `process::shell` is `NK1314` (D9); an outside program at `process::run` is refused, `NK1308`, unless `untrusted-program` allows it (D10); the root of `Dir` is a part (D11), `fs::scratch()` replaces `mktemp` (D12), a `read_dir` name is opened under its directory (D13), `path::is_component`/`path::is_below` prove a name (D14), the key is per operation and names its sources, `untrusted-paths-read = ["args"]` (D15), proof in place of `trusted:` (D16) | Accepted | no |
| [338](adr-338.md) | `std` is the core the language stands on; JSON, TOML, CSV, HTML, HTTP/1.1's text half and the database protocol are official packages (`nikaia_json` …), versioned on their own, shipped with the toolchain, listed in `std` and taken in by their first `use`. | Accepted | no |
| [337](adr-337.md) | `nikaia fmt` writes one style with no options (a tab per level and nothing aligned, `{` at the line's end, width 100, trailing `,` where broken), keeps every comment where it was, leaves a `dsl` body as written, never changes what a file lowers to, and `--check` reports for CI. | Accepted | no |
| [336](adr-336.md) | How the compiler is offered, by the specification's version: before 0.1 `cargo install --git` from the repository, with Cargo's checkout as the sysroot; from 0.1 crates.io, every crate the project publishes under ADR-286 D23's `nikaia_` prefix with no exception (`nikaia-std` is `nikaia_nikaia_std`); from 0.2 a GitHub release per version with the release-built binary, its sysroot and SHA-256, and one container image to compile or run a `.nika` file at once, on GitHub's registry and Docker Hub; the VS Code extension before the system packages; a `.deb` from 1.0. A release carries the specification's version. The sysroot lookup outside a checkout is found by trying it. | Accepted | no |
| [314](adr-314.md) | **What a grammar matched and what a callee promises are facts of the walk**. 1BRC's `TENTHS` kept every overflow check: the walk did not enter grammar actions and read nothing across a call (`std` publishes no `ensures`). Others: none derives facts from a text grammar (EverParse, Vest check predicates the author writes); SPARK reads an expression function's body as its postcondition. Measured: 1BRC 4.8 instructions a row (1.0 %) on its old action; in the corpus these facts unblock few of 106 unproved sites, lengths (~25), lists of lists (~28) and fields (~12) many more. Decided, B: D1 actions walked with what each binding matched (length, class, and a `dec[T]` over `n` digits below `10^n`); D2 a `char`'s code is a number; D3 a callee's `ensures` is a fact, and a `sync` function that is one `return e` publishes `result == e`; D4 only at `aggressive` and certified; D5 the criterion. A short loop's turns left open | Accepted | **no** |
| [359](adr-359.md) | Inside its package, a claim that reads a call's result and is left open is asked once more with what the callee's body returns (`inferred` in the ledger, an observation); a call with known arguments a claim needs is compiled and run as a `comptime` (ADR-321), not interpreted; a `/` or `%` by a positive constant or a pinned divisor is a term, a `comptime` binding is its value; across a package read from a path, a hint (`NK1263`) names the `assert` that would promise the result; a new refutation is fixed, `refuted-claims = "warn"` is for an emergency | Accepted | no |
| [prover-checks-v1](adr-prover-checks-v1.md) | An index or overflow check that a proof shows unneeded is not emitted, and no setting drops a check that is not proved; how hard the compiler proves (`proving`) and whether it drops what it proved (`remove-bounds-checks`, `remove-overflow-checks`) are two settings, both `on` by default, `std` and the toolchain included; a dropped index lowers to `proven::read`/`write`, a dropped operation to `proven::add`/`sub`/`mul`; every level gives the same output and the same stop | Accepted | partly: a compound assignment's index (D5); D9 not built (#390) |
| [305](adr-305.md) | The language below is Rust 1.88 or newer at Edition 2024, one floor for the compiler, `std`, the `unsafe` crates and the emitted code, checked by a CI job of its own. | Accepted | yes |
| [rust-boundary-1](adr-rust-boundary-1.md) | The boundary to Rust: a Rust crate is described before it is called (`nikaia describe` drafts, the description is committed and reviewed like code, the describer is a Nikaia module), a package splices its own `[rust-library]`, and its Nikaia code (test blocks included) calls its own `pub(crate)` Rust with a plain call, described in `contracts/crate.contracts` with `pub = false` | Accepted | partly: the rustdoc-JSON reader, a version dependency's sources, `cargo metadata`, the rest of the command in Nikaia; D24-D28 not yet |
| [platform-layer-v1](adr-platform-layer-v1.md) | What Nikaia cannot do itself is a platform primitive: declared in `std.contracts`, which is all the prover reads; one platform call and its error mapping, no decision; every backend implements the whole list; a name keeps its root; the host hands values through; each primitive is listed for #557 / #125; the first are `fs::copy_between`, `NIKAIA_TARGET_DIR` and the host's roots for ADR-raw-sinks-1 D17 | Accepted | no |
| [294](adr-294.md) | Stage 1 is reached a module at a time, leaves first; the syntax tree and the checker's types move whole, and the toolchain's Nikaia is one package. | Accepted | partly: a unit's own `copies` in its ledger, Stage 1, Stage 2 |
| [270](adr-270.md) | The prover's solver is a frontend, a logic and a CDCL(T) solver written in Nikaia, with one small checked proof format, and a build uses the committed `nikaia.proofs`. Its logic layer is a package any package may ask, also while it is built, answered by the reference solver under a counted budget (D24-D26). | Accepted | partly: the solver in Nikaia (the reference solver is Rust), the proof file, the CDCL(T) engine |
| [269](adr-269.md) | An `assert` is a contract, proved where the compiler can, checked where it cannot and published across packages, and a test is a `test` block. A test program is `tests/NAME.nika` with `NAME.stdout` and `NAME.stderr` beside it, a refusal included, blessed like the rest (D22). | Accepted | partly: the ledger's `inferred` column |
| [cli-v1](adr-cli-v1.md) | `main`'s parameters are the command line: subject parameters positional and required (a `T?` one may be left out at the end), options `--name value` with their defaults; its preconditions, carried back as any function's are, are checked where the words arrive, and a breach or a wrong word ends the program with exit status 2; `--help` is generated from `///`, types, defaults and preconditions (`NK1273`, `NK1274`); a struct option is flattened into its fields; `Command[f, g]` as `main`'s subject picks a function by the first word, run as `command.run(..command.args; ..command.options)`; a name `main` declares is `main`'s and is handed to the command by name (`NK1356`-`NK1358`) | Accepted | partly: D1-D7; D8-D12 not yet |
| [call-spread-v1](adr-call-spread-v1.md) | A call spreads a tuple into its subjects (`f(..t)`) and a struct into its options (`f(x; ..s)`); a name written beside the spread wins; the call is checked as written out (`NK1355`) | Accepted | no |
| [361](adr-361.md) | A loop is a problem in Horn clauses in the logic layer; a claim it stands before, left open, is asked through it; nobody has to write an invariant, an `assert` may be one by the flow; every invariant is checked with three certificates and kept in `nikaia.proofs` with its origin; a portfolio that grows finds them (closed forms, intervals and octagons, k-induction, guess and check, PDR when the others are exhausted); proposers named in `[prove]`, an LLM among them, are run only by `nikaia prove --propose` and only checked; the compiler's own index and overflow checks are asked through a loop under `prove-through-loops:on` (D10) | Accepted | no |
| [362](adr-362.md) | `[v; n]` is a list literal of `n` copies of a value that copies, typed by its use (a `Vec`, or an `Array[T, N]` with `n` equal to `N`); a value that does not copy is refused, the help writes the `.clone()`; a list literal of one range, `[0..181]`, is warned | Accepted | no |
| [363](adr-363.md) | The toolchain's own Nikaia package (`src/compiler`, formerly `src/tools`) is lowered at `user_parallelism = yes`, so the compiler may use `par_iter` and `task::scope`; `std`'s modules still lower the same at both settings; later the toolchain gets a crate of its own | Accepted | no |
| [364](adr-364.md) | A tuple may be nullable: `(A, B)?` is written as any `T?` is, `?.0` reaches a part, a fallback is a tuple; `NK1254` retired | Accepted | no |
| [365](adr-365.md) | Standard input and every file read while the program runs are untrusted unless marked `trusted: true`; only the project's own assets (`asset("…")`) are trusted without a marker | Accepted | no |
| [367](adr-367.md) | A fold over a grammar's input takes no more steps than the input has room for; a counter that grows by a fixed amount a step is proved from that, a sum is checked once before the fold; only where the input's length is known, never over a stream | Accepted | no |
| [368](adr-368.md) | A program can measure time and what another program used: `time::now()` and `Instant`, `Duration::in_nanos`, and `process::run`'s `elapsed`, `user_time`, `system_time`, `max_rss_kib` for that one child | Accepted | no |
| [369](adr-369.md) | A type's invariant: an `assert` after a struct's fields, proved or checked at every construction, at the end of every method that changes the value and after every outside write, and a fact wherever the value is read; where none is written, the compiler may find one over private fields and use it as a fact only | Accepted | no |
| [370](adr-370.md) | `@inline`, `@inline(always)` and `@inline(never)` on a function or method, a hint that never changes meaning and makes a `pub fn` inlinable across packages; the compiler adds the hint itself only where it knows better than the backend, case by measured case (ADR-grammar-lowering-v1 D4 first) | Accepted | no |
| [371](adr-371.md) | Portable vector lanes, `crc32c` and a prefetch hint are `std`'s, with a meaning on every target; an instruction of one architecture is a safe function of its backend module (`std::backend::x86::pext`), callable only in a build for a CPU level that has it; assembly stays the last way out; the API is decided by a record of its own | Accepted | no |
| [372](adr-372.md) | Parallel folding without a grammar: `task::cores()` (the user pool's size, `1` at `user_parallelism = no`), `Par::fold(init, step, merge)` with nothing shared, `b.par_pieces(sep)`; pieces are claimed while the work runs, for `par_fold` too; order is kept unless `order: par::Order::Any` gives it up for one accumulator per worker; `workers:` and `piece:` tune and change no result | Accepted | no |
| [373](adr-373.md) | A `Bytes` carries what owns its memory - its own allocation, a `Vec[u8]` handed over with `Bytes(v)` (no copy), or a mapping, so a `Mapped` is a `Bytes` read or kept; a `ref Bytes` that is only read takes any run of bytes, as a slice | Accepted | no |
| [374](adr-374.md) | A position in a text is a `text::Pos`, a boundary in one text the compiler tracks as it tracks a view's sources; `find` gives a `text::Match` (`start`, `end`); a text is cut by `before`, `after`, `between`, never with `[…]`; a position moves only in a named unit (`forward(scalars: n)`), is kept in a `text::Cursor`, not a field; replaces ADR-320 D5 | Accepted | no |
| [375](adr-375.md) | A `Bytes` searches for a set of bytes at the width the build makes best, never one the program names: `bytes::ByteSet` of any bytes, built once, refused where proved empty; `find` the first, `find_all` a `Seq` of every position, `split` the pieces; a consumer right after a `std` sequence is the one the ledger names (`find_all(set).count()` counts per block); each position `find_all` yields is a fact, `from <= s < b.len()` (D5) | Accepted | no |
| [376](adr-376.md) | `unsafe { assume(claim) }`: a claim the program vouches for is a fact from where it stands; checked in a build that drops no checks, believed (undefined behaviour if false) in one that does; never in `std`; listed by `--asserts` | Accepted | yes |
| [377](adr-377.md) | Vectors a program holds: `simd::Lanes[T]` at the build's width, `simd::Fixed[T, N]` at a fixed one; lane arithmetic names wrap or saturation; a mask is read as positions (provisional) |
| [378](adr-378.md) | The emitted code is `unsafe` only where a switch or the program says so: with every `remove-*` off only the program's own `unsafe`; each check a switch drops a call into `nikaia_std::proven`, asserted in a debug build | Accepted | yes |
| [379](adr-379.md) | An unconditional write is emitted before the `if`s directly in front of it where no program can tell: neither side touches the other's places, calls out, pauses or can stop the program, and the `if`s do not leave; in every build | Accepted | yes |
| [380](adr-380.md) | An `assert` the compiler does not prove refuses the program (`NK1300`), the message saying not proved is not false; `unproved-claims = "warn"` builds it, the claim checked where it is reached | Accepted | yes |
| [381](adr-381.md) | A pure `bool` call in a claim is a named property: a name of the prover, known after its `assert`, from a precondition, a postcondition or a type's rule; carried to callers and published; its body is not read, so a proof removes only its own check |
| [243](adr-243.md) | `std::process::run` starts a program and waits for it on a thread of its own, and a non-zero exit is an answer, not a failure. The child's environment is the caller's, changed by `env_clear`, `env_remove`, `env` in that order, names compared as the platform does; `program` is found on the caller's `PATH`; every entry is checked before the start; `env_clear` is not a sandbox (D5-D9). | Accepted | yes |
| [258](adr-258.md) | A design question is weighed by four weights: the special case pays, the compiler works for the developer, the common case costs nothing, and the language is consistent with itself. | Accepted | yes |
| [001](adr-001.md) | The toolchain is stable Rust named in one file, the parser is generated from a grammar over bytes, and the build is staged with Stage 0 a transpiler. | Accepted | yes |
| [002](adr-002.md) | The CLI wraps Cargo so crates.io works, compile-time code runs in the compiler's process rather than as a proc-macro, and a project reaches `std` through a sysroot of pre-lowered sources compiled into a keyed rlib cache. `codegen-units` is a key of `[build.<target>]`; the CPU level is the build command's `--cpu`, never the manifest's (D6). | Accepted | yes |
| [003](adr-003.md) | The language and the machinery that compiles it are two programs whose interface is Rust source text, and the CLI, cache and Cargo wrapping are generic. | Accepted | yes |
| [004](adr-004.md) | There is one lowering and it emits Rust source text, so the text a person reads is the text that is compiled. | Accepted | yes |
| [021](adr-021.md) | The build cache is ours: a committed lockfile records what determines a build, the key names every dimension, and a backend that is not here is refused by name. | Accepted | partly: `--locked` over the lockfile |

### Ownership, borrowing, cleanup

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [views-v4](adr-views-v4.md) | A parameter that keeps its argument says `keep`, a plain one is lent, the body is checked against it; `ref` leaves the language outside `extern "C"`; views in fields, elements and lets are inferred; a result's source is inferred and may be written `-> T from a \| b`, required where there is no body; `Array[T]` is a view of a run where it does not own; a returned parameter is a view, not kept; `keep` and `from` are not reserved. A part taken out of a `let mut` view of a place is given back before the view's block is left, as out of a `mut` parameter (`NK2108`), lowered as `mem::take`/`mem::replace`. `mut` on a `for` binding means what it means on a `let`: over a list or an array the element writes through (`iter_mut()`), over owned elements it is the loop's own; a key and a set element are refused; `mut` on one name of a tuple refused now, possible later (`NK1307`) | Accepted | no |
| [text-reuse-1](adr-text-reuse-1.md) | A copy is written, a give is not: `.to_string()` on text is refused (`NK1301`), a type parameter keeps it; a changed view takes its source's buffer where the source can be given, and a later read of the source is the use-after-give error; `replace` on a source not read again works in its buffer; the ledger narrates each give | Accepted | partly: D1 |
| [shared-handle-cycles-1](adr-shared-handle-cycles-1.md) | No cycle of handles is built: a store through a `SharedMut` door or into a `Locked` field that can close one is refused (`NK1352`) unless a back field is proved, which is lowered as non-owning; types reaching no `SharedMut` or `Locked`, and `immutable` values, are free of cycles; summaries carry it across functions and packages; graphs use indices; no runtime detection | Accepted | no |
| [312](adr-312.md) | A handle on a shared value is duplicated, never moved; it may go into a task of our own but not into code nothing describes, and at one user thread its count is plain. | Accepted | partly: D9's bridge type |
| [c-boundary-v1](adr-c-boundary-v1.md) | A call into C is written inside `unsafe`, and what crosses is a view for the call, an opaque handle that may be absent, or an address C may keep, a `raw::Pointer[T]` of pointers-v1; the view and the handle stay the forms to reach for. | Accepted | partly: D9 not built |
| [pointers-v1](adr-pointers-v1.md) | `raw::Pointer[T]` and `raw::PointerMut[T]`, never null, every operation inside `unsafe` (`NK1143`); a pointer into a place holds until the place is next moved or changed another way, written or inserted (`NK2306`), a write through it is a change in place (`NK2305`), and it does not leave the place's scope (`NK2307`); a pointer into raw memory (`raw::alloc`, C) is not checked and makes its function fail-closed; a pointer does not cross a thread; a dependency's pointer code needs the program's `unsafe-pointers`; Miri in CI; the `unsafe` crates stay | Accepted | no |
| [281](adr-281.md) | Shared mutable state is `SharedMut[T]`: its shape is chosen per value, it opens through four doors, a lock inside a lock is refused, and what leaves a door is stamped `Seen[T]`. | Accepted | partly: D33 for a stored lambda |
| [297](adr-297.md) | A cleanup runs where ownership says the value dies, settled by the compiler and drained under a deadline, and a cleanup the deadline cuts off is exit 70. | Accepted | yes |
| [282](adr-282.md) | Text is one type, `String`, whose representation is decided per position by what flows in, and a copy is only a `.clone()` the program writes; `ref String` is written only at the C boundary. | Accepted | yes |
| [284](adr-284.md) | A Nikaia library for other languages is one C artifact, safe at its boundary, whose entry points answer with a status into the caller's memory, and every other host is a file generated over it. | Accepted | no |
| [293](adr-293.md) | A map read is a `T?` and a key is not a position, a sequence says what it is as a whole, and what is handed over is gone, part by part. | Accepted | yes |
| [tether-v1](adr-tether-v1.md) | A view that escapes is tethered: its buffer lives in the keep of whatever keeps the view, the compiler decides where with nothing written, and `Bytes` is the language's buffer. A held view is checked against the one buffer the plan names; where it is not there a program copies it and a build under `nikaia test` panics (D15). | Accepted | partly: the retention lint (D6), `Mapped`'s deref to `Bytes` |
| [358](adr-358.md) | A positional parameter of a function or a lambda may be one irrefutable tuple pattern (ADR-356's), `fn dist((x, y): (f64, f64))`, `fn((name, v))`; it stays one parameter to callers and types; `ref`/`mut` belong to the whole; the ledger names the parts; a variant is `NK1259` | Accepted | no |
| [356](adr-356.md) | A `let` and a `for` head take a nested tuple of names and `_`, as deep as it is written; a variant there is refused (`NK1259`), naming `match`. | Accepted | yes |
| [291](adr-291.md) | A `let` takes names or a flat tuple, `_` ignores a value, and a `match` takes nested patterns, ends in `else`, covers every case and lends what an arm only reads; `..` is inclusive and `..<` exclusive. | Accepted | yes |
| [279](adr-279.md) | `??` takes one value as its fallback, has no postfix form, and lends its left side where the answer is read and takes it where it is kept; after a type that is not `T?` it is a warning (`NK1216`), after a list's index refused (`NK1211`); `?.` alike (D13). | Accepted | partly: D12 (#342), D13 not built (#476) |
| [246](adr-246.md) | A type that holds itself holds itself through a box the compiler writes. | Accepted | partly: `Option<Box<T>>` for a nullable field |
| [247](adr-247.md) | An output test runs in a directory of its own with `NAME.in/` and `NAME.out/`, its expectations are written by `nikaia test --bless`, and a `test` block gets a scratch root. | Accepted | yes |
| [235](adr-235.md) | `par_iter()` walks a list on every core, and its lambda may neither pause nor write what is shared. | Accepted | yes |
| [234](adr-234.md) | A lazy walk of `io::lines()` carries the read failure through to the eager walk or the `for`. | Accepted | yes |
| [233](adr-233.md) | A lambda that pauses is handed to `std`'s pausing counterpart of the higher-order entry it is passed to. | Accepted | yes |
| [231](adr-231.md) | A walk over views of numbers, truth values or characters yields the values. | Accepted | yes |
| [230](adr-230.md) | A function field is reached through what is stored in it, so a call through it inside a door is checked as a direct call is. | Accepted | yes |
| [229](adr-229.md) | A value handed over inside an `f"…"` hole is handed over there, and the hole does not make the text around it a position of its own. | Accepted | partly: a template's holes |
| [218](adr-218.md) | Every `unsafe` topic is a small crate of its own under `crates/unsafe/`, with an argument for each `unsafe` and Miri under both aliasing models. | Accepted | yes |
| [217](adr-217.md) | `T::variants` under `[T: Enum]`, a kept function value, a view kept by a struct literal and `fs::read` returning `Bytes` are lowered as the specification states them. | Accepted | yes |
| [204](adr-204.md) | Whether a type compares is decided from its parts, a float makes `Eq` fail, and a type that does not compare is refused with `NK1188`. | Accepted | yes |
| [203](adr-203.md) | An `enum`'s cases are a `variants` column of the ledger, so a `match` over another package's `enum` is checked for completeness. | Accepted | yes |
| [005](adr-005.md) | Ownership has no lifetime annotations: four groups of borrow situation say which the compiler solves, and borrow contracts are inferred whole-program into the ledger. | Accepted | partly: Group B.2's desugaring (D2), D8's check on a second OS |
| [094](adr-094.md) | The caller writes no `&`: whether a parameter is lent or kept is inferred into the ledger's `keeps` column, and mutation is `mut` in the declaration, never at the call. | Accepted | yes |
| [108](adr-108.md) | Every `std` function that takes a path takes its root right after it, an `fs::Root` checked component by component or `Anywhere`, which `nikaia --trust` lists. | Accepted | yes |
| [118](adr-118.md) | `with` copies a value with named fields changed, moving the other fields and never copying unseen. | Accepted | yes |
| [119](adr-119.md) | A target without an operating system pins `user_parallelism` to `no`, emits `no_std` with abort, makes interrupts wakers, and bakes runtime settings in at build. | Accepted | no |
| [121](adr-121.md) | The ring's park listens on an always-armed eventfd, so every worker reply can wake the executor. | Accepted | yes |
| [123](adr-123.md) | `crosses = false` says a type may not cross a thread, written by the describer from a foreign type's fields, and an absent `crosses` means nothing is recorded. | Accepted | yes |
| [132](adr-132.md) | `else if` is an `else` whose block is one `if`, written without the braces, and is no keyword. | Accepted | yes |
| [133](adr-133.md) | An argument list of options alone writes no `;`, and a leading `;` is refused. | Accepted | yes |
| [135](adr-135.md) | A list literal is `[1, 2, 3]`, the empty one takes its type from its first use or is refused, and a `[` at the start of a line begins a literal. | Accepted | yes |
| [317](adr-317.md) | A call's `(` is on the line of what it calls: a `(` at the start of a line begins what is written there (a tuple, a parenthesised expression), the rule ADR-135 D3 made for `[`. | Accepted | yes |
| [callable-v1](adr-callable-v1.md) | Any postfix expression of a function type can be called, its `(` on the line of what it calls: `same(inc)(1)`, `fs[0](2)`, `(make())(3)`; a call of what is not a function is refused, naming its type | Accepted | no |
| [140](adr-140.md) | Each of five constructs has one spelling: the brace struct literal, the anonymous constructor, `::` for a path, `throws` and `sync` after the result type, and a `use` that brings nothing in. | Accepted | yes |
| [141](adr-141.md) | Six spellings the specification used are corrected to ones that exist, and `5.seconds()`, `channel::bounded` and `select` are each decided by a record of their own. | Accepted | yes |
| [149](adr-149.md) | A channel is `std`'s and only bounded: `send` pauses when it is full, and `recv` gives `null` when every sender is gone. | Accepted | yes |
| [150](adr-150.md) | A duration is `std::time::Duration`, written `5.seconds()`, with no suffix literal. | Accepted | yes |
| [152](adr-152.md) | A fixed-size array is `Array[T, N]`, with `N` a `comptime` integer. | Accepted | partly: [284](adr-284.md)'s C field |
| [166](adr-166.md) | Cargo's target-info probe, `rustc -` with a `--print`, is given an empty standard input. | Accepted | yes |
| [171](adr-171.md) | A refusal from the lowering names its line, with a caret, as every `NK…` diagnostic does. | Accepted | yes |
| [172](adr-172.md) | A `for` may iterate a sequence whose step pauses; `Seq[T] pauses` is a third state beside `sync` and nothing said, and the step is awaited. | Accepted | yes |
| [260](adr-260.md) | A file belongs to its project, and the single-file commands are the verbs `lower`, `interpret`, `explain` and `run f.nika`. Everything after `nikaia run f.nika` is the program's; a `#!` line opens an entry point; `nikaia new` writes a project that builds, runs and tests (D6-D8). | Accepted | yes |
| [263](adr-263.md) | A file operation with nothing else in flight runs on the calling thread once a measurement shows it pays, and the normal path does no work it does not need. | Accepted | yes |
| [188](adr-188.md) | The escape set is the language below's, written down once in Part I 2.5, and an escape outside it is refused with `NK1184`. | Accepted | yes |
| [186](adr-186.md) | A parse keeps its input exactly when its declared result may hold a view into it. | Accepted | yes |
| [185](adr-185.md) | A `let` declaring a struct type over a lent binding is refused with `NK1183`, and a grammar entry in tail position binds its value before the `Ok`. | Accepted | yes |
| [184](adr-184.md) | A view is spelled `ref X` with `ref` reserved, text has one noun, `String`, and `Array[T]` is an array of any length whose position says where the length comes from. | Accepted | yes |
| [182](adr-182.md) | A `for` lends, and a cast, a range index and a typed `let` downstream of the binding read through the view. | Accepted | yes |
| [179](adr-179.md) | `ref Array[T]` is a type of the language and what a run crosses as from build time, and a field filled from a run the body owns is `NK1179`. | Accepted | yes |
| [178](adr-178.md) | Compiler-side staging is not part of the language, and a staging decision enters the compiler only with a measured crossover. | Accepted | yes |
| [080](adr-080.md) | An `impl` owes its `trait` (`NK1130`, `NK1129`), and a write through the brackets is `index::set`, not an index. | Accepted | yes |
| [081](adr-081.md) | A `+` over text is a call to `std::concat`, and an expression has a span to key it by. | Accepted | yes |
| [083](adr-083.md) | A field of a borrowed subject may not be handed out by value (`NK1131`). | Accepted | yes |
| [096](adr-096.md) | A type nothing declares is refused with `NK1135`, against a known set derived from what is declared. | Accepted | yes |
| [056](adr-056.md) | Every name the emitter substitutes is put back in a backend message, and a message that then says the same thing on both sides is an internal error. | Accepted | yes |
| [055](adr-055.md) | The emitted Rust is `async` where a function can pause and a plain `fn` where `sync` says it cannot; the executor is ours, and `user_parallelism` sets only how many threads it has. | Accepted | partly: D6's `Send` refusal is still `rustc`'s |
| [042](adr-042.md) | A view keeps the type it views, and a container whose ledger records a `deref` is seen through once, after a comparison fails. | Accepted | yes |
| [253](adr-253.md) | A list has no `+`, and `extend` is how two lists join. | Accepted | yes |

### Grammar, DSLs, parsing

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [grammar-syntax-v1](adr-grammar-syntax-v1.md) | How a grammar is written: scannerless, a DSL block ends with `} eod`, a grammar is parsed, comments are whitespace and strings Nikaia's own; entered by an ordinary call to any `entry rule` (`Json::value(x)`, no `parse` alias, `pub` belongs to the grammar); Part II 10.8 lists every element; an action stands after `->` and a brace after a pattern is a bound; a rule takes values as a function does (Subject ; Config), a bound may be a value, a guard `if(cond)`, `count(p)` an `i64`; `span(p)`, `here`, `same_line`, `///` a rule, no state and no `extern rule`; hardware instructions leave the core, auto-AST and regex terminals are goals | Accepted | no |
| [grammar-input-v1](adr-grammar-input-v1.md) | What a grammar reads and how it holds it: an entry takes a `String` or a `Bytes`, the argument decides; over `Bytes` what becomes text is checked as UTF-8 where it becomes text (a map's key only where the map misses), a bad byte is a parse error at its offset, `bytes(p)` hands back the bytes; `asset("…")` says where the bytes come from; identifiers are interned and bulk text is a view with the input's lifetime; a view key may be hashed from a prefix, never compared by one; the interning table is the caller's, handed as `words:` (`NK1330` where the result can hold a `Symbol`), made in `std`; a read-only buffer's teardown may be skipped at exit | Accepted | no |
| [grammar-actions-v1](adr-grammar-actions-v1.md) | What a rule's action may do and how a parse fails: an action may not pause and a call that can is `NK2209` where it stands, so an entry is `sync` (asserted in the ledger); an action may fail and a pausing body may enter a grammar; a parse fails with the prelude's `ParseError`, which carries the message and nothing else, and every entry's ledger says so, read by the `throws` fixpoint though an entry is no `Item::Fn`; a rule's values are lent as a function's are, never cloned per call | Accepted | yes |
| [grammar-parallel-v1](adr-grammar-parallel-v1.md) | Frames and folds, and how fast a grammar scans: `@frame` declares a resynchronisation unit the compiler checks and never rewrites; parallel parsing is a frame plus a monoid, `par_fold`, written, never inferred, the same result at any number of pieces; pieces are claimed while the work runs and each advances past its first boundary; a boundary or terminator is found a word at a time, never byte by byte; `user_parallelism` chooses the `Parallelism` and nothing else; a `par_fold` rule's value is the fold's; a fold's `init`, `step` and `merge` are walked by the ordinary expression walk, see the rule's own bindings, are not held to its declared type, and meet `NK1132` on the one lambda path | Accepted | yes |
| [grammar-lowering-v1](adr-grammar-lowering-v1.md) | How a grammar is lowered: as a `grammar! { … }` macro invocation, name for name, never dropped silently; syntactic, guessing no meaning (an accumulator is threaded only where a lookup in the declarations finds a `&mut self` method returning nothing); `@frame` lowers key for key and its check stays the backend's; what a fold's step calls directly is written `#[inline(always)]`; a map is `std`'s own type over hashbrown's table, text keys hashed and compared a word at a time | Accepted | yes |
| [grammar-build-time-v1](adr-grammar-build-time-v1.md) | How a grammar runs while the program is built, and what it hands back: one spelling at either stage (`comptime` says when, `asset("…")` where the bytes come from); the grammar is not interpreted, its generated parser is compiled and run, cached on its text; a result outside what crosses is `NK1178` before a parser is built; invalid input fails the build in the parser's words; `std::meta::Type` describes a type as data, a statement's grammar returns a `meta::Statement { row, parameters }` (no `meta::column`, no `meta::parameter`) and only the compiler writes the type, saying where it came from; a hole binds immediately (`meta::capture`) or deferred, and deferred parameters make a shadow type (`NK1112`, `NK1113`) | Accepted | no |
| [grammar-typed-read-v2](adr-grammar-typed-read-v2.md) | How a grammar entry takes a type: a rule or an entry takes type parameters from its caller in brackets (`Json::read[Contact](bytes)`) and is emitted once per list of type arguments; a `match` on `T::kind` chooses the pattern, only the arm taken emitted; `members[S]` fills a struct by one mapping rule shared with SQL (which keeps `dsl … -> T`), the compiler matching keys and building the value; attributes read in the format's `name:` function over a `meta::Field`; values follow the input; a type no arm covers is refused at the call with its path (`refuse("…")`, `NK1250`); `@stream` entries hand items over one at a time, walked once, owned, emitted where no backtrack can undo them, read from a reader on the Rust side; `write[T]` stays a function; `json::read` forwards to `pub grammar Json`; a type argument in brackets is not warned where nothing else names the type (ADR-330 D9 narrowed); a type with a text form of its own is refused as a field; an enum variant without payload by its name; a `@stream` entry also takes a byte stream, and its items view the stream's buffers on the Nikaia and the Rust side alike (ADR-stream-buffers-v1) | Accepted | no |
| [stream-buffers-v1](adr-stream-buffers-v1.md) | A stream reads into a fixed pool of buffers and its items view them; a view lives one turn, or in a place counted while building (a fixed number of names, a bounded channel to another task), anything that grows across turns is `NK2308`; the pool is the count, so it never runs out; backpressure is a full channel's; a count is the cheapest of four steps (none, a cursor, plain, atomic and fused), taken as Perceus takes one; a text longer than a buffer comes in parts; an unfinished token moves to the next buffer; nothing about the pool fails at run time | Accepted | partly: D1-D3, D8, D9 and D5's count per buffer for a `for` over `io::lines()` (#2851), D10 for a `for` (#2870); a bounded channel (D2, D4), parts (D6) and `@stream` entries over a stream (D7) not yet |
| [016](adr-016.md) | The UTF-8 check is divided across frames, never skipped, and each piece is checked with SIMD (`simdutf8`), answering as the standard library does; it is made where a mapping becomes text (`m.text()`), not where the file is mapped (D5). | Accepted | yes |

### Diagnostics

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [300](adr-300.md) | A diagnostic names the file the user wrote: at build time through a source map, at run time through a location table the panic hook reads. | Accepted | yes |
| [015](adr-015.md) | The backend's diagnostics are built lazily. | Accepted | yes |

### Trust and provenance

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [010](adr-010.md) | Whether input is trusted is a property of its source that the compiler tracks, and what it chooses with it is the hasher, once per package for every map that must be one type, and as a type parameter at the package's boundary; a declared key hashes from its fields or its `impl Hash`, and a type parameter used as a key is bounded by `Hash` (D13). | Accepted | partly: D3's `trusted:` argument, D4's `@untrusted` grammar, D5's refusal without entropy, D9 (#581) |
| [316](adr-316.md) | A map's hasher is chosen by its keys' trust first and their shape second (a fixed-width type, text of a known length, text of unknown length), never weakening trust. The choice shows only in `--trust` and the ledger, a program may name any hasher with `hasher:` at construction, and a shape gets its own function only once a real program of that shape is measured better. Built: text hashed by `rustc-hash` 2's byte hash, numbers by Fx. | Accepted | partly: the shapes the compiler has to classify, `--trust`'s lines, `hasher:` |
| [017](adr-017.md) | Escaping is the template's contract, not the caller's discipline. | Accepted | yes |

### `std` and the language surface

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [program-path-1](adr-program-path-1.md) | `env::current_exe()` is the program that was started (under `nikaia run` and `nikaia test` the toolchain, a built program itself), `env::current_main()` the file it stands in as (the `.nika` file, the project's entry point, the test file, a built program itself); the launcher hands both over in `NIKAIA_EXE` and `NIKAIA_MAIN`, which `env::var` and `env::vars` hide and no child inherits | Accepted | yes |
| [collections-v3](adr-collections-v3.md) | `BTreeMap`/`BTreeSet` offer what `HashMap`/`HashSet` offer apart from hashing: `entry` with `or_insert`, `or_insert_with`, `and_modify` on both maps, `extend` on both sets, both maps and `Vec`, taking a list, a set or a sequence of owned elements (pairs on a map); `s.extend(xs.clone())` copies elements, not the list. An array is read as a list is: `Array[T, N]` and its run have `iter()`, the sequence `Vec::iter()` is (`zip`, `map`, `filter`, `enumerate` follow); a `for` lends an array; every set has `iter()`, a `BTreeSet` smallest first, a `HashSet` in no order | Accepted | no |
| [regex-1](adr-regex-1.md) | `std::regex` is RE2's dialect, linear in the text; a regular expression is `regex::Regex[E]`, typed by its engine (`Literal`, `OnePass`, `Dfa`, `TaggedDfa`, `BitNfa`, `FlatNfa`, `Dynamic`), `regex::Any` for a mix; `regex::compile(comptime p)` chooses the engine while building, `regex::dynamic(p)` compiles at run time on Rust's automata crates; tables lie in the binary as read; `std`'s calls take `comptime? self` and are specialised per known pattern; `--comptime` reports | Accepted | no |
| [specialization-1](adr-specialization-1.md) | A parameter marked `comptime?` (also `self`) makes a copy of the function per build-time value a call gives it and leaves the function as written for the rest; `@unroll` before a `for` makes the loop variable a build-time value in every turn (`NK1304` where the list is not one), `@unroll(up_to: N)` up to `N` elements, the body checked both ways (`NK1305`); an `if` or `match` on a known value is decided while building; nothing asks whether a value is known; a result type may be computed from `comptime` parameters; `--comptime` reports | Accepted | no |
| [lambdas-v2](adr-lambdas-v2.md) | A lambda handed to a parameter that runs it at most once may give away what it captures (no repeat for `NK2105`; gone after the call); `std.contracts` names such parameters with `once` (`or_insert_with`, `and_modify`, `task::scope`, both `access`; not `update`); for user code once-ness is inferred, written to the ledger and lowered as `impl FnOnce`, never written in the source; an untyped lambda, in place or bound by `let`, takes its type from the first parameter or struct-literal field of a known function type it is handed to (D5) | Accepted | no |
| [catch-1](adr-catch-1.md) | A `catch` block whose first item is an arm is a `match` over `error`, under the same rules (patterns, a type by its name, completeness, fatal errors only by name); a block holds statements or arms, never both, so every `catch` written today keeps its meaning | Accepted | no |
| [async-v7](adr-async-v7.md) | Every task is started by `async` in a group it does not outlive: a child task borrows what outlives its group, a free task (`async(detached)`, the process its group) takes; a block per task, four ends (value, failure, `task::Crashed`, `task::OverBudget`), each to the group's receiver; each form (`async`, `par_iter`, `select`, supervisors, `serve`) states only its policy. `async` is an expression prefix, no `await`, nothing colored: `async e` is waited for where its value is first needed, with nothing beside it `NK2110`; `async { … }` is the group; `async(handle)` a group-bound `task::ChildHandle`, `async(deferred)` runs from `h.start()`, `async(detached)` a free `TaskHandle` (`spawn` until the move is built); only a handle is cancelled; `limit:`, `within:` (a deadline from the start, `task::TimedOut` a failure), admission by an exchangeable strategy; `join(within:)` limits one wait (`on_timeout:`); touch sets between what runs beside (`NK2104`); every failure kept, unread ones `secondary` at the group's end; one handler order (the task's `catch`, where it arrives, the fallback, the receiver); started and arrived sites. Fan-out over a collection is the `par_iter` chain, whose `map`, `filter`, `for_each` lambdas may pause: pieces on the cores or one task per element, chosen by the compiler, one rule set; `limit:` replaces `workers:`; `fold`, `par_pieces`, `par_fold` lambdas never pause; `async` inside a loop body is `NK2120`, `async(detached)` excepted (D42); a read of a value whose failure an earlier mention received, like a read of a cancelled waiter, throws `task::Abandoned` naming that failure (D41, D43); `NK2119` warns where a lambda starts to pause; the names are final | Accepted | no |
| [319](adr-319.md) | A file name is `fs::Path`, the platform's own bytes (Unix raw, Windows WTF-8, UTF-8 where names are Unicode): text stands wherever one is asked, an `f"…"` builds one where its use asks, `to_text()` fails only for a name the operating system handed over, `display()` shows `�` and is not tracked, and a `String` is always valid UTF-8. | Accepted | no |
| [320](adr-320.md) | Text is UTF-8 and is read through a view that names its unit - `s.bytes`, `s.scalars`, `s.graphemes`; there is no `char` (`scalar` and `u8`), no `s.len()` and no `s[i]`; a position the text hands out cuts it; `find` from a position; `'…'` is a `u8` or a `scalar` by use; graphemes are `std`'s; `==` compares bytes; a `Bytes` reads a word in the order its name says (`u64_le`, `u32_be`), and never past the end: a program pads the end itself (D13). | Accepted | no (#453) |
| [318](adr-318.md) | An option's default is a build-time value, evaluated once where the function is declared, recorded in the ledger as its value and written into the call in the form a `comptime` crosses in; a `std` type the compiler cannot see into crosses through its `constant` column, and a `std` function runs at build time when it is written in Nikaia. | Accepted | no |
| [311](adr-311.md) | A build-time value crosses into the program in its view form, a map as a fixed table, and the lookup is the compiler's. | Accepted | yes |
| [310](adr-310.md) | A build reads a file only when the code (`asset("…")`), a committed list and the invocation all name it, and the path stays in the project. | Accepted | yes |
| [309](adr-309.md) | Only an `f"…"` has holes, the grammar parses them as code, and every analysis sees them. | Accepted | yes |
| [304](adr-304.md) | Reflection is data: `T::fields` is a list a bound makes exist, a loop over it is unrolled once per type used, and there is no macro system. | Accepted | yes |
| [313](adr-313.md) | The prelude is a short closed list, everything else is written with its module, and each wrong spelling is refused. | Accepted | yes |
| [307](adr-307.md) | A comment is `//` or a nesting `/* … */`, and a run of `///` before an item is its documentation, kept by the parser and not carried by the contract. | Accepted | partly: a field's and a variant's `///` |
| [301](adr-301.md) | A condition is an ordinary expression: the head of an `if`, `while` or `for` parses the body's language minus the forms a `{` begins, which take parentheses. | Accepted | yes |
| [298](adr-298.md) | A word the language uses is reserved and only for a construct, and a word the language below reserves is escaped where it is written. | Accepted | yes |
| [database-v1](adr-database-v1.md) | A database statement is SQL a driver's grammar checks at build time against a schema, run on a connection typed by that schema; a block may name the struct its rows are (`-> T`), matched by name, strictly, a `NULL` only into a `T?`. A grammar from a package is named `package::Grammar`, always (D20). A block names its entry where a grammar has several, `dsl Json::value { … }`, unless one is `main entry rule` (D21). | Accepted | no |
| [292](adr-292.md) | Statement order is the written order; a program asks for concurrency with `overlap`, which keeps every result and failure, or `select`, which keeps the first. | Accepted | yes |
| [285](adr-285.md) | An integer is one of five types and aborts where a value does not fit, and a number without an annotation is typed by its uses; one integer type takes another without `as` where no value can be lost (D32).  A narrowing `as` is written only where it is shown to fit, `NK1241` otherwise, with `checked_<T>()` and `truncating_<T>()` as the named ways (D12, D13); the same bits with the other sign are `bits_as_<T>()` (D42). `f32` is a type beside `f64`: literals typed by use, no mixing without `as` (D33). A list written in number literals is one open number (D34). Text becomes a number by `text::parse_<T>`, a `T?` per type (D35). | Accepted | partly: `u8`'s arithmetic names; D32 not built (#439) |
| [315](adr-315.md) | Arithmetic and a conversion that may not fit can be asked whether they do: `checked_add`, `_sub`, `_mul`, `_div`, `_rem`, `_neg`, `_abs` and `checked_i32()` … `checked_u64()` answer `T?`, `null` where there is no answer (a division by zero included); no `checked_shl`/`_shr`. | Accepted | yes |
| [277](adr-277.md) | A lambda is `fn(name) { … }` and takes the arguments it names, and a parameter that is code has the type `fn(A) -> R`, lowered by that type and by whether the body keeps it. | Accepted | yes |
| [329](adr-329.md) | A reflected field also answers `.ty`, its type as a `meta::Type` (a struct as a `Record` of its fields), and `.doc`, its `///` text: an API description is built from what the program says; a route's facts are its options; annotations are #496's. | Accepted | no |
| [330](adr-330.md) | A type is passed where a function's parameter list holds one (`schema(CreateUser)`); it answers `::kind`, a `meta::Type` whose parts are types (`List(A)`, `Struct(T)`, `Opaque(T)`), `::access` (`Owned`, `Ref`, `Shared`, `SharedMut`), `::doc`, `::name`; a `match` on a kind checks each arm under the kind it names; `.ty` is the field's type; a grammar names no type of the program (`Named` gone); `f[T]()` is allowed with the warning `NK1233`, asking for its use case. | Accepted | no |
| [331](adr-331.md) | Attributes are values of ordinary structs written with `@` before a declaration (`@json::Name("createdAt")`), marked by `@meta::Attribute(field)` with where they may stand, arguments by position then by name after `;`, read as `field.attribute(X)`; a struct field may have a default. | Accepted | no |
| [332](adr-332.md) | A handler gets only what its signature declares: the path names its values (`{id}`, `{year}.pdf`, `{path...}`, `?expand`, `?page-size={page_size}`) and the handler gives their types; the method is the call (`.get`); every other input a type implementing `http::Extract` from typed inputs of its own (`Header["X-Api-Key"]`, `Session`); the body `Body[T]` in the format the request chooses; a function answers `F::params` while building. | Accepted | no |
| [333](adr-333.md) | A type declares `comptime` value parameters in its brackets beside its type parameters (`Decimal[comptime precision: i64]`, used `Decimal[10, 2]`), options after `;`; a function's parameter may be `comptime`, its argument written as any other and held to a `comptime`'s rule, or in its brackets read off its arguments' types (`fn f[comptime N: i64](xs: Array[i64, N]) -> Array[i64, N]`); equal arguments one type; `Array[T, N]` was the first. | Accepted | no |
| [334](adr-334.md) | A tree of routes is a `comptime` value mounted under prefixes (`.mount("/api", orders::ROUTES)`), across files and packages; handlers capture nothing and shared state is `State[T]`, given to the server; a `comptime` may hold a function that captures nothing; the whole tree is checked, described and compiled into a matcher while building. | Accepted | no |
| [335](adr-335.md) | A layer is a declared value with fixed phases - `before` (typed inputs, may refuse, hands `R` on), `after` (changes the response, fails open or closed), `observe` (after the send, cannot change it) - and no layer runs the handler, which runs at most once under the runtime alone; `before`s in written order unless nothing can tell; timeouts and limits are `std`'s. | Accepted | no |
| [328](adr-328.md) | Supervision: `supervisor::run` runs until it gives up; children in dependency order; `OneForOne`, `OneForAll`, `RestForOne`; restarts by an exchangeable `Restart` policy with a fixed-size history; a child keeps no changeable state across a restart; `join` on a crashed task throws `task::Crashed`. | Accepted | no |
| [327](adr-327.md) | A value a crashed task left is never read: a door to it panics, and a `SharedMut::supervised` value is rebuilt. Nikaia allocates its own memory, every task and shared value from a block that is its budget, sized by a strategy; the budget counts what is held; a value that can outlive its task is never in its block, so the block is emptied whole; a list or text handed to a Rust owner crosses as it is where the compiler follows it back to where it was built, and otherwise only by a written `.clone()` (`NK2506`); a value that left its task counts against its receiver. An `update` of a value that copies works on a copy, an `update_all` only where both copy, and a read-only door never poisons. | Accepted | partly: D1-D3 |
| [326](adr-326.md) | `net::serve` accepts connections, a task each, below every protocol; no connection count is configured, an exchangeable `net::Admission` strategy decides beside the hot path; a panic ends only its task, at both settings. Timers: `head_timeout` 10 s, `body_bytes_per_second` 500, keep-alive with `idle_timeout` 75 s, closed early only after a response (D6-D9). | Accepted | no |
| [325](adr-325.md) | The tools below Nikaia read no configuration from the project: Cargo and `rustc` start in the compiler's own directory outside it, with a configuration the compiler writes from `nikaia.toml`; the user's own still applies. | Accepted | no |
| [324](adr-324.md) | A package links a C library by name: `extern(library: "x")` in the code, `[library.x] pkg-config = "…"` in the manifest, found only through `pkg-config` with listed linker flags; `extern` is written without `"C"`; there is no build script, and a package brings no C sources yet. | Accepted | no |
| [322](adr-322.md) | A decimal whole number may end in a scale, `K M G T P` decimal and `Ki Mi Gi Ti Pi` binary, which is a spelling of its value; an exponent is written with a lower-case `e`. | Accepted | no |
| [321](adr-321.md) | Build-time code is compiled and run, not interpreted: against the package's dependencies through one generated dynamic library, one crate per package compiled by `rustc` directly, results cached, run beside the rest of the build, and bounded by a step budget counted in loop turns and calls (10 billion) and a memory bound counted by its allocator (4 GiB), each raised at the `comptime` that needs it; a dependency's function runs only on ledger entries this build derived from its sources, and no Rust code but `std`'s runs then. A grammar calls its package's Nikaia; the build-time program holds no foreign code, not even linked, and nothing lets it run (D13-D15). | Accepted | no |
| [287](adr-287.md) | A `comptime` binding is evaluated while the program is built, where an item or a statement stands, by a body that is `sync` and touches at most the build's parameters; at item level in any order, in a body in written order. The word marks the name and is never an expression; an integer `comptime` is an open number each use takes in its own type. | Accepted | partly: the build's parameters in the cache key; D19's lone `NK1117` (#380) |
| [286](adr-286.md) | A package is a directory and a crate, `use` names one and brings no name in, and a dependency is found by path or by version through Cargo. What is written down is what can be called: a member a known head or receiver does not have is `NK1171`, `std`'s hand-written ledger is that list, and a type the backend has and the language does not offer (`usize`, `i16`, `str`) is `NK1135` (D36). A directory under `src/` with `.nika` files is a package of the project, a `mod` of its one crate, reached by `use a::b`, in a cycle too; `[directories]` marks `ignore`, `resources`, `tests` or `crate` (D37-D40). | Accepted | partly: a dependency by version; D36 not built (#509, #470); D37-D40 not built (#538) |
| [289](adr-289.md) | An HTTP server is the application's own: `std` lends the socket, the `http` package speaks the protocol, and a handler is a lambda over the request. | Accepted | partly: bare `String`/`html::Raw`/`Bytes` results, `.route(…)`, file bodies, `--trust`'s wide-bind listing |
| [295](adr-295.md) | A generic is checked at both ends: a type parameter is a type in its body and a variable at the call, a bound names a declared trait, and the ledger carries the trait, each `impl` and the bound. | Accepted | partly: D14's call to the implementing type's own entry |
| [278](adr-278.md) | `T?` is a type the compiler wraps into, and `?.` reaches a member through a view of its receiver. | Accepted | partly: D13 as changed by ADR-279 D13 not built (#476) |
| [276](adr-276.md) | `while true` is the unconditional loop, `break` and `continue` leave the innermost loop and carry nothing, and a jump is a never-typed expression that may carry its condition. | Accepted | yes |
| [013](adr-013.md) | Stage 0 infers only what it states it infers, `std` is a crate, and methods resolve through the receiver. | Accepted | yes |
| [014](adr-014.md) | `std` is written in Nikaia where it can be, `fs::map` maps, and `par_fold` runs on rayon. | Accepted | yes |
| [019](adr-019.md) | Standard input is a stream, read like everything else. | Accepted | yes |

### The contract ledger and the type checker

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [288](adr-288.md) | `sync` means a function never pauses: it is inferred from the body, decided by a lambda where one runs, and promised across packages only where written. | Accepted | yes |
| [020](adr-020.md) | The ledger records what the compiler knows, and a library brings its own. | Accepted | yes |
| [100](adr-100.md) | A consumer reads a dependency's ledger and derives it only where its source hashes do not match, and the inference graph is the package. | Accepted | yes |
| [251](adr-251.md) | The ledger is the contract, what it was derived from lives beside it in `nikaia.derived`, and it is written in Nikaia's spelling. | Accepted | yes |
| [105](adr-105.md) | The ledger says `Seq[T]` for what is produced step by step and `Par[T]` where the steps run at once, and a `Seq` is walked once. | Accepted | yes |
| [024](adr-024.md) | The type checker says only what is written down, and `?` is the absence of a claim. | Accepted | yes |

### Errors

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [failure-return-1](adr-failure-return-1.md) | A failing call's status travels beside the value: the throw path (`throwing` and every envelope constructor on it) is cold and never inlined, a failing function stays inlinable; on the Rust backend two scalars where value and error fit a word each (after a count of non-inlined failing calls), on the direct backend a status register; ADR-023 D10 is stated per backend; the carry flag is a measurement | Accepted | no |
| [error-sets-1](adr-error-sets-1.md) | A code parameter the body does not keep is `from(p)` in the set of every function, public or not, replaced at each call by what that call hands it; a kept one stays a place with its storage's union (ADR-351 D8); nothing is written | Accepted | no |
| [357](adr-357.md) | A `catch` whose `match` names every non-fatal error type arriving is complete, with no `else`; `"?"` or an open `from(p)` needs `else`; a grown set refuses such a `match` (`NK1151`, narrated), and the author of a `pub` function is warned when its set grows (`NK2404`) | Accepted | partly: D1, D2, D5 built; D3 (the ledger narrating a grown set) and D4 (`NK2404`) not; a fatal type no arm names is still asked for |
| [351](adr-351.md) | A function value keeps the error set inferred for it, called at once or kept: a call through it fails with that set, storing or handing it on fails with nothing, values that meet carry the union; a ledger says `from(p)`; `supervisor::run` throws a child's fatal error itself (`Handed` withdrawn); a `net::serve` handler's error is a detached task's; kept code's set belongs to its storage, the ledger's `code` says what a function puts there, lowered without a box (D8) | Accepted | no |
| [308](adr-308.md) | An unread error is bound as `_error`, a `catch` over what cannot fail is refused (`NK1134`), and an error that newly reaches a handler is named once (`NK2402`). | Accepted | yes |
| [280](adr-280.md) | A failure travels as its error type in a one-word envelope; the site is free, a trace is asked for, and the failures that joined it are shown, not read. Where more than one error type arrives, `error` is an `Error`, one of the members (D30). | Accepted | yes |
| [023](adr-023.md) | `throws` carries no type list and the error set is inferred into the ledger; `throw` exists, an error knows its site, and there is no postfix `?`. | Accepted | yes |
| [loop-failure-v1](adr-loop-failure-v1.md) | A loop's step can fail, and the enclosing function gains a `throws` for it.; `io::lines()` yields views of the stream's buffers (D4) | Accepted | yes |

### The runtime

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [303](adr-303.md) | The runtime is Nikaia's own: it starts before `main`, is tuned when the program starts, completes files and registers every readiness wait; the HTTP server is ours and TLS is `rustls`. | Accepted | partly: `rustls` (D2), HTTP/2 (D6), D7's rule for a cleanup owned by a foreign task |

### Build switches

| ADR | Decides | Status | Built |
| :--- | :--- | :--- | :--- |
| [037](adr-037.md) | Two switches: `target` names the machine and `user_parallelism` says whether the user's code may run concurrently; the compiler's own threads are not the user's. | Accepted | partly: the `wasm32-unknown` target |

## What supersedes what

The partial changes one record made to another before
[ADR-decision-records-v2](adr-decision-records-v2.md): each pair is listed here,
so a reader of either finds the other. A `-v` record takes no new row: a change
makes the next version of the changed topic instead. Records replaced as a whole are not here: they are in
[`docs/history/adr/`](../../history/adr/). A consolidation that archives a
record moves every row naming it, on either side, to the history's
[displaced table](../../history/adr/README.md#what-the-archived-records-displaced-in-one-another);
where the other side of a row stays live (an archived record changed a live
one), the new `-v` record's **Supersedes / Related** line names that change
(`changes ADR-002 D2 (...)`), since it takes no row here (#2360).

| Changed | By | What holds now |
| :--- | :--- | :--- |
| [282](adr-282.md) D8, D30 | [text-reuse-1](adr-text-reuse-1.md) D1 | `.to_string()` on a receiver written as text is `NK1301`; on a type parameter it is the text form of a value |
| [292](adr-292.md) D2-D4, D9, D15, D16 | [async-v7](adr-async-v7.md) D5, D6, D7, D8, D9, D21 | `overlap` is removed; `async` tasks are checked against their window and each other, failures kept at the group's end |
| [235](adr-235.md) D2 | [async-v7](adr-async-v7.md) D24-D26 | a `par_iter` lambda of `map`, `filter`, `for_each` may pause; `NK2104` is asked of it |
| [346](adr-346.md) D2-D6 | [async-v7](adr-async-v7.md) D13 | `spawn fn { … }` is written `async(detached) fn { … }`; the handle rules hold for it |
| [346](adr-346.md) D3, D4 | [async-v7](adr-async-v7.md) D17 | `join(within: d)` limits the wait: the task keeps running and the handle stays live, unless `on_timeout: task::OnTimeout::Cancel` |
| [346](adr-346.md) D7, [328](adr-328.md) D10 | [async-v7](adr-async-v7.md) D20, D21 | `task::scope` is removed; its rules hold for an `async` group's children |
| [327](adr-327.md) D6 | [async-v7](adr-async-v7.md) D19 | a full block ends a task or a child with `task::OverBudget`; no panic hook; in a group it fails only that child |
| [276](adr-276.md) D16 | [async-v7](adr-async-v7.md) D10, D30 | a task an `async` form starts is a boundary no jump leaves; D13 stands: no loop has a value |
| [269](adr-269.md) D4 | [380](adr-380.md) D1, D2 | an `assert` not proved refuses the program (`NK1300`) unless `unproved-claims = "warn"`, where it is checked |
| [340](adr-340.md) D1 | [383](adr-383.md) D1-D3 | the id is given by a numbering pass right after the parse, in input order without gaps, not by the parser as it makes the node |
| [269](adr-269.md) D9 | [381](adr-381.md) D1-D3 | a pure `bool` call over unchanged values is a name of the prover (a property), proved by name |
| [010](adr-010.md) D2, D3 | [365](adr-365.md) D1-D3 | standard input and files are untrusted; `trusted: true` at the source; assets trusted |
| [010](adr-010.md) D2 | [397](adr-397.md) D1-D4 | the environment is the operator's except a CGI host's names; a privileged start ends before `main` unless the manifest declares it untrusted |
| [010](adr-010.md) D8 | [398](adr-398.md) D1-D3 | the log-injection consumer: untrusted text reaches the log escaped |
| [010](adr-010.md) D2 | [399](adr-399.md) D1-D3 | command-line arguments are untrusted; `trusted: true` at the source |
| [010](adr-010.md) D8 | [raw-sinks-1](adr-raw-sinks-1.md) D2-D5 | the raw sinks are consumers of provenance; outside data there is proved or allowed in the manifest |
| [108](adr-108.md) D5 | [raw-sinks-1](adr-raw-sinks-1.md) D2 | an `Untrusted` part of a path under `Anywhere` or `Dir("/")` is refused while building unless allowed |
| [278](adr-278.md) D1 | [364](adr-364.md) D1-D3 | a tuple may be nullable, `(A, B)?`; `NK1254` retired |
| [351](adr-351.md) D3 | [error-sets-1](adr-error-sets-1.md) D1, D2 | the arguments every caller hands a parameter meet only where it is kept; otherwise each call sees what it handed |
| [023](adr-023.md) D4, [280](adr-280.md) D18, [308](adr-308.md) D11 | [357](adr-357.md) D1-D3 | the set of error types at a `catch` is closed; a `match` naming every type needs no `else`, and a grown set refuses it |
| [291](adr-291.md) D1, D5 | [356](adr-356.md) D1, D2 | a `let` and a `for` head take a nested tuple; a variant there is `NK1259` |
| [349](adr-349.md) D3 | [355](adr-355.md) D3 | `E::V(a, ..)` and `(a, ..)` are the remaining values; `NK1255` only on a variant without values |
| [346](adr-346.md) D7 | [351](adr-351.md) D5 | a supervisor throws a child's fatal error itself; no `supervisor::Handed` |
| [343](adr-343.md) D1-D3 | [345](adr-345.md) D3-D5 | `exit` throws the fatal `process::Exit`; no `exits` column, no `NK2607` |
| [017](adr-017.md), [289](adr-289.md) | [338](adr-338.md) D2 | `std::html`, `std::http1` and `std::db` are the official packages `html`, `http1` and `db` |
| [329](adr-329.md) D1 | [330](adr-330.md) D5 | `.ty` is the field's type, not a `meta::Type` |
| [330](adr-330.md) D3 | [332](adr-332.md) D1 | a function type's kind is `Fn(F)`; `NK1232` retired |
| [330](adr-330.md) §3 | [333](adr-333.md) D3 | a function's parameter may be `comptime` |
| [304](adr-304.md) D6 | [330](adr-330.md) D1 | a shape walk's type may come from the call |
| [100](adr-100.md) D3 | [251](adr-251.md) D1 | the source hashes live in `nikaia.derived` beside the ledger, not in its header; the ledger is believed while they match |
| [002](adr-002.md) D3 | [021](adr-021.md) D9 | Cranelift is an option for development builds, not the default |
| [203](adr-203.md) D2 | [204](adr-204.md) D1 | a unit-only `enum` compares by the structural walk that decides every type, not by a rule of its own |
| [013](adr-013.md) D4 | [140](adr-140.md) D2 | a type is built by its anonymous constructor, not `new` |
| [013](adr-013.md) D5 | [277](adr-277.md) D2 | a lambda takes the arguments it names |
| [014](adr-014.md) D1 | [002](adr-002.md) D4 | `std`'s Nikaia half is lowered at release time and the `.rs` is committed |
| [393](adr-393.md) D7 | [rust-boundary-1](adr-rust-boundary-1.md) D23 | moved unchanged: `[rust-library]` splices a package's own Rust; `NK1348` |
| [403](adr-403.md) §4 (private Rust items), D3 (#2147 amendment) | [rust-boundary-1](adr-rust-boundary-1.md) D24-D28 | a package's Nikaia code calls its own `pub(crate)` Rust by a plain call, described with `pub = false` in `contracts/crate.contracts` (std: `std.contracts`) |

## Topics in use

`async`, `call-spread`, `callable`, `catch`, `chain-loop`, `cli`, `collections`, `database`, `decision-records`, `failure-return`, `grammar-actions`, `grammar-build-time`, `grammar-input`, `grammar-lowering`, `grammar-parallel`, `grammar-syntax`, `grammar-typed-read`, `lambdas`, `raw-sinks`, `regex`, `registry`, `rust-boundary`, `shared-handle-cycles`, `specialization`, `views`, `yaml`.

## Reserved numbers

A name - `regex-v2`, or a number of the old scheme - is **taken when it is
claimed here**, not when the record lands, so two branches writing records at
the same time do not take the same name.

| ADR | Claimed for | Where |
| :--- | :--- | :--- |

A row here is a claim and nothing else: it says the number is spoken for, not
what the decision is. Delete the row in the same commit that adds the record.
A claim whose branch is abandoned is deleted by whoever notices.

**When a record has to move to another name, its citations move with it.**
`check-adr-refs.nika` catches a citation of a decision that does not exist and a
number held by two records, but not a citation that still resolves and now
points at the record that took the old number. Every sentence that cited the old
number is checked by hand.

## Writing a new one

A record is named by its topic and its version
([ADR-decision-records-v2](adr-decision-records-v2.md)): `ADR-<topic>-v<n>`,
the topic one to three lowercase words joined by `-`, the general word first
(`grammar-syntax`). Look first for the topic in [Topics in use](#topics-in-use):
a decision on a topic that has a record is the next version of that record,
never a second record beside it. Take a new topic only where none fits; its
first version is `v1`. A name is free when it is neither a file above, nor an
archived one in [`docs/history/adr/`](../../history/adr/), nor a row under
**Reserved numbers**; claim it there first. The file is `adr-<topic>-v<n>.md`.
No new record takes a bare number or a number without `v`. Copy
[`TEMPLATE.md`](TEMPLATE.md); its header block is, in this order:

```markdown
# ADR-<topic>-v<n>: A title that states the decision, not the topic

**Status:** Accepted | Open
**Date:** <day the decision was taken>
**Answers:** <the question, with the issue that asked it>
**Supersedes / Related:** <records this changes or leans on, one line each>
```

There is no `Built:` line and no `Target Version:`; whether a decision is built
is the **Built** column above. Then: the question, how others answer it, the
options weighed, the decisions numbered `D1…Dn` so they can be cited, and the
consequences. A decision nobody can cite by number is a decision that gets
re-litigated. A next version keeps the `Dn` of every decision that stays, gives
a new decision the next free number and never reuses a withdrawn one. It
replaces the previous version: that one moves to the history with a row in its
README (old `Dn` → new `Dn`), and every live citation moves in the same change.
If the new version changes a decision of another topic, that topic gets its next
version too.
