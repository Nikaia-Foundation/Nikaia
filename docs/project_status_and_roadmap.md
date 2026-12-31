# Nikaia: status and roadmap

One page for the question from outside: where does the language stand, how
risky is it to rely on it, and which parts of the specification are built and
tested and which are still to be built or proved. *As of 0.0.1827, December 25,
2026.*

**How this page stays current.** It holds no list of work and no percentage
counted by hand; the work is in the
[issue tracker](https://github.com/Nikaia-Foundation/Nikaia/issues), and each
row below links to it. A row changes when a chapter changes its level (below),
not when an issue closes, and the bar beside a level is drawn from the level
alone. A figure on this page names the command that recounts it. The open
questions the project researches, with the evidence for each, are on
[Research questions](../research/).

## Where the project actually stands

**Experimental, built in the open.** Nikaia is not for production use: parts
are missing and rules still change. Single programs and multi-file projects on Linux build and run,
and the compiler is mostly written in Nikaia itself. The specification is ahead
of the compiler: several chapters are decided and written but only partly built,
and syntax and diagnostics still change between versions with no migration.

| Figure | Today | Recounted by |
| :--- | :--- | :--- |
| Toolchain written in Nikaia (self-hosting, [ADR-294](specification/adr/adr-294.md)) | 92.7 % | `python3 scripts/self_hosting.py --share` |
| Issues closed / open | 3757 / 1448 | [the tracker](https://github.com/Nikaia-Foundation/Nikaia/issues) |
| Change packages, one per [CHANGELOG](../CHANGELOG.md) heading | 1820 | `grep -c '^## \[' CHANGELOG.md` |

The version `0.0.N` counts change packages and says nothing about readiness.

### How to read the risk

Most defects are now found by moving the compiler into Nikaia and by writing the
official packages: each move puts real code through the compiler, and each
defect found is fixed in the compiler, with a test, never worked around
(`CLAUDE.md`, *Moving Rust into Nikaia*). Hundreds have been found and fixed
this way. Defects are not equally serious; the order in which they are taken
is scored in [`priorities.md`](priorities.md), and the classes, worst first,
are these:

1. **A wrong value**: a program builds and computes something other than what
   its source says. Rare, and always taken first.
2. **A missing refusal**: the specification forbids something and the compiler
   builds it anyway. Two `async` tasks that write the same file, a lock
   taken inside a lock and two branches that update one shared value are
   refused now.
3. **Accepted, then refused by `rustc`**: Nikaia's checker accepts a program the
   Rust compiler under it refuses. Nothing wrong runs, but the message is in
   Rust's words. This is the largest open group, nearly all in memory and
   ownership (chapter 6).
4. **A wrong refusal**: a correct program is refused; the user writes it another
   way.

Questions that need the owner's decision first are labelled
[`decision`](https://github.com/Nikaia-Foundation/Nikaia/issues?q=is%3Aopen+label%3Adecision);
work that can be built now is labelled
[`ready`](https://github.com/Nikaia-Foundation/Nikaia/issues?q=is%3Aopen+label%3Aready).

## The specification, chapter by chapter

The levels, from most to least settled:

* **Proven**: built, tested, and used in earnest: by the compiler's own Nikaia,
  the official packages or the examples.
* **Built**: built and tested, with little use beyond its tests yet.
* **Partial**: the core is built; named parts are specified and not built.
* **Rebuilding**: built in an older form; a newer decision replaces it.
* **Specified**: decided and written, not built.

The bar beside each level shows the same thing at a glance: the filled part is
what is built, the plain part the rest of what is known to be needed, and the
hatched part a reserve for what will turn up on the way, as it does in every
chapter. The bar follows from the level and is not a count.

| Chapter | Level | What stands | Open |
| :--- | :--- | :--- | :--- |
| **Part I** | | | |
| 2 Variables and data types | Proven <span class="rq-build rq-inline" role="img" aria-label="Proven"><span class="rq-known" style="width: 90%"><span class="rq-done" style="width: 94%"></span></span><span class="rq-unknown" style="width: 10%"></span></span> | numbers typed by their uses, one text type ([ADR-text-representation-v2](specification/adr/adr-text-representation-v2.md)), `T?` and `null` | rounding of `/` and `%` unspecified ("Part I does not say how integer `/` and `%` round", [#682](https://github.com/Nikaia-Foundation/Nikaia/issues/682)) |
| 3 Control flow | Proven <span class="rq-build rq-inline" role="img" aria-label="Proven"><span class="rq-known" style="width: 90%"><span class="rq-done" style="width: 94%"></span></span><span class="rq-unknown" style="width: 10%"></span></span> | `if`, `while`, `for`, `match`, `break`/`continue` | none known |
| 4 Data structures | Proven <span class="rq-build rq-inline" role="img" aria-label="Proven"><span class="rq-known" style="width: 90%"><span class="rq-done" style="width: 94%"></span></span><span class="rq-unknown" style="width: 10%"></span></span> | structs, enums, lists, maps, sets, arrays; the collections offer one surface, `BTreeMap::entry` among it ([ADR-collections-v4](specification/adr/adr-collections-v4.md)) | none known |
| 5 Functions and arguments | Proven <span class="rq-build rq-inline" role="img" aria-label="Proven"><span class="rq-known" style="width: 90%"><span class="rq-done" style="width: 94%"></span></span><span class="rq-unknown" style="width: 10%"></span></span> | `Subject ; Config`, lambdas, inferred `sync`; a parameter says `keep` or `mut`, a plain one is lent, `self` is lent and `keep self` consumes, a lent or `mut` `Array[T]` takes a piece of a list, several lent parameters in one result and enum variants that hold a view ([ADR-views-v5](specification/adr/adr-views-v5.md)); views-3 is built | none known |
| 6 Memory and ownership | Partial, **highest risk** <span class="rq-build rq-inline" role="img" aria-label="Partial"><span class="rq-known" style="width: 75%"><span class="rq-done" style="width: 60%"></span></span><span class="rq-unknown" style="width: 25%"></span></span> | views that outlive their buffer with no annotation (the tether, [ADR-tether-v1](specification/adr/adr-tether-v1.md)), text tiers, `mut` parameters and views ([ADR-views-v5](specification/adr/adr-views-v5.md) D18-D23); views inferred for fields and results, and the migration that drops `ref` ([ADR-views-v5](specification/adr/adr-views-v5.md)); a struct that hands out views of text it read; each task's memory in a block of its own, and a full block ends only that task with `task::OverBudget`; a value handed over counts against its receiver, and a value put into a shared value against that value ([ADR-327](specification/adr/adr-327.md) D9); `nikaia check --sharing` names where a handle to shared data is duplicated or moved | most class-3 defects live here; the rest of the memory budgets ("ADR-327 D4-D11: memory budgets per task and per shared value", [#490](https://github.com/Nikaia-Foundation/Nikaia/issues/490), in progress) |
| 7 Error handling | Proven <span class="rq-build rq-inline" role="img" aria-label="Proven"><span class="rq-known" style="width: 90%"><span class="rq-done" style="width: 94%"></span></span><span class="rq-unknown" style="width: 10%"></span></span> | `throws` with typed sets, `catch`, errors that keep their site | error sets closed at every `catch` and a code parameter's failures per call ([ADR-error-sets-1](specification/adr/adr-error-sets-1.md), specified, "Error sets are closed at every catch…: build the rest", [#625](https://github.com/Nikaia-Foundation/Nikaia/issues/625)) |
| 8 Concurrency | Built <span class="rq-build rq-inline" role="img" aria-label="Built"><span class="rq-known" style="width: 85%"><span class="rq-done" style="width: 80%"></span></span><span class="rq-unknown" style="width: 15%"></span></span> | `async e`, `async(deferred)`, groups, handles that carry their task's errors to the `join`, and the free task, with `limit:`, `within:` and `admission:` ([ADR-async-v7](specification/adr/adr-async-v7.md)); a task's fallback receives `task::OverBudget` or `task::Crashed` | what happens to an error no one waits for ("Unjoined tasks", [#605](https://github.com/Nikaia-Foundation/Nikaia/issues/605), blocked) |
| 9 Project organisation | Built <span class="rq-build rq-inline" role="img" aria-label="Built"><span class="rq-known" style="width: 85%"><span class="rq-done" style="width: 82%"></span></span><span class="rq-unknown" style="width: 15%"></span></span> | modules, `pub`, packages by path and from a Git repository at a fixed revision (`git =` with `rev`) | a registry of Nikaia's own, decided on December 22, 2026 ([ADR-registry-v2](specification/adr/adr-registry-v2.md)) and not built: "The registry's index file" ([#4609](https://github.com/Nikaia-Foundation/Nikaia/issues/4609)), `nikaia registry check` ([#4610](https://github.com/Nikaia-Foundation/Nikaia/issues/4610)), `nikaia publish` ([#4611](https://github.com/Nikaia-Foundation/Nikaia/issues/4611)), "The index repository's workflows" ([#4612](https://github.com/Nikaia-Foundation/Nikaia/issues/4612)) and the package pages with `nikaia search` ([#4613](https://github.com/Nikaia-Foundation/Nikaia/issues/4613)); until then a dependency by version is looked up on crates.io |
| **Part II** | | | |
| 10 Metaprogramming | Proven <span class="rq-build rq-inline" role="img" aria-label="Proven"><span class="rq-known" style="width: 90%"><span class="rq-done" style="width: 94%"></span></span><span class="rq-unknown" style="width: 10%"></span></span> | grammars and `dsl` blocks, used by the `json` and `yaml` packages and the HTTP parser; build-time evaluation; no macros, on purpose ([ADR-298](specification/adr/adr-298.md)) | a typed grammar entry called from another file of the package ([#3583](https://github.com/Nikaia-Foundation/Nikaia/issues/3583), in progress); how a typed grammar entry meets a type with a text form of its own ([#1020](https://github.com/Nikaia-Foundation/Nikaia/issues/1020), decision); grammar defects [#1001](https://github.com/Nikaia-Foundation/Nikaia/issues/1001), [#1004](https://github.com/Nikaia-Foundation/Nikaia/issues/1004) (decision); streaming a grammar's input one item at a time (official package `yaml`, [#928](https://github.com/Nikaia-Foundation/Nikaia/issues/928)) |
| 11 Running code at once | Built <span class="rq-build rq-inline" role="img" aria-label="Built"><span class="rq-known" style="width: 85%"><span class="rq-done" style="width: 82%"></span></span><span class="rq-unknown" style="width: 15%"></span></span> | the same source on one thread or on a pool (`user_parallelism`), implicit pausing, `par_iter` with `limit:`, `within:` and `admission:`, the free task `async(detached)` | none known |
| 12 Thread safety | Partial <span class="rq-build rq-inline" role="img" aria-label="Partial"><span class="rq-known" style="width: 75%"><span class="rq-done" style="width: 60%"></span></span><span class="rq-unknown" style="width: 25%"></span></span> | `Shared`/`Locked`, `access_all`, no lock held across a pause (`NK2202`), no lock taken inside a lock (`NK2203`) | none known |
| **Part III** | | | |
| 13 Toolchain | Built <span class="rq-build rq-inline" role="img" aria-label="Built"><span class="rq-known" style="width: 85%"><span class="rq-done" style="width: 82%"></span></span><span class="rq-unknown" style="width: 15%"></span></span> | `build`, `run`, `check`, `test`, `fmt` ([ADR-337](specification/adr/adr-337.md)), `describe`, `bind`, content-keyed cache; `lsp`, which shows the checker's messages and goes to a definition | `nikaia doc`; completion in the language server ([#103](https://github.com/Nikaia-Foundation/Nikaia/issues/103)) |
| 14 Testing and quality | Proven <span class="rq-build rq-inline" role="img" aria-label="Proven"><span class="rq-known" style="width: 90%"><span class="rq-done" style="width: 94%"></span></span><span class="rq-unknown" style="width: 10%"></span></span> | `test` blocks, output tests, `assert` proved while building (an unproved one refuses the program unless `unproved-claims = "warn"`, [ADR-contracts-v1](specification/adr/adr-contracts-v1.md)), contracts across packages; an index, overflow or division the prover does not prove is a warning (`unproved-checks`, `NK1316`); the prover has a solver of its own, with bit-vectors and a SAT core whose proofs an outside checker (Carcara) checks; `nikaia test --kani` proves the unsafe crates with Kani ([ADR-proof-kani-v1](specification/adr/adr-proof-kani-v1.md)); what the prover reaches is on [Research questions: the prover](../research/prover/) | tests of several files ([#926](https://github.com/Nikaia-Foundation/Nikaia/issues/926)); facts about data, steps 2-3 ([#798](https://github.com/Nikaia-Foundation/Nikaia/issues/798)); refusing what is not proved by default ("Strict by default", [#3206](https://github.com/Nikaia-Foundation/Nikaia/issues/3206), decision) |
| 15 Interoperability | Partial <span class="rq-build rq-inline" role="img" aria-label="Partial"><span class="rq-known" style="width: 75%"><span class="rq-done" style="width: 60%"></span></span><span class="rq-unknown" style="width: 25%"></span></span> | calling C (`extern`, libraries from `nikaia.toml`), calling a described Rust crate, a C library built from a package, Python and Node bindings ([ADR-284](specification/adr/adr-284.md)), a package as a Rust library; a WebAssembly library with its `.js` and `.d.ts` from `nikaia bind js` ([guide](../guide/web-library.md)); a program links its C runtime statically ([ADR-static-link-v1](specification/adr/adr-static-link-v1.md)) | bare metal ([ADR-119](specification/adr/adr-119.md)); a WebAssembly program as the same entry point ([#111](https://github.com/Nikaia-Foundation/Nikaia/issues/111)) and file calls in the browser ([#4406](https://github.com/Nikaia-Foundation/Nikaia/issues/4406)), both blocked; a Rust export of a package for crates.io ([#3661](https://github.com/Nikaia-Foundation/Nikaia/issues/3661), decision) |
| 16 Hardware instructions | Partial <span class="rq-build rq-inline" role="img" aria-label="Partial"><span class="rq-known" style="width: 75%"><span class="rq-done" style="width: 60%"></span></span><span class="rq-unknown" style="width: 25%"></span></span> | vectors in `std::simd` | the rest of [ADR-371](specification/adr/adr-371.md) ([#755](https://github.com/Nikaia-Foundation/Nikaia/issues/755), decision); measuring named wide operations ([#876](https://github.com/Nikaia-Foundation/Nikaia/issues/876)) |
| 17 Standard library and packages | Partial <span class="rq-build rq-inline" role="img" aria-label="Partial"><span class="rq-known" style="width: 75%"><span class="rq-done" style="width: 60%"></span></span><span class="rq-unknown" style="width: 25%"></span></span> | text, collections, files, I/O, sockets, processes, `std::regex` ([ADR-regex-v2](specification/adr/adr-regex-v2.md)), an HTTP/1.1 server that takes many connections at once and times out slow and quiet clients ([ADR-net-serve-v1](specification/adr/adr-net-serve-v1.md)) and speaks TLS through `rustls`; the packages `json`, `db` (the database protocol) and `yaml` ([ADR-yaml-1](specification/adr/adr-yaml-1.md), in progress) | the `toml` package ([#4619](https://github.com/Nikaia-Foundation/Nikaia/issues/4619), in progress); `std::net` over one system call per primitive ([#4136](https://github.com/Nikaia-Foundation/Nikaia/issues/4136)); SQL checked while building, over the package `db` ([ADR-database-v2](specification/adr/adr-database-v2.md)); HTTP/2; entries the toolchain's move needs ([#922](https://github.com/Nikaia-Foundation/Nikaia/issues/922)) |

### The walls you will hit

| You try to... | What happens |
| :--- | :--- |
| depend on a Nikaia package | works by path, and from a Git repository with `git` and `rev`; by version waits for the registry of Nikaia's own ([ADR-registry-v2](specification/adr/adr-registry-v2.md)), decided and not built |
| use a crate from crates.io | works after `nikaia describe <crate>`, whose output you review and commit |
| get completion or generated docs | not yet: `nikaia lsp` shows the checker's messages and goes to a definition, completion is to come ([#103](https://github.com/Nikaia-Foundation/Nikaia/issues/103)); no `nikaia doc`; [`editors/vscode`](../editors/) highlights syntax |
| talk to a database | only through its C library, as [`examples/sqlite`](../examples/sqlite/) does; the package `db` holds the database protocol, SQL checked while building is to come |
| serve many connections at once | works, with deadlines for slow and quiet clients and HTTPS; HTTP/2 not yet |
| write the new `async` | works ([ADR-async-v7](specification/adr/adr-async-v7.md)) |
| find a function you expect in `std` | sometimes missing; a missing entry is worth an issue |

Some errors still arrive in `rustc`'s words (class 3 above), pointed at your
`.nika` line.

## What comes next

The order is set by the score in [`priorities.md`](priorities.md). The page
promises no dates.

**Done since the last version of this page** (0.0.1449, November 19, 2026):
views-3 and the round "the specification first" (owner, 2026-11-03,
[#1214](https://github.com/Nikaia-Foundation/Nikaia/issues/1214)); the new `async` ([ADR-async-v7](specification/adr/adr-async-v7.md)),
where a task's fallback receives `task::OverBudget` or `task::Crashed`;
WebAssembly libraries; static linking of the C runtime
([ADR-static-link-v1](specification/adr/adr-static-link-v1.md)); dependencies
from a Git repository at a fixed revision; a fold's counters proved from its
input ([ADR-367](specification/adr/adr-367.md)); a
prover that works on one graph of the package
([ADR-prover-graph-v1](specification/adr/adr-prover-graph-v1.md)) and has a
solver of its own, with bit-vectors and a SAT core whose proofs are checked
from outside; and the decision for a registry of Nikaia's own
([ADR-registry-v2](specification/adr/adr-registry-v2.md)).

**Being built now:**

* "The `toml` package: `toml::read[T]` and `toml::write[T]` outside the
  compiler" ([#4619](https://github.com/Nikaia-Foundation/Nikaia/issues/4619)), and "A typed grammar entry `G::read[T]` is refused
  when called from another file of the package" ([#3583](https://github.com/Nikaia-Foundation/Nikaia/issues/3583)).
* **Safety under load**: "ADR-327 D4-D11: memory budgets per task and per
  shared value" ([#490](https://github.com/Nikaia-Foundation/Nikaia/issues/490); the task block, `task::OverBudget` and counting a
  handed-over value against its receiver are built).
* **Memory without a collector, decided at compile time**: the target is that a
  dead value's memory is reused where it lies, what lives and dies together is
  freed at once, a value still in use is pointed at rather than copied, and a
  recursion does not end the program, with no count tested at run time. 6 of its
  22 parts are built; being built now are "A boxed child put back unchanged into
  the rebuilt node keeps its box" ([#4763](https://github.com/Nikaia-Foundation/Nikaia/issues/4763)), "A tree whose nodes carry a
  scalar variable is not walked at its turn's end" ([#4777](https://github.com/Nikaia-Foundation/Nikaia/issues/4777)), "A named list
  that is walked only once is not built" ([#4770](https://github.com/Nikaia-Foundation/Nikaia/issues/4770)), "A recursive call inside
  the returned constructor, and a plain `return f(x)`, run in constant stack"
  ([#4761](https://github.com/Nikaia-Foundation/Nikaia/issues/4761)) and "A recursion never ends the program" ([#4786](https://github.com/Nikaia-Foundation/Nikaia/issues/4786)). Every part
  and the measurements, losses included, are on the
  [memory page](https://nikaia-lang.org/fast/no-garbage-collector.html).
* **Safety against outside data** (safety lane): an index, a divisor or an
  overflow that data from outside reaches is proved or refused, `NK1302` and
  `NK1303` ([ADR-prover-refusals-v1](specification/adr/adr-prover-refusals-v1.md)).
  A request, a file, standard input, the command line and the environment
  count as outside data ([ADR-397](specification/adr/adr-397.md), `NK1202`);
  which sources the operator trusts is written only under `[trust]` in the
  manifest, an option in the code is refused (`NK1109`,
  [ADR-trust-v1](specification/adr/adr-trust-v1.md)). Text from outside
  reaches the log escaped. Raw sinks are built
  ([ADR-raw-sinks-1](specification/adr/adr-raw-sinks-1.md)): data from outside
  that reaches `db::raw`, `html::Raw`, a root, a name joined under one, a path
  under `fs::Root::Anywhere`, the program `process::run` starts or the start
  of one of its arguments needs a guard that proves the precondition, or an
  `[allow]` key in the manifest, else `NK1308`; the check follows the data into
  called functions, lists and a library's public parameters, a library's own
  `[allow]` does not count (`NK1309`), `std` starts no shell (`NK1314`), and
  `db::raw` and `html::Raw` check again while the program runs. A dependency's
  build-time code runs only where its shipped ledger matches its sources
  (`NK1152`). The platform calls under `std.contracts` are trusted, not proved
  ([ADR-platform-layer-v1](specification/adr/adr-platform-layer-v1.md)).
  Open, each waiting for another step: "The raw path sink check (NK1308) is
  switched from warn to deny" ([#2332](https://github.com/Nikaia-Foundation/Nikaia/issues/2332)), after "No raw sink refuses data
  from outside the program today" ([#2242](https://github.com/Nikaia-Foundation/Nikaia/issues/2242)) and "The compiler, scripts and
  packages pass the raw path sink check by proof, not trusted" ([#2302](https://github.com/Nikaia-Foundation/Nikaia/issues/2302));
  "The compiler's build writes and outer record proved below their roots, its
  manifest beside the sources" ([#2460](https://github.com/Nikaia-Foundation/Nikaia/issues/2460)); "Build ADR-raw-sinks-1 D19: a
  shell or interpreter named as the program of process::run is a raw sink"
  ([#2723](https://github.com/Nikaia-Foundation/Nikaia/issues/2723)); "The compiler reads TOML into a declared struct through a
  grammar" ([#2602](https://github.com/Nikaia-Foundation/Nikaia/issues/2602)); and the schema check of the database package
  ([ADR-database-v2](specification/adr/adr-database-v2.md)).
* **Compiler defects** a move or a package runs into are fixed as they are met.

**Next, decided or waiting for a decision:**

* The registry ([ADR-registry-v2](specification/adr/adr-registry-v2.md)): "The
  registry's index file" ([#4609](https://github.com/Nikaia-Foundation/Nikaia/issues/4609)), "`nikaia registry check`" ([#4610](https://github.com/Nikaia-Foundation/Nikaia/issues/4610)),
  "`nikaia publish`" ([#4611](https://github.com/Nikaia-Foundation/Nikaia/issues/4611)), "The index repository's workflows"
  ([#4612](https://github.com/Nikaia-Foundation/Nikaia/issues/4612)) and "packages.nikaia-lang.org: a page per package, search, and
  `nikaia search`" ([#4613](https://github.com/Nikaia-Foundation/Nikaia/issues/4613)).
* "Strict by default: an index, overflow or division the compiler does not
  prove is refused" ([#3206](https://github.com/Nikaia-Foundation/Nikaia/issues/3206), decision), and "The bounds prover asks the
  solver site by site" ([#4012](https://github.com/Nikaia-Foundation/Nikaia/issues/4012), decision).
* "Nikaia warnings are fatal in the gate, as -D warnings is for Rust"
  ([#4269](https://github.com/Nikaia-Foundation/Nikaia/issues/4269)), after "The repository holds no Nikaia warning, so the gate can
  deny them" ([#4360](https://github.com/Nikaia-Foundation/Nikaia/issues/4360)).
* Decisions open with the owner: "Decision: how a typed grammar entry meets a
  type with a text form of its own" ([#1020](https://github.com/Nikaia-Foundation/Nikaia/issues/1020)), "Decision: constant time for
  secret values in Nikaia code (prerequisite of a TLS in Nikaia)" ([#3447](https://github.com/Nikaia-Foundation/Nikaia/issues/3447))
  and "Decision: dropping, cloning or comparing a long list of a recursive
  type overflows the stack" ([#4595](https://github.com/Nikaia-Foundation/Nikaia/issues/4595)).
* **Self-hosting** (owner, 2026-10-27): until the compiler holds no logic in
  Rust, every round moves code into Nikaia, largest files first: "Stage 1:
  `main`'s pipeline (read, check, lower) runs Nikaia end to end" ([#125](https://github.com/Nikaia-Foundation/Nikaia/issues/125))
  and "the compiler's own grammar (`parser/mod.rs`) moves to Nikaia" after the grammar language gets `span(p)`, `here` and `same_line` ([ADR-grammar-syntax-v1](specification/adr/adr-grammar-syntax-v1.md)) ([#557](https://github.com/Nikaia-Foundation/Nikaia/issues/557),
  decision). The road: [`bootstrap.md`](bootstrap.md),
  [`selfhosting-plan.md`](selfhosting-plan.md) and the issues.
* **The `yaml` package**, also as a drop-in Rust crate, with streaming input
  ("Official package `yaml`", [#928](https://github.com/Nikaia-Foundation/Nikaia/issues/928)).
* **Research alongside**: how much the prover proves without invariants
  written by the programmer, and how far proofs carry a program towards the
  speed of the fastest code while it stays safe. The questions, the evidence
  and where each stands are on [Research questions](../research/).
* **Later, decided and not scheduled**: bare metal, `nikaia doc`, completion
  in the language server ("LSP server", [#103](https://github.com/Nikaia-Foundation/Nikaia/issues/103)), HTTP/2, SQL checked while
  building.

Every design decision is argued in an [ADR](specification/adr/README.md) and
accepted by a human. The history of each change is in the
[CHANGELOG](../CHANGELOG.md).
