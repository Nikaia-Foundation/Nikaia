# Nikaia Language Specification
**Part III: Tooling, Ecosystem & Interoperability**
**Version:** 0.0.1869 (Draft)
**Date:** 2027-01-02

---

## Chapter 13: The Toolchain (CLI)

Nikaia provides one command-line interface, `nikaia`. It builds and runs a project, manages its dependencies, formats its source and runs its tests.

**Prerequisites.** A Nikaia installation requires a **stable** Rust toolchain and nothing else. The compiler emits stable Rust and hands it to `cargo`. It uses no unstable compiler feature and no `-Z` flag. A Nikaia installation, `std` and the emitted Rust require Rust **1.96 or newer**, measured by hand while the CI job that measures it is switched off. The emitted Rust is Edition 2024 ([ADR-305](adr/adr-305.md)). The compiler writes that number as `rust-version` into every generated `Cargo.toml` and compares it with `rustc --version` before `cargo` runs. An older toolchain is refused before the backend runs.

### 13.1. Project Structure
`nikaia new my_project` writes a new directory, and refuses one that exists and is not empty: `nikaia.toml` with `name` and `version` only, `src/main.nika` printing `Hello, Nikaia!`, `tests/main.stdout` holding that line, and a `.gitignore` naming `target/`. A project holds:

* `nikaia.toml`: the **manifest**. It describes the project, its authors and its dependencies.
* `nikaia.lock`: the **lockfile**. It records everything that determines the build and is also the **cache key**.
    * **Asset hashing:** where a grammar reads an external file (`asset("schema.sql")`), the compiler records the file's SHA256 hash here. The read itself is permitted by an allowlist file put in effect with `--allow-read-from-list=…` (Part II 10.2, [ADR-310](adr/adr-310.md)); the lockfile records it after the fact. A build given no allowlist reads nothing at compile time.
    * **Source hashing:** the SHA256 of each `.nika` source that took part. Every file is still parsed, once, because the parse is what says which files the program is; where none changed, the checks, the expansion, the lowering and the inference are served from the cache ([ADR-286](adr/adr-286.md) D8).
    * **Resolved versions:** the exact dependency versions, the toolchain version used, and the Nikaia compiler's own version. The compiler's version is part of the key. The dependency versions are recorded without being hashed into the key; Cargo's own fingerprinting covers them.
    * **Declaration and record:** `nikaia.toml` states what the project requires; `nikaia.lock` records what was resolved and used.
    * **Not in the lockfile:** the build options of Part I 1.2, `opt-level` and the backend. They are hashed into the cache key and never written.
    * **Incremental builds:** where the hashes on disk are unchanged, the compiler skips re-processing and reuses the artifact from the content-addressed store under `target/nikaia/cache/`. The store is git-ignored. The lockfile holds inputs and the store holds outputs. Keys are per translation unit, so one changed asset invalidates that unit and not the project.
* `nikaia.contracts`: the **borrow contract ledger**. It is generated and committed like the lockfile. It records the borrow contracts the compiler inferred for the program's functions and the tether relationships of its structs. It is an incremental-build cache and the basis of the compiler's contract-change diagnostics (13.5).
* `nikaia.proofs`: the **proof file** ([ADR-270](adr/adr-270.md) D4, D19-D23). It is generated and committed like the lockfile. It holds one entry per query the prover asks: the SHA-256 of the query in normal form and its answer - `proved` with its certificate, `refuted` with its model, or `unknown`. A loop's invariant ([ADR-prover-loops-v1](adr/adr-prover-loops-v1.md) D4) is an entry of its own, under the SHA-256 of the loop's place: `invariant`, the place as `file:line:column`, and its parts joined by `;`, each the strategy that found it and the term (`closed-forms=eq(total,mul(2,i))`), with `|` between the invariants of a loop the prover states more than once; a build reads it and only checks it with the three queries. Every entry is checked when read, so a wrong entry is ignored, never believed. A build uses only what the file holds; the solver's search, which may be timed, parallel and cached, only adds to it. Long certificates live in `nikaia.proofs.d/`.
* `src/`: the source. A source file is at most 4 GiB; a longer one is refused where it is read ([ADR-294](adr/adr-294.md) D7).
    * `main.nika`: the entry point.

### 13.2. Core Commands
* `nikaia build`: compiles the project. Without `--release`, the program's own crates are compiled with the target's `[build.<target>]` table (13.3) where the project has one, and otherwise unoptimised, at opt-level 0: quick to build, slow to run. `--release` compiles them with that table where there is one, and otherwise at `opt-level = 3`. `std` is compiled optimised either way ([ADR-002](adr/adr-002.md) D7). The switch changes nothing a program means; the compiled `std` and the program are kept per table, so a build with it and one without do not replace each other's.
* `nikaia run`: compiles and executes. `nikaia run <file>.nika` compiles and executes one file, and everything after the file is the program's arguments: `nikaia run f.nika a -v b`. A switch of `nikaia run` stands before the file. A file whose first two bytes are `#!` has its first line skipped (the line still counts); only the file that holds `main` may carry one, so `#!/usr/bin/env -S nikaia run` makes the file a command. Inside a project the file has to be that project's entry point. Outside any project it is built as a project of its own, kept in the user's cache directory and keyed on the file's path, through the same Cargo workspace `nikaia build` makes. The interpreter is not what `run` uses. `nikaia run --release` builds as `nikaia build --release` does, a file outside any project included: `nikaia run --release f.nika` builds `f.nika` at `opt-level = 3`. A run without it builds as `nikaia build` does.
* `nikaia test`: runs the package's `test` blocks, each in a process of its own, and its output tests, `tests/NAME.stdout` (14.1). `--both-settings` runs each at `user-pool = 1` and at the default `user-pool` (13.3b); `--filter TEXT` runs only the tests whose name holds `TEXT`, and given more than once, the ones that hold any of them. `--known` runs the known defects of `tests/known/` instead and moves each that passes into `tests/` (14.1).
* `nikaia bench`: runs performance benchmarks.
* `nikaia fmt`: formats the package's `.nika` files in place, in one style that nothing configures: one tab per level and nothing aligned, `{` at the end of the line, a line broken at 100 columns (a tab counts four) with a trailing `,` where a list is broken, at most one blank line in a row. A file indented with spaces is read like any other and written back with tabs. Every comment stays where it was, a `dsl` block's body is kept as written, and what the file lowers to does not change. `--check` writes nothing and fails where a file would change.
* `nikaia describe <crate>`: writes the draft ledger for a Rust crate the program calls, from the crate's own `pub` signatures (15.2). `<crate>` is the name a program writes after `use` (`low_bits` for the manifest key `low-bits`); a manifest key that differs from it is refused, and the refusal names the word to write. `--project` names the project directory. The default walks up from the working directory to the nearest `nikaia.toml`.
* `nikaia bind <language>`: writes a binding for a library build from the ledger: `python` over `ctypes`, `node` as an N-API module, `java` over `java.lang.foreign` (Java 22 or later), `js` for a WebAssembly build (15.1). `--features a,b` binds those features of `[features]` and the core, and the default is `default` (13.3, [ADR-393](adr/adr-393.md) D5).
* `nikaia lower-std`: re-lowers `std`'s Nikaia half (13.2b).
* `nikaia tasks <PID>`: prints the tasks of the running program `<PID>`, built with `task-view = "yes"` (13.3): it sends the program `SIGQUIT`, waits at most five seconds for the dump the program writes to `nikaia-tasks-<PID>.txt` in the temporary directory, and prints it. The program keeps running ([ADR-tasks-view-v1](adr/adr-tasks-view-v1.md) D5).
* `nikaia prove --propose`: hands each loop problem the build left open to the proposers `[prove]` names (13.3), checks every invariant they answer with, and writes those that pass to `nikaia.proofs` (14.2, [ADR-prover-loops-v1](adr/adr-prover-loops-v1.md) D6). No other command runs a proposer.

Four commands take a single `.nika` file:

* `nikaia lower <file>.nika`: lowers the file to Rust and stops. It writes `<file>.rs`, or the path `--output` names, and the ledger beside it (13.5). It does not call `rustc`.
* `nikaia check <file>.nika`: reports the checker's findings and exits non-zero when the file is refused. Nothing is written and nothing is compiled; the build cache is not used, so every finding is reported.
* `nikaia interpret <file>.nika`: runs the file in the interpreter. Nothing is written and nothing is compiled.
* `nikaia explain <file>.nika`: reads `rustc --error-format=json` on stdin and reports each message against the `.nika` source instead of the emitted Rust.

A file inside a project is a file of that project: the nearest `nikaia.toml` above it decides its `[build]` settings and its dependencies, exactly as `nikaia build` reads them. A file outside any project is standalone. It has the default settings and the command-line switches, and no dependencies but the official packages its `use` lines name (17.3).

**Warnings denied.** `--deny-warnings` on `nikaia build`, `run`, `test`, `check` and `lower-std` makes every warning of the checker (each code of Appendix C.3 marked a warning) an error, as `-D warnings` does for Rust: the warning keeps its code, its text and its help, gains a note naming the switch, and the run fails with the tally of a refused program. The switch sets the environment variable `NIKAIA_DENY_WARNINGS=1` for the run and every run it starts, so a build's nested compiler and a test's own `nikaia` deny warnings too; the variable alone does the same. `nikaia test` does not deny the warnings of a test program whose standard error a `NAME.stderr` or `NAME.stops` pins (14.1), since that file names every warning its build says, and it runs each test program, and each report check, without the variable. A cached build or lowering that warned is built again under the switch, so nothing it would refuse is replayed. A warning measured against a committed ledger (13.5) is refused before a build writes that ledger, the program's own and each Nikaia package's whose ledger the build writes, so the next run is refused too until the change is acknowledged.

**Backends.** `nikaia build`, `nikaia run` and `nikaia lower` compile through the `rust` backend. It is the only code generator, and it is part of every installation. `nikaia interpret` runs a program instead of producing one. There is no `--backend` switch: each command says which job is asked.

### 13.2b. Where `std` Comes From (the Sysroot)

`std` is not resolved by a registry and is not a `type = "rust"` dependency (13.3). A generated project depends on it by path into a **sysroot**: a directory that travels with the compiler and holds `std`'s sources. `NIKAIA_SYSROOT` names the sysroot. By default it is the source tree the compiler was built from.

* **`std` ships as sources, with its Nikaia half already lowered.** The parts of `std` written in Nikaia are lowered to Rust at release time, and the `.rs` sits beside the `.nika` it came from; the toolchain's own Nikaia, the crate `crates/nikaia-compiler` beside `std` (#3660), is one package lowered into one `lowered.rs` ([ADR-294](adr/adr-294.md) D18), at no setting of its own ([ADR-threads-v3](adr/adr-threads-v3.md) D5); `std`'s own modules lower the same at every build option. Building `std` needs only `rustc`; the compiler is not in a project's build graph. `nikaia lower-std` re-lowers it by invoking the compiler binary.
* **The toolchain's own packages carry a manifest like any project** (#1976). The compiler's crate (`nikaia-compiler/src`), `std`'s `src/runtime` and the parser generator's `runtime` (`packages/parser-generator/runtime`, a module of `std`) each hold a `nikaia.toml` beside their files, and `nikaia lower-std` reads it as every command reads a project's: its `[dependencies]` (a Nikaia package by `path`, lowered first into `lowered/<name>/`) and what its `[package]` says the package is. Two `[package]` keys are only for these packages. `within = "std"` makes it a part of `std`: it reaches `std`'s helpers and unpublished modules, and `assume` is refused in it (any other value is refused). `described = "<path>"` names a ledger of the Rust its files call (15.2), relative to the manifest; the package is checked against it too, and its names win a collision with `std`'s. A missing file is refused with the manifest's name. `nikaia check`, `fix` and an editor read the same manifest, so a file of these packages checks alone as `lower-std` checks it, with no flag and no path of its own; a subdirectory such as `lowered/` is no part of the package, whose files are those of one directory ([ADR-286](adr/adr-286.md) D1), which `[directories] "lowered" = "ignore"` says.
* **`std` is compiled once per machine, not once per project.** The compiled `std` lives in the user's cache directory, in an entry keyed by the toolchain, the `target`, the codegen flags of 13.3's `[build.<target>]` table, the CPU level (`--cpu`; for `native` the CPU found) and the `reentrancy-check` switch. The runtime parts a program reaches (the user's pool, readiness, timers, admission) are no dimension of that key: the `fn main` the emitter writes installs them, and the linker drops the rest ([ADR-threads-v3](adr/adr-threads-v3.md) D9). A program built there is lowered again when another compiler builds it. A program built there is removed from it by the next build once its project directory is gone. Two builds that differ in any of those keep their own entry. `NIKAIA_CACHE_DIR` moves the cache. `CARGO_TARGET_DIR` disables it. The user cache is bounded by its size alone: `NIKAIA_CACHE_LIMIT` is the bound, in bytes or a number followed by `K`, `M`, `G` or `T` (powers of 1024), 8 GiB when unset or not a size, and `0` means no bound. Each build or run records the last use of every entry it uses (compiled `std`, build-time code, grammar parsers, a file run on its own). After a build adds an entry, while the cache is above the bound, the entry whose last use is the oldest is removed, whatever its age; an entry a running build uses is never removed. A removed entry is rebuilt on its next use. `nikaia cache prune` runs the same pass and prints each entry it removed; `nikaia cache clean` empties the cache. The program built there is the project's own in `target/nikaia/bin/<name>`, as is one built in the directory `CARGO_TARGET_DIR` names, and two projects of one name built at the same time each get their own.
* **The newest three entries are kept; idle entries below that are removed.** Each entry is a whole Cargo target directory. A tree written to within the hour is never removed.
* **How many threads run the user's code is not one of those keys.** It is `user-pool` (13.3b), a value `std`'s runtime is started with, never a compile-time condition. One compiled `std` serves every number.
* **Nothing in `std`'s Nikaia half may lower differently per build option.** The Nikaia half is lowered at one value of every build option. A `Shared` or a `Locked` in it is allowed: its types and functions that hold a count or a lock take the representation as a type parameter, and `rustc` instantiates them in the program's crate with the representation the crossing analysis picks per value at the program's use, so the compiled `std` in the cache stays one per machine ([ADR-threads-v3](adr/adr-threads-v3.md) D5). The toolchain lowers every module at each value of the options that reach it; the bytes must agree, and a difference fails the toolchain's own build. *Note (2026-12-01): the rule that ruled `Shared` and `Locked` out of this half, since their count followed the build option `user-parallelism`, is reworded by [ADR-threads-v3](adr/adr-threads-v3.md) D5; the option is removed.*
* **`std`'s ledger travels inside the compiler.** `std.contracts` (13.5) is part of the compiler, not of the sysroot copy it is read from.
* **The tools below read no configuration from the project** ([ADR-325](adr/adr-325.md)). Cargo, `rustc` and every tool rustup starts are started in a directory of the compiler's own under the cache, outside the project's tree, so a `.cargo/config.toml` or `rust-toolchain.toml` in a project is never read. What they need to be told, the compiler writes there from `nikaia.toml`. The user's `CARGO_HOME`, environment and rustup default still apply.
* **Build-time code links against the package's dependencies dynamically** (Part II 10.2, [ADR-321](adr/adr-321.md)). Beside the package the build generates one crate naming `std` and every Nikaia dependency a `comptime` may reach, built as a dynamic library from the dependencies already compiled for the program, which are not built again for it. The library holds the packages' Nikaia code and `std`, and nothing an `extern` block links or a Rust crate other than `std`'s: a package that has them is compiled for it without them, so no foreign code runs, not even when the library is loaded. A package's build-time code is one crate, compiled by `rustc` against that library and run on the machine that builds; where the target is another machine, the dependencies it reaches are built for the building machine too. The shipped program is linked statically.

### 13.3. Manifest Configuration (`nikaia.toml`)
The manifest defines the project's metadata and the build options of Part I 1.2.

**A program has a `fn main`.** `artifact` in `[build]` names what a build makes, and a program is the default. A program build, `nikaia run FILE` and `nikaia check --rustc FILE`, of a source without `fn main` is refused with `NK1351` before anything is lowered; the help names both ways out, adding `fn main()` or naming a library `artifact`. A package that other packages only `use` is checked and tested on its own (`nikaia check`, `nikaia test`) and built as part of the programs that use it.

The build options live in `[build]`. `--target` overrides `target` for a single build. `reentrancy-check` is read from the manifest. `--cpu=LEVEL` on `build`, `run` and `test` names the least CPU the program runs on, and the build may use every instruction of that level, in the program and in `std`; it has no key in the manifest ([ADR-002](adr/adr-002.md) D6). On x86-64 the levels are `x86-64` (the default), `x86-64-v2`, `x86-64-v3` and `x86-64-v4`; every target takes `native`, the CPU of the machine that builds, and a target without named levels takes only its baseline and `native`. A level the target does not have fails the build, naming the ones it has. Where the environment sets `RUSTFLAGS` or `CARGO_ENCODED_RUSTFLAGS`, those apply and the level comes after them, so `--cpu` wins over a `target-cpu` they name. A key `[build]` does not know fails the build.

`checks` says what becomes of a check the compiler proved cannot fail, as `NAME:remove` or `NAME:keep` words separated by commas ([ADR-prover-checks-v2](adr/adr-prover-checks-v2.md) D15). `remove` is the default; `keep` is what a build writes to keep the check. `--checks=NAME:keep` overrides it for a single build, and may be given more than once; a later word for a name wins. `proven-bounds-checks:remove` writes an index without its check where the compiler has proved `0 <= i < xs.len()`; `proven-overflow-checks:remove` writes a `+`, `-` or `*` of one whole-number type without its overflow check where it has proved the result stays inside that type, a `-x` where it has proved `x` is not the type's least value, and a shift `x << k` or `x >> k` where it has proved `0 <= k` and `k` below the width of `x`'s type ([ADR-prover-walk-v1](adr/adr-prover-walk-v1.md) D6, [ADR-prover-stated-facts-v1](adr/adr-prover-stated-facts-v1.md) D5). Every build asks an index's, an overflow's or a shift's check that reads a name a loop changes, and that is left open without the loop, once more through the loop's invariant, as an `assert` is asked (14.2, [ADR-prover-loops-v1](adr/adr-prover-loops-v1.md) D10, D14); the search runs once, and its invariant is an entry of `nikaia.proofs` that later builds only check ([ADR-270](adr/adr-270.md) D4). The word `prove-through-loops`, which once chose this, is refused, naming ADR-prover-loops-v1 D14. `optimization` names optimizations that change nothing a program means, as `NAME:on` or `NAME:off` words separated by commas; `--optimization=NAME:on` overrides it for a single build, as `--checks` does. In every build a whole-number field of the elements of a list a loop writes through an index is one summary for all its elements: a write to one element widens the summary rather than replacing it, and the summary is related to the loop's counters, as `count <= rows` and `|sum| <= K * count` where each turn adds at most 1 to `count` and at most `K` to `sum` ([ADR-prover-loops-v1](adr/adr-prover-loops-v1.md) D11). `skip-free-at-exit:on` leaves the memory `main` still holds at its end to the operating system: from the end of `main`'s last statement until the drain, each value still dies and its `Drop` and cleanup run, but its memory is not freed (17.1, [ADR-348](adr/adr-348.md)). `proven-bounds-checks` and `proven-overflow-checks` are `remove` unless the build says `keep` ([ADR-prover-checks-v2](adr/adr-prover-checks-v2.md) D11, D15), `skip-free-at-exit` is `off` unless it says `on`. The words `remove-bounds-checks` and `remove-overflow-checks` that once chose this under `optimization` are refused, naming the `checks` word that replaces them. `checks` chooses only what is written; what is proved is the same in every build. A proof reads what every write into a local list puts in it as a bound on its values, `x % n` as below `n`, the length a loop that pushes once per turn leaves, and the length of a list, text, map or set whose elements take space as below 2^60; every length, and the number of turns a `for` takes, is at most 2^63 - 1 ([ADR-prover-walk-v1](adr/adr-prover-walk-v1.md) D13); a list whose elements take no space has only the length it was built with. A grammar's action is proved like a function's body, from what its bindings matched: `x:dec[T](digit{m,n})` is a `T` in `0..=10^n - 1`, `c:digit` a `scalar` whose code is in `'0'..='9'`, and `x:digit{m,n}` text of `m` to `n` characters, each of them a digit for `for d in x.scalars`. A `scalar` converted to a whole number is in `0..=0x10FFFF`, and a call to a function whose ledger entry has `ensures` is a value of which each holds ([ADR-prover-stated-facts-v1](adr/adr-prover-stated-facts-v1.md)). An `ensures` of the form `result == null || P` speaks about an optional result: `x ?? d` is the found value, of which `P` holds, or `d`, and after `let x = e ?? return` (or `continue`, `break`, `throw`) `P` holds for `x`; `s.find(n)` and `s.rfind(n)` ensure `0 <= result` and `result + n.len() <= s.len()`, and for a text `s`, `s.bytes.len()` is `s.len()` (supervisor decision, 2026-11-12, for ADR-prover-refusals-v1 D9); the name a `for` binds to an element of a sequence whose ledger entry has `ensures_each` is a value of which each holds, `b.find_all(set; from: f)`'s `f <= s < b.len()` among them ([ADR-375](adr/adr-375.md) D5). A `fold` or `par_fold` over a grammar's input takes at most `len / max(w, 1)` steps, `len` the input's length and `w` the least number of bytes its element rule matches; a whole-number field of the accumulator that every step, the initial value included, changes by at most `k`, outside any loop, and that the merge leaves the sum of the two partial results' fields or one of them, is within `-k·steps..=k·steps`. Where `k · 2^60 / max(w, 1)` fits the field's type the field's check is proved; where only `k · len / max(w, 1)` fits below a length `L`, the input's length is compared with `L` once before the fold, and below it the step and the merge run without the field's checks. This holds only for an input whose length is known when the fold starts, text or `Bytes`, and only inside the fold: a method the step reaches keeps its checks where it is called from elsewhere ([ADR-367](adr/adr-367.md)). No check that is not proved is dropped, so a program stops at an index or an overflow where it stops with both `keep` (A.2). With `keep` a proved check is written as an unproved one is, with the language's own check, and the program's table of sites lists its place: where it fails, the program stops as a failed check of A.2 does, with a message that names the proof and the compiler as at fault; with `remove` a wrong proof is undefined behaviour ([ADR-prover-checks-v2](adr/adr-prover-checks-v2.md) D10, D14). With both `keep`, the emitted code holds no `unsafe` but the program's own ([ADR-378](adr/adr-378.md)). The level is part of the build's cache key, so a build that names neither word shares its cache with one that names both `remove`; `std` and the toolchain are lowered with the default, both `remove` ([ADR-prover-checks-v2](adr/adr-prover-checks-v2.md) D12): only their lowered code may hold the emitter's `unsafe` ([ADR-218](adr/adr-218.md) D5).

The manifest carries what the **compiler** must know. How the program behaves on the machine it runs on — the number of I/O workers, the size of the pool for user code, the I/O mechanism, the shutdown drain — is runtime configuration (13.3b), read at startup by whoever runs the program.

`environment` says who chose the environment ([ADR-397](adr/adr-397.md) D4): at `"operator"`, the default, a variable is trusted except the names a CGI host fills, and a start with more rights than the caller (setuid, setgid, file capabilities) ends before `main`; at `"untrusted"` every variable is untrusted and such a start runs. It is read from the program only, is a cache-key dimension, and `--environment=untrusted` sets it for one build.

**`[trust]`** names the sources the program's operator chose ([ADR-trust-v1](adr/adr-trust-v1.md)): `stdin = true` (standard input), `args = true` (`cli::args()` and `main`'s parameters) and `files`, which is `true` (every file read) or a list of directories, `files = ["data"]`, so that a read is trusted only under a root `fs::Root::Dir(d)` that the compiler proves lies at or below a listed directory, compared by component. A relative entry is taken against the working directory where the program runs; an entry with a `..` component, another key, or another value is a manifest error. A source named there is trusted (17.1): a claim about it is checked, not refused, and its maps may take the fast hash. An absent table trusts nothing. It is read from the program only, a dependency's is ignored, and it is a cache-key dimension; no build flag raises it. A file run with no `nikaia.toml` above it has no `[trust]`. No call takes a `trusted:` option (`NK1109`, whose help names the `[trust]` line).

`reentrancy-check` is a build option. It changes what the compiler emits and is a cache-key dimension like `target`. `refuted-claims` is one too ([ADR-contracts-v1](adr/adr-contracts-v1.md) D7): at `error`, the default, a claim the compiler shows false with values (`NK1207`, 14.2) refuses the program, and so does an index or an arithmetic operation it shows fails for a value the program reaches; at `warn` the program builds, each such claim a warning and a check where it is reached. `--refuted-claims` overrides it for a single build. It is the bypass for the day a better prover refutes what an older one built, and for that emergency only: a claim newly refuted in code is fixed in that code ([ADR-359](adr/adr-359.md) D9). `unproved-claims` is a cache-key dimension as well ([ADR-contracts-v1](adr/adr-contracts-v1.md) D30): at `error`, the default, an `assert` the compiler does not prove refuses the program (`NK1300`, 14.2), and so does an index reached by data from outside the program that it does not prove in bounds (`NK1302`, [ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md) D8), or a divisor or an overflow it does not prove safe (`NK1303`, D7); at `warn` the program builds, each such claim a warning and a check where it is reached. `--unproved-claims` overrides it for a single build. `unproved-checks` is a cache-key dimension as well ([ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md) D5): at `allow` an index, an overflow or a division the compiler does not prove builds with its check; at `warn`, the default, it builds so too, and each index a rule over a `pub` field of a `pub` type would prove, which another package may write, is a warning naming the field (`NK1316`, 14.2; [ADR-prover-found-facts-v1](adr/adr-prover-found-facts-v1.md) D3); at `error` each such site, every one `nikaia check --bounds` reports as checked, refuses the program (`NK1313`, or `NK1316` where the proof would rest on such a field, 14.2) with the walk's reason and the guard that proves it where the value arrives. `--unproved-checks` overrides it for a single build. It applies to the package built; its dependencies, `std` and the toolchain are built at `allow` (D27). `raw-sinks` is a cache-key dimension too ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D3): at `warn`, the default, data from outside the program at a raw sink that no `[allow]` key admits and the compiler does not prove is a warning (`NK1308`, 14.2) and a check where it is reached; at `error` it refuses the program. `--raw-sinks` overrides it for a single build. `task-view` is a cache-key dimension too ([ADR-tasks-view-v1](adr/adr-tasks-view-v1.md) D1), of the program and of the compiled `std`: at `no`, the default, nothing is emitted for it and the program is the one built without the key; at `yes` each task keeps a record and each pause writes its place before it (D2, D3), and the program answers `SIGQUIT` with the dump of Part II 12.9 (D4, D5). A word other than `yes` or `no` fails the build. `cleanup-deadline` is runtime configuration. It changes what a running program waits for; the compiler does not read it.

**`[allow]`** names the raw sinks a package passes data from outside the program to without a proof ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D4, D5): `untrusted-shell` (no sink yet: kept for a shell library, D9), `untrusted-sql` (`db::raw`), `untrusted-markup` (`html::Raw`), `untrusted-program` (an outside `program` of `process::command`, D10), `untrusted-option` (an argument of `process::command` whose start is outside and not proved by `process::is_operand`, D18), and for a path from outside at a file operation (D15) `untrusted-paths-read`, `untrusted-paths-write` (a write, a create, the target of a copy or a rename), `untrusted-paths-remove` (a remove, the source of a rename) and `untrusted-paths-anywhere` (every operation). A key is `= true`; a path key may instead list the sources it admits, `untrusted-paths-read = ["args"]`, out of `args`, `stdin`, `env`, `request`, `file`, `process` and `network`, and another word there is a manifest error. A key admits every such call of the package's own code, with no check. `--allow=KEY` (a path key also `--allow=KEY=SOURCE`) admits one key for a single build and may be given more than once. A dependency's keys hold in a program only where the program's manifest repeats them under `[allow.packages.NAME]`, or `--allow=NAME:KEY` gives them; otherwise the dependency's call is refused, `NK1309`. `--trust` lists every call a key admits, with its place and its key. One key stands only under `[allow.packages.NAME]` or as `--allow=NAME:unsafe-pointers`: `unsafe-pointers = true` admits that dependency's operations on raw pointers (15.1, [ADR-pointers-v1](adr/adr-pointers-v1.md) D10), which are otherwise `NK1309`; a package's own pointer code needs no key.

**`[features]`** names the parts of a rust-library a Rust user may choose ([ADR-393](adr/adr-393.md)). Each feature lists roots: a module, standing for all its `pub` items, or one `pub` item by its path; `default` lists features. Every item a root reaches is in its feature, and a `pub` item no feature reaches is the core, always present; without `[features]` everything `pub` is core. The compiler derives the rest and records it in the ledger: an item several features reach is written under `#[cfg(any(…))]`, a feature that reaches all of another's roots implies it, and a dependency that only a feature's items use is `optional` and listed `dep:<name>` in each feature that reaches it. The source holds no condition. A feature only adds items. A root names a `@stream` entry of a `pub grammar` by its path, `<package>::<Grammar>::<rule>`, or all of a grammar's such entries as `<package>::<Grammar>`; the feature adds the entry's reader, `<Grammar>::<rule>_reader(r)`, which takes `impl std::io::Read + Send + 'static` and returns an iterator of `Result<Item, ParseError>`. Without such a feature the crate holds no reader. A rust-library build compiles the core alone, each feature alone and all features together; a combination that does not build is `NK1345` on the feature's root. A root that names nothing or an item that is not `pub` is `NK1344`, `[features]` in a program is `NK1346`, and a list that names an undeclared feature or a name Cargo does not accept is `NK1347`. `nikaia bind` takes a set of features (13.2); a C library is built whole.

**`[prove]`** names the proposers, `proposers = ["cmd arg", …]`: programs that `nikaia prove --propose` runs, each handed every loop problem left open and answering with candidate invariants ([ADR-prover-loops-v1](adr/adr-prover-loops-v1.md) D6). The command starts each proposer once as a child process and writes to its standard input one JSON line per problem, `{"version": 1, "id": …, "problem": …, "source": …, "names": […]}`, the problem in SMT-LIB `HORN`, the loop's source and the names it reads, and closes the input after the last; the proposer writes to its standard output one JSON line per problem it answers, `{"id": …, "candidates": […]}`, each candidate an SMT-LIB term over those names, and ends. Its standard error is shown. A proposer that fails, ends early or writes another line is skipped; the other proposers and the built-in strategies go on. `nikaia prove --propose=CMD` runs `CMD` as the one proposer of that run. A proposer may send what it is handed to a service outside the machine; that happens only through this entry and that command. No build reads `[prove]`.

```toml
[package]
name = "hyper-core"
version = "0.1.0"
authors = ["dev@nikaia.org"]

[build]
# The machine the program is built for. `wasm32-unknown` has no threads and
# traps rather than unwinding; the target decides the panic strategy and what
# `std` offers.
target = "x86_64-linux"

# What is made: a program (the default), or a library other languages call.
# `artifact = "c-library"` exports every `pub extern fn` with a body and
# generates the header. With `target`, it decides whether foreign code may
# call in. `artifact = "rust-library"` writes the package as the lib crate
# `nikaia_<name>`, whose API is the package's `pub` items (15.2, ADR-393).
# artifact = "program"
# The prefix of every exported symbol and constant. The default is the package
# name with `-` written `_`.
# symbol-prefix = "hc"

# There is no key for whether user code may run concurrently: it may, in every
# program, and `user-pool` (13.3b) sets how many threads run it. A manifest
# that still names `user-parallelism` (ADR-threads-v3 D1) fails the build,
# with a message naming `user-pool`.

# What becomes of an index or arithmetic check the compiler proved cannot fail
# (ADR-prover-checks-v2 D15). "remove", the default, writes it without its
# check; "keep" keeps the check.
# checks = "proven-bounds-checks:keep,proven-overflow-checks:keep"

# Optimizations that change nothing a program means (ADR-348). "off" by
# default; "on" leaves what `main` holds at its end to the operating system.
# optimization = "skip-free-at-exit:on"

# `cleanup-deadline` is runtime configuration (13.3b). A manifest that carries
# the key compiles, with a note naming where it went.

# A manifest that carries `ordering` fails the build, with a message naming
# `async` (Part I 8.1.2).

# Whether the compiled program notices a lock taken while a lock is held.
#   "on" (default) - the check is emitted, and a violation panics where it happens
#   "off"          - the check is not emitted
# Taking a lock inside a lock is refused at build time (Part II 12.3). Every
# program the refusal accepts behaves the same at both values. The option
# decides only whether a violation the refusal missed is noticed.
reentrancy-check = "on"

# Whether the program keeps a view of its tasks (ADR-tasks-view-v1).
#   "no" (default) - nothing is emitted for it; the program is the same as
#                    without the key
#   "yes"          - each task keeps a record (number, function, starter,
#                    start time) and each pause its place; on SIGQUIT the
#                    program writes them to nikaia-tasks-PID.txt in the
#                    temporary directory and runs on (`nikaia tasks PID`)
# Any other word fails the build, naming `yes` and `no`.
task-view = "no"

# Data from outside the program at a raw sink the compiler does not prove
# (14.2, ADR-raw-sinks-1).
#   "warn" (default) - it builds with a warning (NK1308); the sink checks the
#                      value and throws
#   "error"          - the program is refused (NK1308)
# Read from the program only; a dependency's is ignored.
raw-sinks = "warn"

# Who chose the environment (ADR-397).
#   "operator" (default) - the operator; only the names a CGI host fills are
#                          untrusted, and a privileged start (setuid,
#                          capabilities) ends before main
#   "untrusted"          - every variable is untrusted; a privileged start runs
# Read from the program only; a dependency's is ignored.
environment = "operator"

[races]                   # pairs of tasks whose order is open (ADR-races-v1)
# Per kind, what NK2104 does with a pair it accepts because the order cannot
# change the meaning (whole lines, appended lines, commuting updates, a value
# made with SharedMut::any_order):
#   "allow" (default) - accepted; `nikaia build --races` lists it
#   "warn"            - accepted, with the warning NK2128
#   "deny"            - refused with NK2104, SharedMut::any_order included
# Read from the program only; a dependency's is ignored.
stdout = "allow"
stderr = "allow"
files  = "allow"
shared = "allow"

[trust]                   # sources the operator chose (ADR-trust-v1)
# Absent: standard input, the command line and files are untrusted.
# Read from the program only; a dependency's is ignored.
# stdin = true            # io::read, io::read_to_string, io::lines
# args  = true            # cli::args() and main's parameters
# files = ["data"]        # reads under a root proved below data/; or true

[allow]
# The raw sinks this package's code passes data from outside to without a
# proof, each listed by --trust. A dependency's keys hold only where the
# program repeats them under [allow.packages.NAME] (NK1309).
untrusted-shell = true
# A path from the command line may be read, not written (D15).
untrusted-paths-read = ["args"]

[allow.packages.thumbs]
untrusted-shell = true

[features]
# The parts a Rust user of a rust-library may choose (ADR-393). A feature lists
# roots: a module, standing for all its `pub` items, or one `pub` item. What a
# root reaches comes with it; a `pub` item no feature reaches is always present.
# `default` lists the features a user gets without asking.
default = ["serde"]
tree    = ["yaml::tree"]
serde   = ["yaml::serde"]

[dependencies]
# A Nikaia package by path. The key is the name a `use` writes; the path,
# relative to this file, says where the package comes from. The package is
# built as a Rust crate of its own, and its files are read for its ledger:
# `pub` is what it offers, its own `[build]` is ignored with a note (a package
# is built with the options of the program that uses it), and the overflow
# checks of A.2 reach it.
http = { path = "../http" }
# A Nikaia package by version resolves through Cargo: on crates.io it is the
# crate `nikaia_http_server`, and the generated `Cargo.toml` writes the rename,
# so the prefix never reaches a `.nika` file. `"1.2"` is Cargo's semver. The
# key is an identifier, because it is the `use` name. Cargo fetches the crate, and the
# compiler reads its `nikaia.toml`, `src/*.nika` and `nikaia.contracts` where
# it landed; a crate under the prefix without them is refused by name. Its own
# packages by version come in the same resolution. `nikaia build` writes the
# package's own crate to `target/nikaia/publish/`, and `cargo publish
# --manifest-path target/nikaia/publish/Cargo.toml` publishes it.
http_server = "1.2"
# A Nikaia package by `git`: Nikaia fetches the one commit `rev` names (all 40
# hex digits; a `tag` or `branch` can move and is refused) into its cache and
# reads the package in `subdir` (relative; absent, the repository's root) as
# one by path, so Cargo sees only a path. `nikaia.lock` pins the URL, the
# commit and the content hash of the package's files; a later build whose
# files give another hash stops (ADR-registry-v3 D4, D10).
base85n = { git = "https://github.com/keywan-ghadami/base85n", rev = "537cde1b055f38066d4e47de21c76fa984f26fdf", subdir = "nikaia" }
# A native Rust crate. The entry reaches Cargo with only `type` removed and a
# relative `path` made absolute, and Cargo resolves, fetches and links it.
regex = { type = "rust", version = "1.5" }

[directories]
# A directory under src/ that holds .nika files is a package of the project
# and a module of its crate (Part I 9.1). This table treats one otherwise.
"src/fixtures" = "ignore"     # not read, whatever it holds
"src/assets"   = "resources"  # not code; published, and read by asset(…)
"src/testkit"  = "tests"      # its packages are built only under `nikaia test`
"src/ffi"      = "crate"      # a crate of its own: an `extern` symbol, or Rust
                              # beside its Nikaia. It may not be in a cycle.

# Code generation, per target. These keys decide output size and speed and
# change nothing a program means. The table of the chosen target becomes the
# generated `Cargo.toml`'s profile. Without a table for the target, a build
# compiles the program's own crates at opt-level 0, and a build with
# `--release` (13.2) at `opt-level = 3`, the table's other keys at their
# defaults. The panic strategy follows from `target`,
# and a build never has debug assertions (ADR-002 D5).
[build.wasm32-unknown]
opt-level = "z"     # Optimize for binary size

[build.x86_64-linux]
opt-level = 3       # Maximize throughput
lto = true          # Link Time Optimization
codegen-units = 16  # Pieces rustc cuts each crate into; the inliner sees one
                    # piece at a time. Absent, rustc chooses (ADR-002 D6).
incremental = false # Compile as one piece: slower rebuilds, faster program.
                    # Absent, it is on (ADR-002 D5).
debug = 2           # Debug info for a debugger, as Cargo spells it (0, 1, 2,
                    # "line-tables-only"). Absent, it is 0: none.
```

### 13.3b. Runtime Configuration (`nikaia-runtime.toml`)
The runtime configuration is set by whoever runs the program and is read when the program starts. It has four keys:

```toml
# The number of I/O threads the runtime runs. One always runs. It runs `std`'s
# own code and never user code, so it exists at `user-pool = 1` too.
# More than one lets a pair of operations overlap on a machine with no
# completion queue.
io-workers = 1

# How many threads run the user's code. "0" (default) means as many as the
# process may run on, its affinity and quota counted; "1" runs every task on
# the program's own thread, in one deterministic order, and starts no worker.
# The pool starts at the first spawn that needs it, so a program that never
# spawns starts no worker. On a target without threads it is 1 and cannot be
# raised. `task::cores()` is its size (ADR-threads-v3 D2, D6, D7).
user-pool = 0

# The mechanism that serves a file.
#   "auto"     (default) - the kernel completes the operation where the machine
#                          can, and the blocking path serves it where it
#                          cannot. Decided when the program starts, never when
#                          it was compiled.
#   "uring"              - pinned to completion. A machine without it refuses
#                          to start; there is no silent fallback.
#   "blocking"           - pinned to the blocking path, whatever the machine has.
io-method = "auto"

# How long the runtime waits at program end for pending resource cleanups
# (flushes, rollbacks, connection shutdowns; Part I 6.4). The default is "30s".
# On expiry the remaining cleanups are cancelled (their synchronous fallback
# runs), and the program ends with exit status 70 and a message naming every
# resource that did not finish cleanly, on stderr and through the panic hook,
# never on stdout and never as a 0. "0" disables draining. The deadline always
# ends the wait: the timer runs in the runtime, and cancelling a cleanup always
# terminates.
cleanup-deadline = "30s"
```

The file has these four keys and no other. No key sets how many tasks run at once: admission decides (Part II, Chapter 12). Any other key fails, as under `[build]`. *Decided, not built yet:* two keys for the `http` package's file bodies (17.1), `send-file` (`auto` by default, pinnable to `never` or to a size) and `static-cache` (`0` disables it) ([ADR-http-body-v1](adr/adr-http-body-v1.md) D3, D8).

The file is the one beside the program's executable. Under `nikaia run` and `nikaia test` it is the one beside the package's `nikaia.toml`, or beside the `.nika` file for a file outside a package. A file in the working directory is not read. `NIKAIA_RUNTIME_CONFIG` names a file outright and wins over both. Without a file, the defaults above apply ([ADR-303](adr/adr-303.md) D5).

A build option is not runtime configuration: `target` changes what the program means and stays in `nikaia.toml`. `user-pool` changes no verdict and no byte a program prints, only how many threads share its work. *Note (2026-12-01): the build option `user-parallelism` that stood beside `target` here is removed by [ADR-threads-v3](adr/adr-threads-v3.md).*

### 13.4. C Libraries a Package Needs
There is no build script: no program of a package runs before or during a build ([ADR-324](adr/adr-324.md)). An `extern` block names the system library its functions come from, and the manifest says how it is found:

```nika
extern(library: "sqlite3") {
    fn sqlite3_libversion_number() -> i32
}
```

```toml
[library.sqlite3]
pkg-config = "sqlite3"
```

**Every library a block names has a `[library.<name>]` entry, and `pkg-config` is required in it**; a block naming a library without an entry, or an entry no block names, is `NK1226`. The compiler finds the library through the machine's `pkg-config`, with arguments it forms itself, and links it into every program that uses the package; the program's author writes nothing for it. A library `pkg-config` does not find, or a machine without `pkg-config`, refuses the build with `NK1224`. Only `-l`, `-L`, `-pthread`, and on macOS `-framework` and `-F`, reach the linker from `pkg-config`'s output; any other flag is `NK1225`. A program on a `*-linux-gnu` target links the library statically when `pkg-config --static --libs` finds the archive (`lib<name>.a`) of everything it names; where one is missing, or the static link fails because an archive needs a library its `.pc` file does not name, the whole program links dynamically and the build warns (`NK1266`), and `[build] link = "dynamic"` chooses that link without the warning ([ADR-static-link-v1](adr/adr-static-link-v1.md) D2, D3). A block without `library` links nothing of its own: its functions are the C library's every program has.

**A package brings no C sources.** Nothing in a build compiles C.

### 13.5. The Borrow Contract Ledger (`nikaia.contracts`)

Nikaia source contains no lifetime annotations (Part I, 6.5). The compiler infers a **borrow contract** for every function whose signature involves references, such as *the result of `longest(a, b)` borrows from `a` or `b`*, by analysing all `.nika` sources of the package as one graph. The result is written to a generated, human-readable file in the project root, **`nikaia.contracts`**: the ledger.

**File format (illustrative):**

```toml
# AUTO-GENERATED by `nikaia build`. Commit this file like a lockfile.
# Do not edit by hand — it is regenerated on every build.
version = 4

[fn."text::longest"]
pub = true
sync = "inferred"
signature = "(a: String, b: String) -> String from a | b"

[fn."http::Request::header"]
pub = true
signature = "(self, name: String) -> String? from self"

[type."parser::Token"]
pub = true
fields = ["text: String", "at: i64"]
tethered = ["text"]
```

**A `pub comptime` is in the ledger too** (Part I, 9.2): a
`[const."NAME"]` table holds its `type`, the one it declares or, for a
literal nothing types, the one the literal takes (Part I, 2.4), so another
package reads `pkg::NAME` as that type.

**What a contract was derived from is a file of its own**
([ADR-251](adr/adr-251.md) D1): `nikaia.derived`, beside it, generated and
committed with it.

```toml
# AUTO-GENERATED by `nikaia`, beside the contract it describes.
version = 3
toolchain = "nikaia 0.1.0"
inference = "stage0-signatures+sync-bodies+throws-bodies+sharing-bodies+provenance-bodies"

[sources]
"text.nika" = "9f3a…"
"main.nika" = "41c0…"
```

The contract says what a caller may rely on; the record says which compiler
wrote it, by which inference, from which sources. A compiler upgrade or an
edited comment in a source changes the record, and a diff of the contract is a
contract that moved. A description written by `nikaia describe` has the same
pair, `contracts/<crate>.contracts` and `contracts/<crate>.derived`.
A path dependency's contract is believed while its sources hash as recorded
and its record names the inference and format version this compiler writes;
otherwise the package is derived again ([ADR-100](adr/adr-100.md) D3).

**Build semantics.** On every build the compiler infers fresh contracts and diffs them against the ledger:

1. **Unchanged:** the fast path. Callers of unchanged contracts are not re-checked; the record beside the ledger is the incremental-compilation cache key. The lock is consulted before any work and decides whether a build starts at all. The ledger is compared after inference and decides which callers are re-checked. The two are separate files: the ledger ships with a published package and a lockfile does not. `--locked` means regenerate-and-compare for the ledger and do-not-re-resolve for the lock.
2. **Changed, all callers still valid:** the ledger is updated and the build proceeds. The change is noted in the build output.
3. **Changed, and a caller breaks:** the compiler uses the diff to narrate the cause chain:

```text
error[NK2401]: a change in `longest` broke its caller `report`
  --> text.nika:8 (the change)
   |
 8 |     return b.trim()
   |            ^^^^^^^^ the result of `longest` now borrows from `b`
   |                     (previously: only from `a`)
  --> main.nika:14 (the breakage)
   |
14 |     let best = longest(title, subtitle)
15 |     drop(subtitle)
16 |     println(best)
   |             ^^^^ `best` may point into `subtitle`, which is already gone
   |
  help: either keep `subtitle` alive until after line 16,
        or return an owned copy from `longest`: `return b.trim().clone()`
  note: contract change recorded in nikaia.contracts (line 12) — if the
        change was unintentional, this diff shows exactly what to revert.
```

**Trait methods.** Dynamic dispatch requires one contract per trait method. Its `keeps` is what its signature marks `keep` ([ADR-views-v5](adr/adr-views-v5.md) D2), and each impl's entry carries that column. An impl, in any package, whose body keeps more is refused with `NK1264`. A change to the column of a `pub` trait method warns with `NK1265`, in either direction.

**What the ledger records.** The ledger records what a caller must know about a body it cannot see: borrows, whether a function may pause, and whether it may fail. A parameter written as a tuple pattern appears in `signature` as written, `"((a, b): (String, String)) -> String from a | b"`, and every other key names its parts by their names; a caller reads a part as the component of its argument ([ADR-patterns-v1](adr/adr-patterns-v1.md) D50).

| key | on | meaning |
| :--- | :--- | :--- |
| `pub` | fn, type | reachable from outside the unit that declares it |
| `sync` | fn | Part II 12.1: it never pauses; what it reaches is answered by `touches`. `true` where the source asserted it, `"inferred"` where the body implies it, `"sync(f)"` where the lambda it is given decides - the source's own `sync(f)` ([ADR-288](adr/adr-288.md) D31) |
| `throws` | fn | Part I 7.1: it may fail, and **with what**: `throws = ["ConfigError", "IoError"]`, the set inferred over the call graph. The set names error **types** and never one of their variants. A member written `"?"` is *something this compiler cannot name* — an unresolved call, or a call into code no ledger describes. A member written `"from(p)"` is *what the function value given as `p` throws*, where `p` is a parameter or a field path of one (`"from(handler)"`, `"from(job.run)"`); a caller replaces it with the set of what it passed, and a function value is never a reason for `"?"` ([ADR-351](adr/adr-351.md) D4). **`std`'s own entries all name what they throw**: `io::IoError` for the seven that read, write or check text, `Overtaken` for the lock's two doors. Where the set has exactly one member and the member is a type **any ledger describes** — the unit's own, or `std`'s — the **failure channel is that type**; where it has two or more, the channel is a **generated sum** over them. Either way a `catch` matches on the members' variants. A set with a `"?"` in it travels in one opaque error **`throws = "throws(f)"` is `sync = "sync(f)"`'s twin** (#2692, supervisor decision 2026-11-21): the step fails where the lambda given as `f` fails, so a lambda handed there may fail; a call that hands back a sequence makes one whose step fails (`Seq[U] throws`, [ADR-loop-failure-v2](adr/adr-loop-failure-v2.md) D1), and any other call fails where the lambda does. A lambda that cannot fail costs nothing there. |
| `returns` | fn | for a result whose parts hold views, each part's sources by its path: `returns = "left: from a, right: from b"`. A whole result's sources are in the signature, `-> String from a \| b`, a written `from` as written ([ADR-views-v5](adr/adr-views-v5.md) D10). A `pub` function whose result views a parameter the committed entry does not name is a contract change (`NK1208`). A parameter handed over counts as what it looks into itself. **`returns = []` claims that the result looks into nothing the call was given**; a result that can look into something and has neither line has not said into what ([ADR-body-steps-v1](adr/adr-body-steps-v1.md) D4) |
| `keeps` | fn | the parameters the body **keeps** past the call - stores, hands to a task or to a callee that keeps it - each written `keep` in the source ([ADR-views-v5](adr/adr-views-v5.md) D2): `keeps = ["value"]`. A caller hands such an argument over; every other one is lent. A `pub` function that keeps a parameter the committed entry lends is a contract change (`NK1208`; a trait method's is `NK1265`). **Absent on a present entry means it keeps nothing** |
| `os_text` | fn | the parameters a Rust entry takes as `&OsStr`, each `ref String` in `signature`: `os_text = ["a", "b"]`. Written by the describer from the Rust signature, read by the call's lowering, which hands such an argument over as `std::ffi::OsStr::new(a)`; a `String` crosses for free (the supervisor, 2026-11-19, #2314). **Absent means no parameter is one** |
| `mixed` | fn, type | the text positions both kinds of text flow into, each written `String` in `signature` or `fields`: on a fn its parameters and `"<result>"` (and a result's parts by path, as `returns` names them), on a type its fields: `mixed = ["who", "<result>"]`, `mixed = ["text"]`. Inferred from the package's own code, never written ([ADR-text-representation-v2](adr/adr-text-representation-v2.md) D22-D24). A user in another package reads such a position as lent text and hands either kind into it, its emitter writing `either(…)` for a field or result and the `IntoEither` argument for a parameter, as the package's own does; the emitter reads every dependency's ledger for it, as it reads `std`'s. A change of the column on a `pub` item is a contract change (`NK1208`). **Absent means no position is mixed** |
| `encoded` | fn, type | the text positions encoded text flows into, as `mixed` lists them, each with the rule of the type it belongs to: `encoded = ["value: yaml::Scalar"]` ([ADR-text-representation-v2](adr/adr-text-representation-v2.md) D40). **Absent means none is encoded** |
| `lends` | fn | the parameters of an `impl`'s method whose type copies and which are lent all the same, because the trait writes a type parameter or an associated type there: `lends = ["x"]` on `put` of `impl Store[i64] for Shelf`, where `trait Store[T]` declares `put(ref self, x: T)` ([ADR-generic-traits-v1](adr/adr-generic-traits-v1.md) D9). Inferred, never written. A caller in another package hands such a value as a reference. **Absent means none is** |
| `copies_whole` | fn | the lent parameters the body copies whole into another parameter, as parameter, receiver and the name of the element, which is empty where one `.clone()` copies the whole: `copies_whole = ["ts:out:t"]`. Inferred, never written. A caller in another file or package that hands such a parameter a value made for the call is warned (`NK1394`). A change of the column is no contract change. **Absent means none is copied whole** |
| `views_through` | fn | `true` where a method's result points only into what its receiver views and never into the receiver itself, as `rest(self)` of a struct over a `text::Cursor` does: `views_through = true`. A function says it of the one `mut` parameter its result is from, as `fn two(mut c: Cursor) -> String` handing back `c.take(2)` does. Inferred from the body, never written; `std` states it for its own methods. A caller may change the receiver or the argument while it holds such a result. **Absent means the result views the receiver or the argument** |
| `copies_run` | fn | the parameters the result is a copy of a run of, as parameter, start, end and `incl` where the end is included; a bound is `@p` for a parameter, `#n` for a number or `len`: `copies_run = ["t,@a,@b,"]` ([ADR-views-v5](adr/adr-views-v5.md) D35). Inferred, never written. A caller in another file or package reads the run in place where no program could tell it from the copy, and is warned (`NK2310`). A change of the column is no contract change. **Absent means the result is no such copy** |
| `at_once` | fn | the parameters of code the body runs **from tasks at once** - names in a `par_iter()` lambda, a task of `task::scope` or an `async` task, or hands on to a callee's such parameter ([ADR-views-v5](adr/adr-views-v5.md) D17): `at_once = ["f"]`. Inferred, never written. A caller in another file or package refuses a lambda that changes what it captures there (`NK2104`), and lends every other parameter of code it runs `&mut`, so such a lambda is taken. A `pub` function that runs one at once now and did not is a contract change (`NK1208`). **Absent means it runs every one a call at a time** |
| `parameter_attributes` | fn | what the attributes on its parameters say, each with its parameter in front ([ADR-function-reflection-v1](adr/adr-function-reflection-v1.md) D1): `parameter_attributes = ["token: Header { … }"]`. Read through `F::params` where the function is passed |
| `attributes` | fn | what the function's own attributes say, as `parameter_attributes` writes a value ([ADR-function-reflection-v1](adr/adr-function-reflection-v1.md) D2): `attributes = ["Route { … }"]`. Read through `S::functions` |
| `functions` | type | the names of the functions `S::functions` lists for a `struct`, in declaration order ([ADR-function-reflection-v1](adr/adr-function-reflection-v1.md) D2): the `pub` ones with `self` in its own `impl` blocks. **Absent means there is none** |
| `in_nikaia` | fn | a function of `std` **written in Nikaia** where a call of it differs from one of `std`'s Rust: `in_nikaia = true`, by hand in `std.contracts` (`io::Stdout::whole`, `text::Decode::pieces`). What it is handed is lent as in a call of another package's function ([ADR-views-v5](adr/adr-views-v5.md) D1), and code handed to it is lent `&mut` and may fail (D17); `std`'s Rust takes a lambda as it stands. **Absent on an entry of `std` means a call is one of Rust's**; a package's own ledger never writes it |
| `par_iter` | fn | how each `par_iter()` call of the body runs, in the order the calls stand: `"pieces"` on the cores, or `"tasks"`, one task per element where a lambda of it can pause ([ADR-async-v7](adr/adr-async-v7.md) D25, D32): `par_iter = ["pieces", "tasks"]`. Inferred, never written. Where the committed entry says `"pieces"` and a lambda of that call can now pause, the build warns (`NK2119`) at the call that made it; committing the ledger acknowledges it. **Absent means the body makes no `par_iter()` call** |
| `once` | fn | the lambda parameters the entry runs **at most once**, `once = ["f"]`: a lambda handed to one may give away what it captures (Part I 5.4 D, [ADR-lambdas-v2](adr/adr-lambdas-v2.md)). Inferred for user code, taken from the word `once` for a trait method without a body (D6), written by hand in `std.contracts` (`Entry::or_insert_with`, `Entry::and_modify`, `Locked::access`, `SharedMut::access`). **Absent means the entry may run it more than once** |
| `mutates` | fn | the call changes the value it is made on. Written in the signature, as the receiver `mut self`; the key stands only on an entry with no receiver to write it on |
| `signature` | fn | its parameters, its **options** and its result, as the source writes them: `"(path: ?, data: ?; append: bool = false, create: bool = true)"`. An option carries its default (Part I, 5.1) as its **value**, never as the expression that computed it: a literal, a struct literal of literals, or a `std` type's `constant` constructor over literal parts (`time::Duration::new(30, 0)`). **It is spelled as Nikaia spells a declaration** ([ADR-251](adr/adr-251.md) D4). A method's receiver is the first parameter, written `self`, `mut self` or `keep self`, and `self: T` (or `mut self: T`) where its type is not the entry's own or carries arguments. A kept parameter carries `keep`. **Where the result points** is written after it, `-> String from self`, `-> Seq[T] from self`. **A type variable is declared in brackets before the parameters**, as `fn hand[T](x: T)` declares one, and a caller binds it from what it passes and reads the result off the same signature: `hand` records `"[T](x: T) -> T"`, and a call that passes an `i64` gets one back. `Self` is `?`. **A bound stands where the declaration writes it**, `"[H: Handler](h: H) -> String"`, and the trait is spelled the way the *declaring* package writes it. Shared mutable state is written `SharedMut[T]`. **A function type without `->` hands back nothing**, as in a declaration, so a lambda's last value is dropped there; one whose result the entry leaves open names a type variable, `[T, R](f: fn(T) -> R) -> R` (#1395) |
| `fields` | type | every field of a `struct` with its type, `pub` where another package may read it: `["pub name: String", "temp: i32"]` |
| `params` | type | a generic type's parameters in the order it declares them, `params = ["A", "B"]`, written only where its `fields` do not first name them in that order (`struct Pair[A, B] { second: B, first: A }`): a consumer binds the arguments of `Pair[i64, String]` by it. **Absent means the order the fields name them in** |
| `variants` | type | every case of an `enum` and what it holds: `["Quit", "Write(String)", "Move { x: i32, y: i32 }"]`, so a `match` in another package is checked for completeness |
| `tethered` | type | the fields that hold a view, directly or through another type that does, **in the order written**. Each is a place of its own for what its views point into, `pub` or not; a field whose type holds several views is one place. An `enum` and a type the program throws are one place whatever this lists ([ADR-views-v5](adr/adr-views-v5.md) D10) |
| `compares` | type | two values of it can be compared with `==` (`true`), for a type whose parts are the library's; a Nikaia type compares where its fields or variants do. **Absent means it does not** (`NK1188`) |
| `equates` | type | its equality is an equivalence, the `Eq` a bound `[T: Eq]` asks of a library type (`true`). **Absent means it is not taken for one** ([ADR-traits-order-v1](adr/adr-traits-order-v1.md) D4) |
| `orders` | type | its values have an order, the one an ordered map (`BTreeMap`, `BTreeSet`) asks of its key (`true`), for a type whose parts are the library's. **Absent means it has none** (`NK1247`) |
| `hashes` | type | its values have a hash that agrees with its equality, the one a hash map (`HashMap`, `HashSet`) asks of its key (`true`), for a type whose parts are the library's. **Absent means it has none** (`NK1260`, [ADR-010](adr/adr-010.md) D11) |
| `operators` | type | the arithmetic it has, for a type whose parts are the library's: `"+ time::Duration"` is `+` with a `time::Duration` after it, `"* u32"` with a `u32`, `"u32 *"` with a `u32` before it, a bare `"+"` with any operand; the result is the listing type, unless the entry names another after `->`: `"- time::Instant -> time::Duration"` (#3640); `"neg"` and `"not"` for `-` and `!` in front. **Absent means it has none** (`NK1191`), as a `struct` of the program's own has none (#2122) |
| `iterates` | type | a `for` over a value of it can **fail**, so the function holding the loop declares `throws` ([ADR-loop-failure-v2](adr/adr-loop-failure-v2.md) D6) |
| `iterates` | fn | `"stream"`: the sequence it hands back is a **stream**, whose items view a buffer of a fixed pool, so a view of one lives one turn or in a place counted while building, and anything that grows is `NK2308` ([ADR-stream-buffers-v1](adr/adr-stream-buffers-v1.md) D1, D2); `io::lines` says it |
| `ends_by_length` | fn | a sequence entry's result can be walked from the back only where every input's length is known (below) |
| `height` | fn | the most the value a `pub` function hands back is high, of a type that reaches itself: a number, or a parameter whose value is no lower: `height = ["512"]` ([ADR-recursion-depth-v1](adr/adr-recursion-depth-v1.md) D3). Found, never written. A caller in another package bounds its recursion over the value by it. A change of the column is no contract change. **Absent means nothing is found** |
| `pieces` | fn | a grammar entry whose body is a `par_fold`: a caller in another package drives it in pieces (Part II 10.7) |
| `reaches` | fn | the runtime parts the function can reach, itself or through a callee of any package: `"tasks"` (a task, a parallel walk or fold), `"timers"`, `"readiness"` (a socket), in that order, and `"counts"` (a read of `std::mem::allocations` or `usage`, which keeps the counting allocator on, [ADR-327](adr/adr-327.md) D9 as amended), and `"stack"` (a recursion that is no loop, or a value of a type that holds itself, which gives the program a large stack, [ADR-recursion-depth-v1](adr/adr-recursion-depth-v1.md) D6), or, where it reaches none of these, `"stack-again"` (a loop that starts again as a recursion where its sum overflows, [ADR-tail-calls-v1](adr/adr-tail-calls-v1.md) D5); every runtime part where it starts a task or calls what no ledger describes, since its body or the callee is not walked (fail closed). Written only where it holds ([ADR-threads-v3](adr/adr-threads-v3.md) D9; `"counts"`: [ADR-327](adr/adr-327.md) D9) |
| `threads` | fn | a described foreign call **may start threads of its own** (`true`), **may not** (`false`), or nobody said (absent); `NK2502` fires on the claim, never on its absence ([ADR-rust-boundary-1](adr/adr-rust-boundary-1.md) D6) |
| `provenance` | fn | the function is a **source**: its result is bytes that entered the program from outside, and this names who chose them ([ADR-010](adr/adr-010.md) D2). Absent means *not a source*, which is what almost every function is |
| `trusted` | fn | every source call in its body that the program's `[trust]` makes trusted (13.3, 17.1, [ADR-trust-v1](adr/adr-trust-v1.md) D5), each as the source, its place and the key that covers it, `trusted = ["fs::read_to_string at main.nika:7 (files: data)"]`, the file named as `[sources]` names it, sorted by place. The table makes the bytes the operator's, so a diff of the ledger shows each new one as a review item, as `--trust` names it ([ADR-010](adr/adr-010.md) D3). **Absent means it writes none** |
| `trait."…"` | table | a trait, with its methods as ordinary `fn` entries (signature, `sync`, `throws`) and no `fields`; a bound and an `impl … for` must name one. The table carries the name and, for a trait with type parameters, `params`: each parameter's name and bounds, in order ([ADR-generic-traits-v1](adr/adr-generic-traits-v1.md) D8). For a trait that requires others, `supertraits` names them, qualified, in the order written ([ADR-required-traits-v1](adr/adr-required-traits-v1.md) D6). The methods are the `fn` entries beside it, under `Handler::handle`, the key shape `NK1130` compares against. A method that says `throws` lists `"?"` and the fatal errors its implementations in the package throw: `throws = ["?", "Abort"]` (Part I 7.1). |
| `impl."A for T"` | table | an `impl`, in the ledger of the package that wrote it; for a generic trait the key carries the arguments as written, `impl."Map[K, V] for collections::BTreeMap[K, V]"`, and a type has at most one key per trait (`NK1398`). An `impl` that does not hold for every argument of its type records what it holds for, its parameters with their bounds in front of the type, `holds_for = ["[T: Show] Shelf[$T]"]` or `holds_for = ["Shelf[i64]"]`, and a bound reads it ([ADR-295](adr/adr-295.md) D20, `NK1164`); absent means it holds for every argument. Whether `T` implements `A` is the union over every ledger a program reads plus its own; no ledger claims completeness. A consumer reads it under both spellings, the package's and the qualified one. An extra spelling can only make the check fail **open** (C.4); it never removes `NK1164`. |
| `crosses` | type | a value of this type **may cross a thread** (`true`), **may not** (`false`, which the crossing refusals `NK25xx` fire on), or nothing was recorded (absent). Written by `nikaia describe` from a foreign type's fields — `false` for an `Rc` or a raw pointer, `true` where every field is plainly sendable, nothing where it cannot tell — or by hand, and never inferred. It answers only for a type whose parts this compiler cannot walk; a Nikaia `struct` records its `fields` and the check walks those. Absence means *nobody said*, which is not permission: the compiler does not put such a value on a thread of its own choosing |
| `constant` | type | how a value of a `std` type whose parts this compiler cannot walk is written while the program is built: a constructor and the parts it takes, `constant = "time::Duration::new(secs: u64, nanos: u32)"`. The constructor is a `std` entry that is not `pub`. A build-time value of the type is held as its parts and crosses as the constructor over them (Part II 10.2). **Absent means a value of the type does not cross** (`NK1167`) |
| `touches` | fn, type | which resources it reaches and whether it reads or writes them: `["file(path) write", "stdout write"]`; `file('a.txt') write` where the body names the resource with a literal, which a caller then reaches whatever it passes. The resources are a closed list: `file(path)`, `stdin` (every read is a write), `stdout`, `stderr`, `args`, `lock` or `lock(p)`, `socket`, `clock` (every read is a read), `env` (every read is a read), and `channel(p)`, `handle(p)`, `process(p)` and `database(p)`, named by the parameter that holds the value, as `lock(p)`; a word outside the list reaches everything ([ADR-touch-kinds-v2](adr/adr-touch-kinds-v2.md) D1). The access is `read`, `write`, or `line` for `stdout` and `stderr`: a write of whole lines only (`println`, `eprintln`), which meets no other `line` of the same stream ([ADR-races-v1](adr/adr-races-v1.md) D1). **Absent means it touches everything**, so a function nobody has described orders against everything and stays where it was written |
| `locks` | fn | whether the body may **acquire a lock** anywhere it reaches; this decides whether a call may appear inside an open lock. Propagated over the same call graph as `sync`. `locks = "?"` is *this compiler could not tell*, which reads as `true`. **An absent entry means it touches a lock**, the one inverted key in this file (below). The key says *a lock*, never which lock, so it never answers an ordering question; that is `touches`'s |
| `panics` | fn | whether the function **can panic** ([ADR-async-v7](adr/adr-async-v7.md) D35): `panics = true` where it can, `panics = false` where it was shown that it cannot. Inferred over the call graph as `throws` is: a `panic`, an `assume`, a run-time check the compiler did not prove (an index into a list, a `+`, `-`, `*`, `-x` or shift that may leave its type, a `/` or `%` whose divisor is not a constant other than `0` and `-1`), a call to a function that can panic and a call nothing describes are its sites; a check the compiler proved is none, whatever the build drops, and the body of `async e` and of a `spawn` is the task's, not the function's. **Absent means nobody could tell (`?`), which reads as `true`**: no guarantee is given that was not shown. An `async` form whose task can panic throws `task::Crashed` (Part I 8.1.2) |
| `sharing` | fn | which of its `Shared` positions are one allocation, and which reference count each of those classes gets: `["counts \| <result>: plain", "hits: atomic"]`. `counts` and the result are **the same allocation**, so they have the same count whichever side of the call decides it. The count is `atomic` unless the compiler proved that nothing crosses a thread with the class; `word` is the atomic count where the class is a `SharedMut` of a word-sized value whose crossing was proved and no `access_all`/`update_all` holds it, and its lock is a compare-and-swap (ADR-281). **Absent means the function has no `Shared` position** |
| `maps` | fn | for a function with a map in its signature: one line for each group of map positions its body makes one map, and what the body puts into it: `["t.counts: from(word)", "m \| <result>: from()", "seen: keyed"]`. A position is a parameter, or a map field of one (`t.counts`), or `<result>`; `\|` joins the positions of a group. `from(word, ...)` adds keys as trusted as the arguments named, `from()` adds none, and `keyed` adds keys the body does not trust, or hands the map where the keyed hash is fixed. A caller hashes its map with the keyed hash where the line says `keyed` or names an argument it does not trust (17.1, [ADR-010](adr/adr-010.md) D9). **A map no line covers is `keyed`** |
| `code` | fn | for a function that puts code (a function value) into a place reached from a parameter or its result: one line for each such place and what the body puts there, `["self.tasks.run: from(t)", "<result>.run: Bad"]`. A path is one field long below the parameter, through the elements of a list or a map. A caller adds the set, `from(p)` replaced by what it passed, to the value it holds at that path; handles to one storage (`sharing`) share it. **Absent means it keeps no code** ([ADR-351](adr/adr-351.md) D8) |
| `views` | fn | which of Part I 6.6's states each view in its signature solved to: `["data: borrowed", "<result>: tethered"]`. A view in a parameter **borrows**. A result borrows where a receiver or a parameter carries a view, and **tethers** where the buffer is one the body made. `Owned` never appears. **Absent means the signature holds no view.** `--tethers` (on `nikaia build` and `nikaia lower`) prints what it solved |

`sharing` and `views` are the function keys whose content cannot make a program wrong. The other function keys are read as permissions: a caller that trusts a wrong `sync` puts a pausing body inside a lock, and one that trusts a wrong `locks` puts a second lock inside the first. `sharing` records an **optimisation** on a floor that is already safe: the worst a class can be given is the atomic count. A ledger that says nothing, or says `atomic` about everything, still describes a correct program. The classes compose across a call: a build that can read a dependency's sources continues the analysis through its published functions, and the two reference counts never become two types.

`signature` and `fields` make a type check possible across a boundary whose bodies are not visible; the `NK1xxx` diagnostics of C.3 are answered from them. A `?` in either is **the absence of a claim**. A checker reports a mismatch only where both sides are written down, so a contract that says less makes the compiler quieter and never wronger.

Only what is true is written. **An absent `sync` on an entry means not `sync`.** An absent *entry* means nothing is known, and a caller may not assume.

`locks` is the one key whose absence is the restrictive answer written the other way round. **An absent `locks` means the function touches a lock.** A function that reaches no lock says `locks = false`.

**The contract carries no prose** ([ADR-251](adr/adr-251.md) D2). A `///` in front of a declaration is the source's (Part I), and the compiler does not copy it into the ledger. `std.contracts`, which is written by hand, keeps its sentences as `#` comments above the entries they are about.

**`sync` is written in two forms.** `sync = true` is a promise the source made; a body that contradicts it is refused with `NK2202`. `sync = "inferred"` is an observation about the body: nothing the function calls can pause, so today the function cannot pause.

**`sync` can hold on some targets only** ([ADR-blocking-calls-v1](adr/adr-blocking-calls-v1.md) D4). `pauses-on = ["wasm32-unknown"]` beside `sync = true` says the call does not pause, except on the targets named, where it does. A build for a named target reads the entry as not `sync`: a `sync` function, door or `par_iter` lambda that calls it is refused with `NK2202` there, and only there, and the message names the target (17.2). A target in the list may be a level (17.2); a level above it, where the call does not pause, is not in the list.

**Inside a package a caller does not distinguish the two forms.** Both mean *this cannot pause*, and both satisfy the `sync` half of what `access` and `par_iter` require.

**A caller in another package reads only the promise** ([ADR-288](adr/adr-288.md) D28). Across a package boundary, `"inferred"` means *may pause*: a change inside the body may withdraw it, and nobody promised it. A method whose trait declares it `sync` is promised by the trait, and so is an error's `message`. A `sync` function, a lock's `update` or `access`, a `par_iter` lambda or a grammar's action that calls such a function is refused, and the message names the word to write in the other package (`sync`, or `sync(f)`). Only the check reads it so. The call is lowered by what the body is, and a function that cannot pause is not awaited (D3). A caller whose only pausing call is such a function may pause itself, to its own consumers.

**A build names what its author could promise** ([ADR-288](adr/adr-288.md) D29). `nikaia build`, `run`, `test` and `lower` end with a note listing the package's own `pub` functions that never pause and do not say `sync`, and those that pause only where the lambdas they are given do and do not say `sync(f)`, each with the word to write:

```text
note: 2 pub functions never pause and do not promise it: `parse`, `total`
  help: write `sync` after the result, and callers in other packages can rely on it
```

A dependency's functions are not named in its consumer's build.

**A build warns where a `pub` function lost what it had** ([ADR-288](adr/adr-288.md) D32). Where the committed ledger says a `pub` function's `sync` is `"inferred"` and the build finds that it can now pause, the build warns (`NK2211`) at the statement that made it, naming the calls that lead there. Committing the new ledger acknowledges it, and the warning is not repeated.

A diff distinguishes the two forms: the narration of a withdrawn asserted `sync` differs from that of a lost inferred one.

`sync` is one of two conditions for a body inside a lock. A body goes inside a lock only if it cannot pause and reaches no lock of its own; the first condition is `sync`, the second is `locks`.

**`throws` is a set.** The diff says which error appeared and which `catch` stopped covering it. The narration is `NK24xx` (Appendix C), the same machinery a changed borrow contract uses.

**A function that runs a caller's lambda says so.** `xs.map fn(n) { n + 1 }` cannot pause and `xs.map fn(n) { io::read()… }` can, and both call the same `map`.

`sync = "sync(f)"` names the parameter that decides, as the source's `sync(f)` does ([ADR-288](adr/adr-288.md) D31). A caller reads it as *this call adds no pausing of its own*. The lambda's body counts as part of the function that writes the lambda.

`sync(f)` is for an immediate lambda only. A parameter the callee stores or starts as a free task (`@detached`, Part I 5.4) may not be named by it. The rule is held by a check over `std`'s own entries.

`locks` has no `sync(f)` form. The check reads a lambda passed in a call directly from the caller's body. The premise is the same immediate lambda.

**A signature may name its receiver's type arguments.** `HashMap::entry` is written `[K, V](mut self: collections::HashMap[K, V], key: ?) -> Entry[V] from self`: the result holds whatever the map holds. At a call site the receiver's actual type binds the variables, and they are substituted away: `HashMap[String, Stats]` makes the result an `Entry[Stats]` and `and_modify`'s `fn(mut V)` a `fn(mut Stats)`, which gives the `s` in `fn(s) { s.add(t) }` its type.

**A sequence has a name in the ledger, and a container keeps its own.** `Seq[T]` is elements of `T` produced step by step; `keys()`, `scalars`, `io::lines()` and `xs.iter().map fn …` hand one back, and `cloned()` is `map fn(x) { x.clone() }`, a copy of each element ([ADR-collections-v4](adr/adr-collections-v4.md) D11), and `sync`, `pauses` or `throws` after it say what one step may do, as after a function type. The first two are **three states and not two**: `sync` promises the step does not pause, `pauses` warns that it does, and neither is *nobody said*. A `for` over a sequence that says `pauses` gives its thread up instead of holding it; one that says nothing keeps the blocking step. The eager consumers `collect`, `count`, `nth` and `join` also read `pauses`. `collect` builds a list, or the map, set or `String` that the `let`, field or result it goes into declares, where its items fit; into a declared `C[T]?` from items of `T?` it is `null` at the first `null` item ([ADR-collections-v4](adr/adr-collections-v4.md) D35). A `Seq` is consumed by walking it, so a second walk is refused with `NK2702`, wherever the first one took it: a `let` that names it again, an argument, a loop or a lambda that would take it on its next turn. **Three more words say what a sequence is as a whole**: `ends` — it can be walked from the back; `sized` — its length is known before it is walked; `replays` — walking it does not use it up, which is true of a range and of nothing produced. On a receiver they are a demand (`rev` writes `Seq[T] ends`, and a sequence without the word is `NK2703`); on a result they pass through, and `ends_by_length = true` says the result has a back end only where every input's length is known. A walk of one whose step **pauses** is a `for` or one of the eager consumers; `map`, `cloned`, `filter`, `take`, `skip`, `step_by` and `zip` over one make another such sequence; `rev` is `NK2703`. A list's `windows` and `chunks` hand out `Array[T]` views (Part I 2.2). **A sequence never loses its producer**: a consumer written right after a sequence `std` produces is the one the ledger names for that producer where it names one, never the general walk (`find_all(set).count()` counts per block and makes no position, [ADR-375](adr/adr-375.md) D4); a step between them makes another producer. A `Vec[T]` or a `HashMap[K, V]` is a container, walked by view and as often as a program likes. `Par[T]` is what `par_iter()` hands back, and a lambda handed to it must be `sync` (Part II 12.6). Neither `Seq` nor `Par` is in a program's type grammar. **`Seen[T]` is what a lock hands out**: `get` is `-> Seen[T]`, the result of `access` is a `Seen`, the stamp sticks through arithmetic and through calls to entries whose `touches` names no lock, and a `set` given one is refused. A `Seen[i64]` is emitted as an `i64`. `Seen` is in a program's type grammar at two places: a struct field, and a parameter of a function that touches a lock.

**An unbound variable becomes `?`, never a name.** A variable is bound and replaced, or it is the absence of a claim. A map built by `HashMap()` says nothing about what it holds and binds nothing, and the chain stops there.

**A variable says what flows out; `?` stays for what flows in.** A variable may appear in a result and in a lambda's parameter type, and never in an argument of a `std` entry. Binding is narrow: from the receiver, by position, one pattern; a free function's arguments bind its own written type parameters ([ADR-288](adr/adr-288.md) D19-D20).

The type a lambda parameter names is a **function type**, `fn(mut Stats)`. It says what the lambda is handed, so that the `s` in `fn(s) { s.add(t) }` has a type and the call on it resolves. A program writes the same type in its source, `fn(i64) -> i64 sync` (Part I 5.4 C).

The check on an asserted `sync` and the inference of `sync` share one resolution rule and differ in what an unresolvable call means ([ADR-288](adr/adr-288.md) D2):

* The **check** refuses what it can see. It reports the calls that will pause, and a call by name that no ledger knows (`NK2202`), because an asserted `sync` ships and nothing could check it; a method call is answered by the type checker, and one it cannot resolve is not refused.
* The **inference** is conservative in the restrictive direction. It claims `sync` only where every call resolves and every callee is `sync`; an unresolvable call costs the function its claim.

**What counts as resolvable is the type checker's answer.** A call by name, such as `helper(x)` or `io::read_to_string()`, is looked up directly. A method call needs the receiver's type. The type checker records where each method call went, and the `sync` inference reads that record.

Where the inference does not earn `sync`, a program writes `sync` by hand, and the body is checked against it.

A method with no entry is an unknown, and an unknown costs every function that calls it its inferred promise. A library that ships thin contracts makes its consumers' code unusable inside `access` and `par_iter`, however pure that code is.

> Writing a signature down is what lets a library's callers be `sync`.

**Which inference wrote it.** The record beside the ledger, `nikaia.derived`, carries `inference`, naming what the ledger was derived from. The borrow contract is the widest one the signature supports: a result that is a view may point into any view it was given. `sync`, the errors a `throws` names and `sharing` are read off the body. A ledger regenerated by a compiler that reads one more body shows a change in the record, and a change in the contract only where an answer moved; the change is narrated. The `toolchain` recorded is Nikaia's version, not `rustc`'s.

**Distribution.** A published package ships its ledger, so a downstream project builds against stable contracts and receives the same diff-based explanation when a dependency upgrade changes one. `std` ships `std.contracts`; it is the file a program's compiler reads when the program calls `io::…` or `fs::…`. A library whose implementation is partly in another language cannot have all of its contracts inferred. Those contracts are written in the ledger, marked as such, and reviewed like code. The ones that can be inferred are regenerated and checked against the sources by the library's own tests.

**A consumer reads a dependency's ledger; it never derives a dependency's contracts itself.** A package's ledger is written by the package's own build and read by every consumer, as for `std`. The inference runs over the package as one graph, so a call from one file of a package to another resolves. A call into a dependency is answered from that dependency's ledger. Only a call into code no ledger describes is unresolved, and it fails closed.

**A ledger is believed only while the sources it came from are unchanged.** The record beside it, `nikaia.derived`, holds per unit the SHA-256 of the file the entries were derived from, the digest `nikaia.lock` uses. A ledger with no record beside it is not believed. At a consumer's build a dependency whose sources hash as recorded is believed, and nothing is inferred. A dependency whose sources changed has its ledger derived again and written, and the difference is narrated. A dependency with a ledger and no sources is believed. A dependency is never believed against its own sources. The build is ordered by the dependency graph, so a ledger exists before its consumer is checked. A mismatch the backend reports at a package boundary is reported as *the ledger of that package does not match its sources*.

**Version control.** `nikaia.contracts` and `nikaia.derived` are committed. A merge conflict resolves like a lockfile conflict: accept either side and run `nikaia build` to regenerate. Where a toolchain upgrade, and not user code, changed the inference results, the build output states that the contract changes were caused by the toolchain update.

**Determinism guarantee.** The ledger and its record are a **pure function of (source tree, toolchain)**, where the source tree includes the committed `nikaia.proofs` ([ADR-270](adr/adr-270.md) D4): the solver's search may differ between machines, and a build uses only the answers that file records; the same sources and the same pinned toolchain produce a byte-identical `nikaia.contracts` on every machine, every run, with any thread count. A violation is a compiler bug. Two consequences:

* There is exactly **one** ledger per project, valid at every value of every build option. Borrow contracts and tether relationships do not depend on a build option. A check that does, such as a thread-safety rule, is performed by the compiler directly and is never recorded in the ledger.
* Ledger stability is **not** promised across toolchain upgrades. The recorded toolchain and the narration explain such a diff.

**Verification mode (`--locked`).** `nikaia build --locked` verifies instead of updating: the compiler regenerates the contracts in memory, the program's and those of every path dependency it has sources for, and compares each byte for byte against its committed `nikaia.contracts` and `nikaia.derived`. Any difference fails the build with the narrated contract diff (`NK2401` above). This is the one place contracts are compared rather than hashes; a development build compares hashes and derives only what changed. A CI build with `--locked` is equivalent to `git diff --exit-code nikaia.contracts` after a regular build. `--locked` also searches no proof: every query the build asks must have a checking entry in `nikaia.proofs`, and every entry must be asked; a difference fails the build with the query's position and *run `nikaia build` and commit `nikaia.proofs`* ([ADR-270](adr/adr-270.md) D22). And it refuses a `nikaia.lock` that records other sources for a package than the ones it builds ([ADR-021](adr/adr-021.md) D2); a build without `--locked` renews that record. With `--locked`, no such record is written.

---

## Chapter 14: Testing and Quality Assurance

Testing and verification are part of the language.

### 14.1. Unit Tests (`test`)

A `test "name" { … }` block checks specific inputs. It stands where a `fn` may, in any file of the package, and sees what the package sees, private names included. Only `nikaia test` compiles it: `nikaia build` and `nikaia run` leave it out, unchecked.

```nika
test "a blank line is counted" {
    let (lines, blank) = count("a\n\nb")
    assert(lines == 3)
    assert(blank == 1; message: "an empty line is blank")
}
```

A test's body may pause and may fail. A test **fails** on an error that leaves its body, which is printed in its long form (the site and the chain), on a false `assert` (14.2), or on a `panic`. `nikaia test` builds the package once with its tests compiled in and runs **each test in a process of its own**, so a test that stops the program does not stop the others. It prints a line per test, the output of each failing one, and a summary, and it exits unsuccessfully where any test failed.

Each test runs at the `user-pool` its runtime configuration names (13.3b). `nikaia test --both-settings` runs each at `user-pool = 1` and at the default, and a test whose outcome differs between the two fails with both outcomes shown: a program means the same at every number of workers (Part I 1.2), so a difference is a fault of the compiler.

**An output test is a few files and no code** ([ADR-testing-v1](adr/adr-testing-v1.md) D4, D6-D10). In a package's `tests/` directory, `NAME.stdout` or `NAME.out/` makes `NAME` a test of the package's program. `nikaia test` builds the program as `nikaia build` does and runs it **in a fresh, empty directory of the test's own**, removed afterwards, so nothing it writes reaches the package. `NAME.in/`, where there is one, is copied into that directory first; the arguments are the lines of `NAME.args` and the input is `NAME.stdin`, each empty where the file is absent. The test passes where the program ends successfully, prints exactly `NAME.stdout` (where there is one) and leaves every file `NAME.out/` names with exactly its bytes; a stream or a file the program writes from tasks whose lines may come in any order ([ADR-races-v1](adr/adr-races-v1.md) D1, D2) is compared as a multiset of lines, every line as often as expected, in any order (D8); a file it writes that `NAME.out/` does not name is not compared. A failing one is reported as a line difference, `-` expected and `+` produced. Output tests run beside a package's `test` blocks, and at both numbers of workers under `--both-settings`. A package's output tests run side by side, as many at once as the machine has cores, or as `NIKAIA_TEST_JOBS` says (`1` runs them one after another); what is printed comes in the tests' order whatever finishes first.

**A test program is `tests/NAME.nika`** ([ADR-testing-v1](adr/adr-testing-v1.md) D5): a program of its own that may `use` the package, and that reaches its names that are not `pub` too ([ADR-testing-v1](adr/adr-testing-v1.md) D14): the package is lowered for its own test programs with every item `pub`, a build of its own that nothing else links (D17). `NAME.stdout` is what it must print and `NAME.stderr` what it must write to standard error, or, where it must be refused, the compiler's whole message, its path written `tests/NAME.nika`. The test passes where what happened is what is written: a program refused where no `NAME.stderr` holds that refusal fails, and so does one that builds where `NAME.stderr` holds a refusal. The package's own output tests take a `NAME.stderr` the same way. A passing program's standard error is compared only where a `NAME.stderr` exists, and `--bless` writes one only where the file already exists, so warnings are not blessed by accident and a refused program with no `NAME.stderr` fails under `--bless` too, with nothing written for it (#1236); `--bless-stderr` also makes a missing one from what the program wrote there or from its refusal, warnings included, for a test of the warnings or errors a program gives. A refusal is the Nikaia compiler's `error[NKxxxx]`: a program that fails in rustc fails the test as not compiling and is not blessed. A refused program is only checked, never compiled; the ones that build are compiled together. `NAME.stdout` is compared byte for byte; standard error (for `NAME.stderr` and `NAME.stops`) is read as UTF-8 with each invalid sequence replaced by U+FFFD before its paths are rewritten (#1182), so a test of bytes that are not UTF-8 writes them to standard output.

**A test program's `--bounds` report is an expectation too** (#1069): `NAME.bounds` holds the `check --bounds` report of `NAME.nika`, computed as `check --bounds` computes it for the program, whatever the build's `checks` levels (ADR-prover-checks-v2 D9, D15: what is proved does not depend on them). Where it exists it is compared byte for byte after two normalisations: the first line names the program `tests/NAME.nika`, and its tail ` - proven checks: ...` is cut, so the file depends neither on `--both-settings` nor on the machine. A difference fails the test and is printed as a difference; `--bless` writes the files that exist (a new one starts empty). A `.bounds` with no test program beside it is an error, and so is any `NAME.loops.bounds`, the second report of the setting ADR-prover-loops-v1 D14 removed.

**A known defect is a test program in `tests/known/`**: `NAME.nika` and, beside it, the output it should give once the defect is fixed, the files a test program in `tests/` has; its first comment lines name the issue, `// Known defect: TITLE (#N)`. A plain `nikaia test` reads `tests/` alone and never runs them, so a defect can be pinned before it is fixed without failing a run. `nikaia test --known` runs only them, as test programs are run, and each that passes moves into `tests/` with its files, a test like every other from then on; the expected messages already name the program `tests/NAME.nika`, so they hold after the move. One that fails stays, and fails no run: the exit code is not zero only where a passing one could not be moved (a test of its name is in `tests/` already). The report lists what moved and what still fails with the issues each names, each that fails with its reason in one line (the first `error` line it wrote, a run that did not end as it should, or the first line of its output that differs), and for each issue a moved test names, whether a known defect is left that names it: none left means the commit that moves them may close the issue. `--known --details` puts the whole report of each that fails before it, as a plain run gives it. `--known` takes `--filter` and `--both-settings`, not `--bless`.

**`nikaia test --bless`** writes the expectations from what the program did: its standard output into `NAME.stdout` where the test has one, its standard error or its refusal into `NAME.stderr` where the test has one, and each file it wrote into the `NAME.out/` entry of that name. Only a run that ended successfully is blessed, and at `--both-settings` only one whose two runs agree. A test program with no `NAME.stdout` that printed something gets one, and at `--bless-stderr` (which implies `--bless`) one with no `NAME.stderr` that wrote something to standard error gets that. A new output test starts as an empty `NAME.stdout`, or the empty `NAME.out/` entries it should compare, and is blessed; the change is reviewed in version control.

**A `test` block runs in the package's directory**, so it reads what the package holds, and writes under **`fs::scratch()`**: a fresh, empty directory handed back as an `fs::Root::Dir`, inside the test's own directory and removed with it.

**A test program runs in the package's directory too** ([ADR-testing-v1](adr/adr-testing-v1.md) D5, #1398): its working directory is the package's, so it reads the files the package holds (`tests/` data included) by relative name, and it writes under `fs::scratch()` as a `test` block does. An output test (`NAME.stdout` with no `NAME.nika`) still runs in its own empty directory, since it tests what the package's program does to the directory it is started in.

**`--asserts`** ([ADR-contracts-v1](adr/adr-contracts-v1.md) D6), beside `--overlaps` (every task an `async` form starts, its window, its wait point and its group, and per `par_iter` call the execution chosen - pieces or one task per element - and the call that made a lambda pause, Part I 8.1.2, Part II 12.6), `--sharing`, `--tethers`, `--trust` and `--comptime` on `nikaia build` and `nikaia lower`, prints every `assert` of the program by line and how it is held (14.2): proved while the program was built, a precondition its callers prove, checked at run time - with the reason the prover gave up -, or checked by a test when it runs; and how many are checked at run time. Where the build refuses a claim it did not prove (`NK1300`, `unproved-claims = "error"`, [ADR-contracts-v1](adr/adr-contracts-v1.md) D29), that claim is listed as refused, with the reason, and not as checked at run time. It is how a reader asks where the unproved claims are, so those come first: refused, checked at run time, checked by a test; then the claims checked where outside data arrives (`main`'s preconditions); and last what the build proved, the claims proved and the preconditions proved at every call it sees. On a terminal the first group is red, the second light blue and the last green; `NO_COLOR` or output that is not a terminal prints no colour.

**`--races`** ([ADR-races-v1](adr/adr-races-v1.md) D6) on `nikaia build` lists every place a task and what runs beside it meet, for every kind of resource: the resource, both places by file and line, the task, and what was decided - `refused` (`NK2104`), `allowed: whole lines`, `allowed: commuting`, `allowed: marked` (`SharedMut::any_order`) or `unchecked` (a call with no touch set, `NK2127`). `--races=KIND` (`stdout`, `stderr`, `file`, `shared`, `stdin`, `channel`, `lock`, ...) keeps one kind, `--races=file:app.log` or `--races=shared:n` one resource, `--races-status=STATUS` one decision and `--races-module=M` one module; `--json` prints the rows as JSON. A file is named by its path where that is known when building, otherwise by the handle's binding and the line it was opened on. It is how a program whose output order matters finds every place the order is open.

**`--bounds`** ([#389](https://github.com/Nikaia-Foundation/Nikaia/issues/389)) is the same report for the checks the compiler writes itself: every index into a list and every `+`, `-` and `*` that `--checks` may remove the check of ([ADR-prover-checks-v2](adr/adr-prover-checks-v2.md)), and every `/` and `%` on whole numbers whose divisor is not a literal, whose check no setting drops ([ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md) D4, D12), by line, *proved* or *checked*, and for a checked one the shape that stopped the walk - a field, a list of lists, a product of two unknowns, a call's result, or no fact on what it reads - with the issue that would supply it. Where it is a parameter a private function's callers do not bound, the row names the claim that failed, the first call that does not prove it and what that call lacks ([ADR-prover-found-facts-v1](adr/adr-prover-found-facts-v1.md) D14). It reports what the build proves, whatever `checks` says. An index that data from outside the program reaches gets an `outside` line as well, with the source of the value: proved, with the guard that proves it, or refused, `NK1302` ([ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md) D10); so does a `/`, `%`, `+`, `-` or `*` that such data reaches, proved or checked, a site `NK1303` refuses once it is switched on (D7, D8). An operation written `wrapping_*`, `saturating_*` or `checked_*` is never one. It names where the next fact pays off; it does not prove the fact would be enough.

**`--terminates`** ([ADR-termination-v1](adr/adr-termination-v1.md)), on `nikaia build`, `check` and `lower` and on `lower-std`, lists every loop and every recursion by line and whether it ends: **ends**, with the measure that shows it and what found it; **meant to run forever**, for a `while true`, whether or not a `break` or a `return` leaves it; or **unknown**, with the loop or the cycle of calls and the names it changes; and counts each. A loop is a `while` or a `for`; a recursion is a call that can come back to its function, directly or through functions whose bodies the compiler reads. A **measure** is a whole-number term over the names the loop or the recursion changes, or a tuple of such terms compared from the left: it is never below a bound where a turn or a call begins, and every turn, every way back to the loop's head and every recursive call makes it smaller. Nobody writes one: the compiler searches it as it searches an invariant (14.2, under the build's counted budget, with a proposer's candidates where `nikaia prove --propose` runs one), and uses it only when both queries are proved with their certificates; it is kept in `nikaia.proofs` with what found it. A `for` over a range, or over a collection its body does not change, ends without a search. A call inside a loop or a recursion is taken to return; whether it does is asked where the callee is written. No answer refuses the build or warns: the build is the same with or without the flag.

**`--reuse`** ([ADR-views-v5](adr/adr-views-v5.md) D39), on `nikaia build`, `check` and `lower`, lists by line and function each place that builds a list or a tree and says whether it works in the memory of the value it consumes: **reused**, with that value, or **new**, with what stops it - the value is read again and on which line, it is a parameter or lent, the elements made are larger than the ones consumed, no box or list is handed in - and counts both. The program

```nika
enum Tree {
    Leaf,
    Node(Tree, i64, Tree),
}

fn build(depth: i64) -> Tree {
    if depth == 0 {
        return Tree::Leaf
    }
    return Tree::Node(build(depth - 1), depth, build(depth - 1))
}

fn inc(t: Tree) -> Tree {
    return match t {
        Tree::Leaf => Tree::Leaf,
        Tree::Node(l, v, r) => Tree::Node(inc(l), v + 1, inc(r)),
    }
}

fn total(t: Tree) -> i64 {
    return match t {
        Tree::Leaf => 0,
        Tree::Node(l, v, r) => total(l) + v + total(r),
    }
}

fn once() -> i64 {
    let t = build(4)
    let u = inc(t)
    return total(u)
}

fn twice() -> i64 {
    let t = build(4)
    let u = inc(t)
    return total(t) + total(u)
}

fn main() throws {
    println(f"{once()} {twice()}")
}
```

gives

```text
tree.nika:10: in build, new: a box for `Tree`, no `Tree` is handed in
tree.nika:10: in build, new: a box for `Tree`, no `Tree` is handed in
tree.nika:16: in inc, reused: the box of `l`
tree.nika:16: in inc, reused: the box of `r`
tree.nika:29: in once, reused: `inc` works in the memory of `t`
tree.nika:35: in twice, new: `inc` makes a new result, `t` is read again at line 36
3 reused, 3 new
```

A function that rebuilds its parameter has two versions (ADR-views-v5 D36), so what its body can reuse is said in the body and which version runs is said at each call: both nodes of `inc` can go into the old boxes, `once` calls that version and `twice` the other one. A function that puts a part of its tree into the result as it is has only one version, and each call of it in its file is `reused` where one of its nodes is. The places are the two shapes D36 names; a list literal, a map, a text and a box of another kind are not listed. Each file is reported on its own: a call from another file is said in that file, at the call. No answer refuses the build or warns, and the build is the same with or without the flag.

**`--stack`** ([ADR-termination-v1](adr/adr-termination-v1.md)), on the same commands, lists every function by file and line with how deep its recursion can stand on the stack, and counts each class: **A**, not recursive, the function is on no cycle of the calls; **B**, dividing, every way round a cycle of calls at least halves a measure, so the depth grows with its logarithm; **C**, tail recursion, every recursive call is the last thing its function does, with nothing left to compute or to drop after it (the report only names it: the call is lowered as any other); **D**, linear, every way round makes a measure smaller by less, or goes into a part of a value whose type holds itself, and the row names the measure or the type; **E**, unknown, either because no measure of the depth was found or because the cycle may run through a call whose targets are not known, and the row says which of the two. The first class that holds is the function's, and functions that call each other in a cycle share one. A call through a function value goes to every function the program keeps in that place ([ADR-351](adr/adr-351.md)), and a method call whose receiver's type the check did not settle to every method of the package with its name; where what the place holds is not all known, and for a method of a `pub` trait another package may implement, the call may reach any function code outside can call, so a function is **A** only where no cycle can exist; such a row also names the class the function has without the unknown call. A function that pauses keeps its frames on the heap, and its row says so. The report does not see a recursion no function writes, such as dropping, copying or comparing a value whose type holds itself, and gives no size of a frame. As with `--terminates`, no answer refuses the build or warns, and the build is the same with or without the flag.

**`--tree`** ([ADR-check-tree-v1](adr/adr-check-tree-v1.md)) on `nikaia check` takes a folder, `nikaia check --tree FOLDER FILE`, and writes the program's syntax tree into it, as small binary files (D9): one for each source file and an index of them all, written last. `nikaia run tools/check_json.nika -- FOLDER` makes one JSON document of them: `format`, and for each file its functions and its nodes, a parent before its children. A node names its parent (`up`), its role there (`role`: `cond`, `lhs`, `body`), what it is (`part`, `kind`), the name or value it carries, the words and further names written with it (`more`: `pub`, `mut`, an alias), its line and its bytes; an expression also has the parser's number (`node`), the same in every run on the same source. Written types and patterns are nodes too; `test` and `bench` blocks are left out. A program with findings still gets its tree, for one that cannot be parsed nothing is written; findings and exit status are those of a check without the switch. `--walk` may stand beside it and name the same folder: it numbers the same places alike and lists the same functions, so a visit is found in the tree by `file` and `node`, and the tool puts both into one document. `nikaia lower-std --tree FOLDER` writes the same files for the compiler's own package: it parses each of its files and checks and lowers nothing.

**`--walk`** ([ADR-check-walk-v1](adr/adr-check-walk-v1.md)) on `nikaia check` takes a folder, `nikaia check --walk FOLDER FILE`, and writes the checker's way through the program into it, as small binary files (D10): for each source file one with the walks and one with what was worked out on them, and an index of them all, written last. `nikaia run tools/check_json.nika -- FOLDER` makes one JSON document of them: per file its functions and every walk the checker made over it, and per walk each visit to an expression in the order it was entered, with the visit it was entered from, the place, the kind of expression and the type that came out. An expression visited twice stands there twice. A walk says what it was made for (`for`), which worker made it (`worker`) and where it began and ended in the order of the whole command (`began`, `ended`), so walks of two files that ran at the same time can be told; `worker`, `began` and `ended` may differ from run to run. `calc` lists what was worked out at the visit: two types compared and whether they fit, a type variable filled in, an operator's operands and result, the common type of branches, a field read, the values put into a text. Beside the checker's walks stand the prover's (D9), one for each pass over one body: its `for` is `gather` where it collects what the body may write and `prove` where it asks whether each index is inside its list, and it says whether open questions went to the solver (`answers`), whether it proved through loops (`through_loops`) and whether `pub` fields counted as written by anyone (`opened`). Its visits are to statements too, which have no `node`, and each says how many questions were asked there (`asked`), how many of them the solver got (`solver`) and how many were proved (`proved`), in place of a type. A place is named by its file and its `node`, the number the parser gave it, counted from 0 in each file and the same in every run on the same source. Findings and the exit status are those of a check without the switch. `nikaia lower-std --walk FOLDER` writes the same files for the compiler's own package, and no lowered source.

### 14.2. Assertions: a contract the compiler proves where it can

`assert(cond)` and `assert(cond; message: "…")` claim that `cond` holds whenever the line is reached. `assert` is a prelude function the compiler knows, not a statement: it needs no `use` and costs no reserved word, and a program that declares its own `fn assert` calls its own.

**The condition changes nothing.** It may not pause, may not fail, and may not touch or change anything: every call in it has to be `sync`, throw nothing, touch nothing (`touches = []`) and change nothing, and a call nothing describes is not known to. A condition that could is refused where it is written (`NK1194`), because a condition with an effect would make the program depend on whether the check is performed, and a condition that reads the world has no value a compiler could prove. `assert` takes one `bool` and one option, `message:`, which is text (`NK1195`).

**An `assert` is a contract the compiler proves** ([ADR-contracts-v1](adr/adr-contracts-v1.md) D3, D29, D30). A claim the compiler proves while the program is built has no check emitted, so it costs nothing when the program runs. A claim it does not prove refuses the program, `NK1300`, and the message says why and that not proved is not false; so does a function's precondition that a call the build sees does not prove. With `unproved-claims = "warn"` (13.3) the program builds, each such claim a warning and checked where it is reached, and a false one stops the program as `panic` does (A.2). A precondition of `main`, a claim in a `test` and an `assume` are not refused for being unproved. The claim means the same either way - a proof only removes its cost.

**An `assert` is not a guard.** A guard - `throw … if c`, `return … if c` - handles a case the program expects to meet. An `assert` says the case cannot occur, and that if it does, the program is wrong.

**What the prover reads** (ADR-contracts-v1 D8). Comparisons of whole numbers built with `+`, `-`, a `*` by a constant and a `/` or `%` by a positive constant or by a divisor that what is known pins to one value ([ADR-359](adr/adr-359.md) D5, D6), joined with `&&`, `||` and `!`, over bindings that do not change - a `comptime` binding among them, as its value (D7) - a path of fields from such a binding (`p.end`, `t.slots.len()`) for as long as nothing can change it - through a parameter the function only borrows, the whole body ([ADR-prover-walk-v1](adr/adr-prover-walk-v1.md) D3) - a path of fields through one element of such a path, indexed by a name (`t.slots[at].sum`), until the name changes or a write may reach the same fields of any element of the list (D20) - a type's invariant over such a value, written or found ([ADR-contracts-v1](adr/adr-contracts-v1.md)), and a `let mut` binding no call is handed and no lambda changes, followed through each assignment: after `x = x + 1` the name is the old value plus 1, after a branch that changes it on one side it is either side's value, and a name a loop changes is read through the loop's invariant ([ADR-prover-loops-v1](adr/adr-prover-loops-v1.md) D2, D9), and the `len()` of a list or text that does not change - and a **property** ([ADR-381](adr/adr-381.md)): a call of a `sync` function that returns `bool`, throws, touches and changes nothing, over such names or over bindings and paths of fields nothing can change, is a name of its own, the same name for the same function and arguments; it holds after an `assert` of it is reached, after a guard that leaves when it is false, from a precondition, a callee's postcondition, a type's rule and an `assume`, until an argument may change, and as a precondition it is carried to the caller and published as written; its body is not read, so a proof of it removes its own check and nothing else; it knows the branch an `if` is in, what a jump with its condition after it has ruled out (`return 0 if b == 0` leaves `b != 0`), a `for` over a range, a `let`'s value and every claim proved before. It may fail to prove a true claim and never proves a false one (ADR-contracts-v1 D9); a claim it cannot prove is `NK1300`, or at `unproved-claims = "warn"` checked when the program runs. A claim that what is known before it **rules out** - false every time it is reached, proved so - is an error, `NK1207`, with values for its names from a model of what is known (ADR-contracts-v1 D7): a program the compiler has shown wrong does not build. `refuted-claims = "warn"` (13.3) builds it, the claim a warning and a check. So is a call that breaks its callee's precondition every time it is reached. **So is a claim false for some of the values that reach it**, where what is known is exactly what reaches - no parameter, no call's result, no condition the prover cannot read, no loop that may end early stands between the values and the claim - so that a value what is known allows is one the program reaches: `for i in 0..<10 { percent(1, i) }` is told *when `i` is 0*. A claim that is only not proved is not `NK1207`: elsewhere a value what is known allows need not be one the program reaches; it is `NK1300`.

**A claim a loop stands before is asked through the loop** ([ADR-prover-loops-v1](adr/adr-prover-loops-v1.md)). A claim that reads a name a loop changes, after the loop or inside it, and that is left open without it, is asked once more as the loop's problem in Horn clauses: its state, its entry, its condition, a turn, and each way out - a `break`, a `continue` and a `return` each one of its own. Nobody has to write an invariant: the compiler searches for one with the strategies it has, cheapest first, under the build's counted budget. An `assert` that reads names the loop changes is a claim where the flow reaches it, wherever it stands in the body, and once proved a fact the search may use. An invariant is used only when three queries are proved with their certificates - it holds at entry, a turn keeps it, and with each way out it gives the claim - and it is kept in `nikaia.proofs` with what found it, a strategy or a proposer (13.3); where it came from never decides whether it is believed. `--asserts` names, for a claim proved through a loop, the invariant and its origin, and for one left open, the loop and the names it changes.

**A loop of a constant number of turns, at most 16, is also followed turn by turn** ([ADR-prover-loops-v1](adr/adr-prover-loops-v1.md) D12). Where the number of turns is a constant the prover reads - a `for` over a range with literal bounds, a counter a constant step takes from a known start to a literal limit - and at most 16, each whole-number name the loop changes gets one candidate per turn: at the start of turn `k` it lies in the interval that `k` turns of the body give from its start. Each candidate is checked as any other, and one that does not hold is dropped; `--asserts` names these as *turn-indexed intervals*. Beyond 16 turns, or with a number of turns the prover does not read, nothing is proposed. A whole-number `let` in the body whose value the prover does not read - its type written, or a cast - is a name of its own, so a guard that tests it constrains it, and a `throw` in the body is a way out of the loop, as a `return` is, not a turn. So four turns of `n = n * 16 + d`, after `return 0 if d < 0 || d > 15`, prove `n <= 0xFFFF`.

**A loop counts its turns, and a counter is bounded by them** ([ADR-prover-loops-v1](adr/adr-prover-loops-v1.md) D13). A `for` over a collection with a length has a turn count `t`, which the program cannot name: at the start of each turn `0 <= t < len`, `len` the length where the loop is reached, since a `for` cannot change what it walks (`NK2305`); over `a..<b` it has `t < b - a` and its binding is `a + t`. A `while` counts its turns by a name it grows by exactly 1 on every path of a turn, `t` being `i - i@`, what the name has gained since the loop was reached. A whole-number name `n` the loop changes only by adding constants of one sign - at least `l` and at most `k` along any path from the start of a turn to its end or a `continue` - lies within `l * t <= n - n@ <= k * t` at the start of each turn, `n@` its value where the loop was reached; these sums are a turn's step and the start the base, so the bound is checked as any candidate is. A name changed any other way - reset, multiplied, by a call, in an inner loop or a lambda - gets none. Every build reads these bounds. So `at += 1` in `for x in xs`, from `at = 0`, is proved, `at < xs.len()` and every length below 2^60 ([ADR-prover-walk-v1](adr/adr-prover-walk-v1.md) D11), and `n += 1` in a `while i < xs.len()` that ends each turn with `i += 1`.

**A list that grows in a loop, and a `bool` a loop raises, is a flag** ([ADR-prover-loops-v1](adr/adr-prover-loops-v1.md) D15). A `let mut` `bool` the loop sets only to `true`, and the `len()` of a list the loop only `push`es to, one element at a time, on paths the condition and the body do not rebind, is unchanged or has been raised since the loop was reached; what held on every path that raised it - the loop's condition and the branches taken, of a branch's condition the parts a whole number reads where some other part is a call (`i < args.len() as i64 && wanted(i)` says `i < args.len()`; an `||` says neither part) - is kept as `x == x@ || F`, with the names the loop changes taken out of `F` through the direction each moves in (at most 2 such names and 8 facts; beyond that only the facts that read none are kept). So after `while i < n { if i < args.len() as i64 { at.push(i) }; i += 1 }` from an empty `at`, `at.len() > 0` gives `args.len() > 0`, and a call's precondition `n >= 1` handed `args.len()` is proved: a precondition is asked through the loops before the call, as an `assert` is. Without the guard, or with `i` falling from a parameter, it stays unproved. A whole number handed to `push` stays one the prover reads. `--asserts` names such an invariant's origin *flag facts*. The bounds walk asks the same guess: where a goal past the loop was left open and what held there reads such a flag (`if at.len() == 0 { return 0 }` before `args[0]`), the loop's invariant is sought for it, though the goal reads no name the loop changes, and walked only where its candidates could prove that goal; so `args[0]` there is written without its check, and `nikaia.proofs` names the invariant's origin *flag facts*.

**A rule over every element is a claim the prover proves** ([ADR-prover-list-rules-v1](adr/adr-prover-list-rules-v1.md)). `xs.all fn(x) { P(x) }` over a list, `(lo..<hi).all fn(i) { P(i) }` over a range and `any` beside them are `std` methods that return a `bool`; `xs.all fn(x) { P(x) }` means `(0..<xs.len()).all fn(i) { P(xs[i]) }`. Written in an `assert`, a `requires` or an `ensures`, such a rule is only ever a claim to prove, never a fact taken on trust: unproved, it is reported open. The prover reads it where the bound index is used only as an index or in a linear comparison with terms that do not depend on it, and no `all` or `any` under it depends on it (the array property fragment, which is decidable). Two elements at two bound indices compared, arithmetic on the bound index and an `any` under an `all` that depends on it are left open with a Found line. A claim a loop stands before gets the rule over the visited prefix as a candidate invariant, checked like every other one, so nobody writes it. A list filled only by pushes, each proved to keep the rule where it is pushed, has the rule found; `pop` and truncation keep it, any other write drops it unless the written value is proved to keep it. A proved `all` gives `P(k)` at every `xs[k]` the query reads; a proved `any` gives a fresh index where `P` holds. A `bool` function whose body is one `return xs.all fn(x) { … }` publishes `result == xs.all …`, as every such function does; a `for` loop in its body is not read as a rule. A certificate that uses a rule has two more steps, instantiate at an index and generalise over a fresh name, and is exported as Alethe with `forall_inst` and a subproof over that name.

**The prover's logic is a package a program may ask too** ([ADR-270](adr/adr-270.md) D24-D26). Its terms, queries, answers and `verify` are public; its solvers are not. It is not part of `std`: a package depends on it at a version, and may call it while it is built, as any Nikaia dependency that only computes. A question asked while a program is built is not an entry of `nikaia.proofs`: it gets the reference solver's answer under a budget counted in work, the same on every machine, and `unknown` proves nothing.

**A claim about parameters is the caller's** (ADR-contracts-v1 D4). An `assert` at the top of a function that names only its parameters - its options among them (Part I 5.1) - and that the body cannot prove, is the function's precondition: the body assumes it, a call that proves it - with an option's default where it leaves the option out - costs nothing, and a call that does not carries the check, so that a failure names the caller. `divide` below asks each caller to show `b != 0`. [ADR-contracts-v1](adr/adr-contracts-v1.md) D10-D17 generalise this, within a package and across packages, and it is built: a claim is **carried back to the entry** - a `let` is substituted, a parameter changed before the claim included, a branch becomes an implication, a guard weakens it - and where it then reads only the parameters it is a precondition, `path → claim`: `let y = x - 1` and `if mode == 1 { assert(y > 0) }` make `mode == 1 → x - 1 > 0`. **A call is carried back too**: a callee's precondition the body cannot show, with the arguments in place of the parameters, is the function's own, as an `assert` of it at the call would be - so the caller that passes the value is the one told, and the calls in between need no check. A call that can come back to the function, directly or through others, is not carried back. A loop, a lambda, a `match` arm or a call's result stops it, and the claim stays a check. A computed precondition is proved at each call or checked in the body, and a call that breaks it is told the condition and the `assert` it came from. **A claim about the value returned, shown at every exit, is a postcondition**, and a caller knows it of the result: after `let c = clamp(n)`, `clamp`'s `result >= 0` holds of `c`. So does a call inside a `let`'s value: `let e = 10 + clamp(n)` knows `clamp`'s postconditions of its result. **A `sync` function whose body is one `return e`**, with `e` a whole number the prover reads, ensures `result == e`, published with `from = ["return"]` ([ADR-prover-stated-facts-v1](adr/adr-prover-stated-facts-v1.md) D3): `text::digit_value` ensures `result == c - 48`, a `scalar` standing for its code. **Inside its package, a call's result is also known by what its callee's body returns**, where a claim needs it ([ADR-359](adr/adr-359.md) D1-D3, D14): a body without a loop that changes a name it reads, a `match` or a call that can come back to it - of a function, or of a method that is no trait's - gives for each exit that returns a whole number the prover reads the path to it and the value returned, over the parameters and the lengths of its list parameters; an exit it cannot read gives no fact, and the others keep theirs. A claim that what is known leaves open, an `assert` or a callee's precondition at a call, is asked once more with it, and the summaries it pulls in are followed through their own names. It is observed, not promised: the ledger writes it as `inferred`, a caller in another package does not see it, and a change to it is not warned of. So `example(2)` over `fn example(a: i64) -> i64 { let whole = 10 + a; return positive(whole) }` is 12, and `assert(4 / example(2) > 10)` is refused, the note naming the value of each call it read. Where only the body of a function in another package the build reads from a path would decide a claim, the claim stays as it is and a hint, `NK1263`, names the fact and the `assert` on the result that would promise it. **A call whose arguments are all values the build knows is run while the program is built**, where a claim that what is known leaves open reads its result ([ADR-359](adr/adr-359.md) D11-D13): compiled and run as a `comptime` is (Part II 10.2), its body `sync` with an empty touch set, under the same budget; its value is a fact, so `assert(fib(10) == 54)` is refused. A call that cannot be run - not `sync`, touching anything, outside this build or over the budget - leaves the claim a check; one that stops is told as a check that fails every time it is reached (`NK1207`). **The ledger publishes both** - `requires`, `ensures`, and the `assert` each came from - so a caller in another package proves the one and relies on the other; a guard is only observed and is not published. **A function with a precondition has one body** ([ADR-contracts-v1](adr/adr-contracts-v1.md) D16): every call proves the precondition, or checks it where it stands - with its arguments in place, or bound to the parameters first where the prover does not read one - a call in another file or package as one in the same file. A function with a precondition taken as a value is refused (`NK2711`), and so is one a caller outside Nikaia reaches, a `pub extern fn` (`NK2710`). A method of a trait's implementation has no precondition. **A contract changed in the breaking direction** - a precondition stronger, a postcondition weaker than the committed ledger's, decided by the solver - warns its author (`NK1208`) until the ledger is committed.

**A claim about data from outside the program is refused** (`NK1202`, ADR-contracts-v1 D5; standard input and files are such data unless the manifest's `[trust]` names them, [ADR-365](adr/adr-365.md), [ADR-trust-v1](adr/adr-trust-v1.md)): it is not a defect when such data is wrong, so it is checked where it arrives, with a guard the program handles (ADR-010); after the guard, the claim is proved. **`main`'s parameters are such data, and the check is made for them** (Part I 5.5, [ADR-cli-v1](adr/adr-cli-v1.md) D3, D4): `main`'s preconditions are derived as any function's are, carried back to its entry, and are checked after the words the program was started with are read and before the body runs; a breach ends the program with exit status 2 (A.2). `--asserts` reports each as a precondition of `main` checked where the words arrive. **An index reached by data from outside the program is refused unless it is proved** (`NK1302`, [ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md) D6, D7): a list, string or slice index whose value depends on such data, followed through every call whose body the compiler reads. The refusal stands at the call where the outside value enters, or at the index when both are in one function; it names the source and a value that breaks the index, and the help writes the guard to put where the value arrives, a `return if` or a `match`, not an `assert`. An index with no outside data behind it keeps `NK1207` and `NK1300` as before. `unproved-claims = "warn"` makes it a warning and a check where the index is reached (13.3).

**Data from outside the program at a raw sink is proved, or admitted by `[allow]`** (`NK1308`, [ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D2-D6). The raw sinks are `db::raw`, `html::Raw`, a path under `fs::Root::Anywhere` or `Dir("/")`, the directory of a `Dir` root (D11) the `program` of `process::command` and the start of each of its arguments (D18); each states its precondition where its module is described (17). The parts of the sink's text are each hole of an f-string and each operand of `+` on `String` where the text is built in the function, a value built out of sight being one part, followed through every call whose body the compiler reads, as for `NK1302`. A part passes when it is not outside data, when its type is a whole number, a float, a `bool` or an `enum`, or when the compiler proves the precondition from a guard where the value arrives. A `pub` function's parameter at a sink is outside data; a guard in the body or an `assert` of the precondition, published as `requires`, passes it. A path's part passes after `path::is_component(part)` or `path::is_below(part)` where it is joined to a part that is not outside data (D14); alone under `Anywhere` it does not, being relative to the working directory. Any other part is reported at the sink, unless the package's `[allow]` names the sink's key, for a path the key of its operation and source (13.3, D15); the message names the part, its source and the sink, and the help writes the escaping form (a parameter, an argument list, a root the program chose, `html::escape`), the guard and the `[allow]` line. At `raw-sinks = "warn"`, the default, it is a warning and a check at the call that throws the sink's error, `io::IoError::Outside` for a path (13.3); at `error` it refuses the program.

**A claim the program vouches for is `unsafe { assume(claim) }`** ([ADR-contracts-v1](adr/adr-contracts-v1.md)). Written only inside `unsafe` (`NK1294`) and never in `std` (`NK1295`), it is read as an `assert`'s claim is, may speak of data from outside the program, and is a fact from where it stands. In a build with `proven-bounds-checks:keep` and `proven-overflow-checks:keep` it is checked as an `assert` is; in a build with either at `remove` it is not checked, and a false claim is undefined behaviour. `nikaia check --asserts` lists every `assume`, and `--bounds` and `--asserts` name a check or claim proved only with an `assume`'s fact as *proved from an assume*, with its line ([ADR-381](adr/adr-381.md) D6).

**In a test, a claim is the test's verdict** and is checked when the test runs. A false one stops the test, as `panic` does (A.2), and says what only the compiler knew: the line, the message, the claim as written, and the value of each operand of its comparison - a literal's value is already on the line, and an operand whose type has no printed form is left out.

```nika
fn divide(a: i64, b: i64) -> i64 sync {
    assert(b != 0; message: "division by zero")
    return a / b
}
```

```text
src/math.nika:2: the program stopped: assertion failed: division by zero
    assert(b != 0; message: "division by zero")
    b is 0
```

### 14.3. A Test With Parameters: Proved for Every Value, or Sampled

*Decided, not built yet* ([ADR-testing-v1](adr/adr-testing-v1.md) D18, [#6350](https://github.com/Nikaia-Foundation/Nikaia/issues/6350), [#6351](https://github.com/Nikaia-Foundation/Nikaia/issues/6351)): today a `test` takes no parameters.

**A test may declare parameters, and then claims its `assert`s for every value of them.** `nikaia test` hands such a test to the prover first, as it hands it a function's body, with the parameters free. There are three outcomes, and the report names the one each test had:

* **proved**: every `assert` holds for every value of the parameters. The test is not run; the proof is kept in `nikaia.proofs` (13.3), and `--locked` checks it again without searching.
* **refuted**: the prover gives values of the parameters for which an `assert` is false. They are shown as the failing input, and the test is run with them, as a test without parameters is run, to confirm it. Where that run does not fail, the report names a fault of the prover, and the test does not pass.
* **sampled**: where the prover does neither, the test is run on generated values of its parameters, and the report says *sampled*, not *proved*.

```nika
struct User { name: String, age: i32 }

test "an age is not negative" (u: User) {
    assert(u.age >= 0)   // refuted: `u.age` is -1
}
```

**A parameter's domain is an `assert` at the top of the test, or its type's rule.** An `assert` at the top that names only the parameters is the test's precondition, as it is a function's (14.2): a value outside it is not an input, for the prover and for the sampling alike. A type's rule (14.2) holds of every value of the type, so a `User` that states `assert(age >= 0)` after its fields makes the test above proved.

**A test without parameters is run** (14.1): for the one case it names, running it is exact, and the prover does not read its body.

**Sampling generates the values**: whole numbers, text and `bool`s directly, a struct field by field. A type whose values need a shape implements `Generator`: `arbitrary()` gives a sample, and `edge_cases()` the values tried first. The prover does not read `Generator`; it serves the sampling only.

```nika
impl Generator for User {
    // 1. How to generate standard random samples
    fn arbitrary() -> User {
        User { 
            name: String::random_alphanumeric(10), 
            age: i32::random_range(0, 100) 
        }
    }

    // 2. Defining "Edge Cases" (Values likely to break things)
    // The fuzzer will ALWAYS try these values first.
    fn edge_cases() -> Vec[User] {
        [
            User { name: "", age: 0 },         // Empty/Zero
            User { name: "A".repeat(1000), age: -1 } // Overflow/Negative
        ]
    }
}
```

**The build records how each test was held** - proved for all values, sampled, or run for one case - and the `pub` functions the test calls; the registry reads the record for a package's examples ([ADR-registry-v3](adr/adr-registry-v3.md) D18).

### 14.4. Benchmarking (`bench`)
A `bench` block measures the speed of user code.

**Regression detection**
`nikaia bench`:
1.  executes the block thousands of times;
2.  calculates the average time and the standard deviation;
3.  compares the result against the last recorded run.

Where the new version is more than 5% slower, the CLI prints a warning:
> **Performance regression:** 'Sorting' is 12% slower than commit 8f3a2c.

**Result storage**
Results are stored in `.nikaia/benchmarks.json`. The file records:
* the timestamp
* the git commit hash
* the function name
* nanoseconds per operation

```nika
bench "Sorting" {
    let mut list = [5, 2, 9, 1, 6]
    list.sort()
}
```

**Viewing history**
`nikaia bench --history` shows the recorded history.

---

## Chapter 15: Interoperability (FFI)

A Nikaia program calls C and Rust, and a Nikaia library is called from C and from every language that speaks C.

### 15.1. C Interoperability
A call into C is written inside an `unsafe` block, and so are an `assume` (14.2, [ADR-contracts-v1](adr/adr-contracts-v1.md)) and every operation on a raw pointer (below).

```nika
extern {
    fn strlen(s: ref Array[u8]) -> usize
}

fn main() throws {
    let text = "hello\0"
    let n = unsafe { strlen(text) }
    println(f"{n}")
}
```

A C string ends at a zero byte, and the caller puts it there.

`extern` and `unsafe` are reserved words with constructs. `extern` is the C calling convention, the only one on every target, and is written without naming it: `extern "C"` is `NK1227`. `extern(library: "name")` names the system library a block's functions come from (13.4). An `extern` block lowers to Rust's own, and the call lowers to Rust's own `unsafe`. A call to an `extern` name outside an `unsafe` block is refused with `NK1143`. A declaration in an `extern` block is `sync` and carries no `throws` without writing either. Its `touches` and `locks` are fail-closed, as a described crate's are.

**A call into C blocks its thread and does not pause** ([ADR-blocking-calls-v1](adr/adr-blocking-calls-v1.md)). While it blocks, the thread's other tasks may run on a stand-in thread (Part II 11.1). A library that requires every call to come from the same thread says so on its block, and the calling task stays on its thread from its first such call:

```nika
extern(library: "GL", thread_bound: true) {
    fn glFlush()
}
```

`thread_bound` is written only beside `library:`, and only as `true`.

**What the boundary lends is a view.** `ref T`, `ref mut T`, `ref Array[T]` and `ref mut Array[T]` in an `extern` declaration are the pointer C wants, and each lives **for the call**. Nothing is stored and nothing escapes. A `ref Array[T]` takes whatever lends a run of elements — a `Vec[T]`, an `Array[T, N]`, and text where the element is `u8` — and the call makes the address.

**A length beside a view is checked at the call.** A `ref Array[T]` followed by a `usize` is one fact: the pointer says where and the count says how far. A call whose count cannot be shown to fit the buffer is refused with `NK1159`. Two shapes are accepted: the buffer's own `len()`, and a constant a known length covers, which is an `Array[T, N]`. The *type* `usize`, not the parameter's name, marks the length. A `usize` in a declaration names C's `size_t`; a caller passes an `i64`, and the conversion is emitted.

**`ref mut` is the boundary's and nowhere else's.** Away from it, a parameter the callee may change is written `mut name: T`, and a `ref mut` outside an `extern` declaration is refused with `NK1158`. A `ref Array[T]` is a view of a run everywhere; only in a declaration does it lower to an address beside a count.

**A handle a library hands out is `opaque`:**

```nika
extern {
    opaque type FILE released by fclose
    fn fopen(path: ref Array[u8], mode: ref Array[u8]) -> FILE
    fn fclose(f: FILE) -> i32
}
```

An opaque type is an address the language **never dereferences**. It is moved and stored like any value. It has no fields, no indexing and no constructor; a field access, an index or a call of it is refused with `NK1160`. Its release is a `cleanup` the compiler runs at the end of its scope (Part I 6.4), so a handle cannot be forgotten. A C function that keeps the address past its own call is not checked.

A handle is **lent** to every declaration but its release: `fileno(f)` reads it and `f` is still the caller's to close, while `fclose(f)` takes it and *is* the cleanup. None of `opaque`, `type`, `released` and `by` is a reserved word; each means something only in this position and is a name everywhere else.

**Every handle parameter says `ref` or `mut`.** `fn fileno(ref f: FILE) -> i32` only reads the handle; `fn setvbuf(mut f: FILE, …)` changes what it holds. A parameter whose type is an opaque type, or an opaque type with `?`, of a declaration that is not the handle's release says one of the two, and one that says neither is refused with `NK1405`. The release is written without a word, and a word there is `NK1405` too. A `ref mut T?` out-parameter is a slot and takes no word. `ref` before a parameter's name anywhere else, `ref self` aside, is `NK1406`. A `mut` call is a `mut` hand-over of the handle, so the caller's binding is `let mut` (`NK1139`). The word is the declaration's claim: the compiler does not see what the C function does.

**A handle that may be absent is a `T?`**, as in Part I 2.3: `??` and `?.` get past it. A handle holds a **non-null** address and `T?` is the absence of one, so a nullable handle is one machine word, and `ref mut sqlite3?` is `sqlite3 **` as C writes it. This makes an **out-parameter** work:

```nika
extern {
    opaque type Block released by free
    fn posix_memalign(out: ref mut Block?, alignment: usize, size: usize) -> i32
    fn free(b: Block)
}

fn main() throws {
    let mut room: Block? = null
    let rc = unsafe { posix_memalign(room, 64, 128) }
    println(f"{rc}")
}
```

At this boundary a `?` on a `ref mut T` or a `ref Array[T]` belongs to **what it points at** and not to the view: `ref mut sqlite3?` is a slot that holds a handle or nothing. A plain `ref T?` is 2.3's own nullable view.

A declaration that does **not** say `?` is a **claim**. Where C hands back nothing, the program aborts with a message naming the declaration ([Appendix A.2](#appendix-a-error-hierarchy)). A `T?` reaches the `T` a parameter wants through `?? throw`: `slot ?? throw Refused::NoDatabase` is a `sqlite3`.

**Text a C library hands back is a `CStr`, and `std` copies it:**

```nika
use std::foreign

extern {
    fn getenv(name: ref Array[u8]) -> foreign::CStr?
}

fn main() throws {
    let home = unsafe { getenv("HOME\0") }
    println(home?.to_string() ?? "none")
}
```

A `CStr` is an address the caller does not own, whose lifetime is the library's, and which ends at a zero byte. It is an opaque handle with **no** cleanup. `to_string` copies it into a `String`; the walk to the zero byte is written once, in `std`. `to_string` **fails** where the bytes are not UTF-8. A declaration says `-> CStr?` where the library may hand back no text, and the program writes `??`.

**Memory a C function hands back is declared with its length:**

```nika
use std::raw

extern(library: "sqlite3") {
    opaque type sqlite3 released by sqlite3_close
    opaque type sqlite3_stmt released by sqlite3_finalize
    fn sqlite3_close(db: sqlite3) -> i32
    fn sqlite3_finalize(stmt: sqlite3_stmt) -> i32
    fn sqlite3_free(p: raw::PointerMut[u8])
    fn sqlite3_step(mut stmt: sqlite3_stmt) -> i32
    fn sqlite3_column_bytes(ref stmt: sqlite3_stmt, column: i32) -> i32
    fn sqlite3_column_blob(mut stmt: sqlite3_stmt, column: i32) -> ref Array[u8]? of stmt
        len sqlite3_column_bytes(stmt, column)
    fn sqlite3_serialize(ref db: sqlite3, schema: ref Array[u8], size: ref mut i64, flags: u32) -> Vec[u8]?
        released by sqlite3_free len size
}
```

`len` after the result says how many elements it holds: a parameter of the declaration that is a number, an out-parameter that is a `ref mut` of a number and is read after the call, a constant, or a call of another declaration of the same block whose arguments are parameters of this one and whose every handle parameter is `ref`. Anything else after `len` is `NK1407`. The compiler calls the declaration first, then reads or calls for the length, and makes the run of that many elements. A length below 0 ends the program with a message naming the declaration ([Appendix A.2](#appendix-a-error-hierarchy)); a null address is the absence a `?` admits, and without `?` the same abort. The length is the declaration's claim. Memory a C function hands back without writing it is a raw pointer (below). `len`, `of` and `grown` are not reserved words.

A result `Vec[T]` with `released by f` and `len` is memory the caller owns from the call on. It is a `Vec[T]` like any other, in a place of its own that the compiler knows while building and follows as it follows any list: through locals, results, the parameters of functions whose every call it sees and the fields of values built in the package. Where it ends, `f` is called with its address. Its element type crosses by value: a number, `bool`, `scalar` or a `pub extern struct`; another is `NK1409`. `f` is a declaration of the same block with one parameter that takes the address. A `released by` naming anything else, and a `Vec[T]` result without `released by` and `len`, are `NK1408`. Where the compiler cannot follow such a list, a parameter a `pub` function keeps, a value read out of a shared value, a container whose elements come from several places, it is refused with `NK2509` and the program writes `.clone()`. `grown by g` after `released by f` names a declaration of the same block that takes the address and a size in bytes and hands back the new address or null; a growing operation (`push`, `insert`, `reserve`, `extend`) goes through `g`, and a null from `g` is a full block. Without `grown by`, a growing operation on such a list is `NK2510`.

A result `ref Array[T]?` with `of h` and `len` is memory the library keeps for the handle `h`, a handle parameter of the declaration. It is a view of `h`: it ends at the next call that takes `h` `mut`, at the release of `h` and at the end of `h`, and a use after that is `NK2305`. A view hangs on the whole handle. `of` naming no handle parameter, `of` on a result that is not a `ref Array[T]`, and a `ref Array[T]` result without `of` or `len` are `NK1408`.

```nika
let blob = unsafe { sqlite3_column_blob(stmt, 0) } ?? []
println(f"{blob.len()}")
unsafe { sqlite3_step(stmt) }
println(f"{blob.len()}")     // NK2305: sqlite3_step changed `stmt`
```

**A raw pointer is a `raw::Pointer[T]` or a `raw::PointerMut[T]`** ([ADR-pointers-v1](adr/adr-pointers-v1.md)):

```nika
use std::raw

fn fill(mut buf: Vec[u8]) {
    unsafe {
        let p: raw::PointerMut[u8] = raw::address_mut(buf[0])
        p.offset(1).write(7)
    }
}

fn main() throws {
    let mut buf: Vec[u8] = [0, 0, 0]
    fill(buf)
    println(f"{buf[1]}")
}
```

`raw::Pointer[T]` reads and `raw::PointerMut[T]` reads and writes; `p.reading()` makes the one of the other, and `p.writing()`, inside `unsafe`, the other of the one (ADR-pointers-v1 D17). Neither holds a null address, and `raw::Pointer[T]?` is the pointer that may be null, one machine word, read with `??` and `?.`. A pointer is moved, copied, stored and compared with `==` like a number. Every operation on one is written inside `unsafe`: `raw::address(place)` and `raw::address_mut(place)` take one, `p.read()` reads, `p.write(v)` writes, `p.offset(n)` moves it by `n` elements, `p.cast[U]()` casts it, `p.to_address()` and `raw::from_address[T](a)` convert to and from an integer, and `raw::alloc` and `raw::free` make and give back raw memory. Outside `unsafe` each is `NK1143`. Through a pointer into raw memory, `p.read()` of a type that is not copied moves the value out and leaves the memory uninitialised, and `p.write(v)` puts `v` in without dropping what was there; through a pointer into a place, `read` takes only a copied type ([ADR-pointers-v1](adr/adr-pointers-v1.md) D13). A pointer is indexed as a place, `p[i]`: the value at element `i`, read, changed in its parts and viewed as a list element is, unchecked, `p[0]` the value it points at, read only through a `raw::Pointer` (D14). A pointer is cut as a run, `p[a..<b]`: a view of the `b - a` elements behind it, which only its making claims; once made, it is checked as any run is, and `simd::load` reads from it (D15). `raw::size_of[T]()` and `raw::align_of[T]()` give a type's size and alignment in raw memory, known while building and outside `unsafe` too (D16). `raw::static_bytes(b, n)` is a `raw::Pointer[u8]` to `n` bytes `b`, laid down once for the whole program, never freed, aligned to 16 and read-only, one run per call site; it is written inside `unsafe`, and a `b` or an `n` the build does not know, or an `n` below 1, is `NK1305` (D17). A write through `p.writing()` into such a run is the program's promise not to make, as every promise inside `unsafe` is.

**A pointer into a place is checked.** `raw::address_mut` takes a place the function may change (a `let mut`, a `mut` parameter, `mut self`, a `for mut` binding, or a part of one), and of any other place it is `NK1138`. The pointer holds until the place is next moved, by the program (an assignment into another variable or a field, a `keep` parameter) or by the compiler (the buffer moved into the anchor of what holds its views, Part I 6.6), or next changed other than through the pointer (an assignment, a method that changes it, a `mut` hand-over), and until the place ends. A use after that is `NK2306`. A write through a `raw::PointerMut[T]` is a change in place of its place, so a view of the place used afterwards is `NK2305`. Handing a `raw::PointerMut[T]` into a place to a call is a `mut` hand-over of the place for the call, and handing a `raw::Pointer[T]` lends it. A pointer into a place does not leave the place's scope: returning it, keeping it, giving it to a task, handing it to an `extern` declaration's `raw::Pointer` parameter or converting it to an integer is `NK2307`.

**A pointer into raw memory is not checked.** `raw::alloc[T](count)` hands back a `raw::PointerMut[T]?` to room for `count` values of `T`, aligned for `T` and not initialised, or `null`; `raw::free(p)` gives it back, and nothing frees it otherwise. A pointer from `raw::alloc`, from a C function or from `raw::from_address` is the program's: how long it holds, how far it reaches and what else points there is not checked. A function that reads or writes through such a pointer has `touches` and `locks` fail-closed, as an `extern` declaration has; one whose pointers all point into its own places keeps its derived entry.

In an `extern` declaration a `raw::Pointer[T]` is C's `const T *` and a `raw::PointerMut[T]` is C's `T *` that C may keep past its call; `ref T` is the address for the call only. A pointer does not cross a thread (`NK2501`, `NK2502`). A dependency's pointer operations build into a program only under `unsafe-pointers` in `[allow.packages.NAME]` (13.3); `--trust` lists every pointer operation of the package and of each admitted dependency, with its place, and their number per package.

**A build that lets C call in is a target.** An exported entry point may be called twice at once from threads the caller owns; `user-pool` does not bound those. Such a build is one artifact, safe at its boundary: the entry points and everything they reach take the safe shape, and the rest of the library keeps the per-value answer.

**Providing a library to C, and to everything that speaks it.**
A `pub extern fn greet(name: ref String) -> String { … }` with a body is an **entry point**. A build
with `artifact = "c-library"` in `[build]` makes a shared and a static library of the package and
generates `<package>.h` from the ledger. One call runs the function once, and what it hands over is the caller's.

* every entry point returns a status (`0` is `<PACKAGE>_OK`, seven negative codes are the
  boundary's own, `1` to `99 999` are `std`'s errors, and the library's own error variants are
  numbered from `100 000` in declaration order) and a value travels in an out-parameter. A `std`
  error that is an `errno` has the number of the target the library is built for; the others have
  fixed numbers, appended and never moved:

  | `std` error | code |
  | :--- | :--- |
  | `io::IoError::NotFound` | the target's `ENOENT` |
  | `io::IoError::PermissionDenied` | the target's `EACCES` |
  | `io::IoError::NotText` | the target's `EILSEQ` |
  | `io::IoError::Outside` | `1000` |
  | `io::IoError::Other` | `1001` |
  | `task::Crashed` | `1100` |
  | `task::TimedOut` | `1101` |
  | `task::OverBudget` | `1102` |
  | `supervisor::Escalated` | `1200` |
  | `cleanup::Failure` | `1300` |
  | `Overtaken` | `1400` |

  `<package>_last_error` renders the failure with its site and its `secondary` list, per thread;
* a text or byte result is **handed over** (`uint8_t** out, size_t* len`), and the caller frees it
  with `<package>_bytes_free(at, len)`; a `Vec` of an `extern` struct or `extern enum` `T` with
  `<package>_<T>_list_free(at, len)`. An empty result is not `NULL`, an absent `T?` is, and with any
  status but `OK` there is nothing to free. A generated binding copies and frees by itself
  ([ADR-284](adr/adr-284.md) D37, D38). The caller may supply the
  **allocator** for everything the library holds across calls or hands over:
  `<package>_set_allocator(alloc, free, ctx)`, where `alloc(size, align, ctx)` hands out a block
  and `free(at, size, align, ctx)` takes it back. It holds where it is called before `init` and
  before any other call; after them, or with a `NULL` function, it is `E_ARGUMENT`;
* an exported `struct` is an opaque handle with `_new`, `_free`, a getter per `pub` field and its
  `extern` methods; text and bytes go in as pointer and length; `T?` is `NULL` for a handle or text, and for a
  number or an `extern` struct a `bool* present` out-parameter beside the value, with the status `OK`;
* a function that may pause is exported **blocking** and **`_async`** with a callback on a library
  thread; a `sync` one only blocking;
* a panic is caught at the boundary, returns a status, and poisons the library until
  `shutdown` and `init` have run; a handle carries a lock, and a re-entrant call on it from a
  callback is a status rather than a deadlock;
* everything that enters is `Untrusted`, the header carries the ledger's hash, and `--locked`
  refuses an ABI change nobody committed;
* a **`pub extern struct`** has C's layout and crosses **by value** — numbers, `bool`, `scalar`,
  payload-free enums, other such structs and an `Array[T, N]` of any of them as fields, every field `pub`, anything else `NK1145`
  with the handle named as the shape; a `Vec` of them is an array in and handed over out;
* a **`pub extern enum`** is a **tagged union** by value, as `#[repr(C)]` lays it out: a `tag` and
  a union with a struct per variant that has fields, each a C value (`NK1145` otherwise), a field
  without a name `_0`, `_1`, …; it crosses as an `extern` struct does, and a `tag` naming no
  variant is `E_ARGUMENT`. Any other `enum` with payload is a handle, read through
  `<prefix>_<Type>_kind` and a getter `<prefix>_<Type>_<Variant>_<field>` per field; a getter on
  a handle holding another variant is `E_ARGUMENT`;
* the symbol prefix is the package's name, or the one `symbol-prefix = "…"` the build sets; no
  declaration renames itself;
* the `_async` form takes a **ticket** (`<package>_op**`, or `NULL`) that `<package>_cancel` cancels
  at the task's next pause point, with `cleanup` run and `done` called exactly once, `E_CANCELLED`
  if the cancellation came first; **many results** are a function taking `fn(item) -> bool sync`,
  whose `false` stops the stream;
* on `target = "wasm32-unknown"` the same declarations make a `.wasm` with a generated `.js` and
  `.d.ts`: the host takes its buffers from `<package>_alloc`, there is no blocking form and no
  `set_allocator`, a pausing entry point is a Promise, and there is **no `extern "wasm"`** — the
  convention is `"C"` on every target;
* `nikaia bind python` writes a `ctypes` binding from the ledger — exceptions for statuses,
  `str`/`bytes` for buffers, classes for handles, generators for streams, awaitables for `_async` —
  `nikaia bind node` writes an N-API module in C and its `binding.gyp`, which the host's toolchain
  compiles — an `Error` whose `code` is the header's name for the status, `string` and `Buffer` for
  buffers, an `i64` a `number` where it is a safe integer and a `bigint` beyond, classes for handles,
  plain objects for `extern` structs, functions for callbacks, a Promise with `cancel()` for
  `_async` — `nikaia bind java` writes one Java 22 source over `java.lang.foreign` (JEP 454,
  [ADR-284](adr/adr-284.md) D34): a `MethodHandle` per entry point made once, exceptions for
  statuses, `String`/`byte[]` for buffers, `AutoCloseable` classes for handles with a `Cleaner` as
  the fallback, `record`s for `extern` structs, a `sealed interface` of records for an `extern enum`,
  a Java `enum` for a plain one, `Optional` for `T?` and upcall stubs for callbacks; its `_async` as
  a `CompletableFuture` and its streams as an `Iterator` are not built yet — and `nikaia bind js` is
  the WebAssembly build's `.js`; there is no second artifact.

### 15.2. Rust Integration (Deep Integration)
The compiler verifies safety properties at the boundary with a Rust crate.

**A value handed to a Rust function may reach a thread that function owns.** A call whose body the compiler cannot see may put what it is given on a thread of its own. A value may cross into a foreign thread only if it may cross any thread. The crossing the compiler can decide about is refused with `NK2502` (C.5), at every number of workers.

The rule reaches as far as the Rust signature is true. Where the compiler reads the signature, a value is crossable by declaration. A narrowing shim is reviewed like the boundary it is.

**A package is offered to Rust as a crate.** With `artifact = "rust-library"` (13.3), `nikaia build` writes an ordinary lib crate named `nikaia_<name>` ([ADR-286](adr/adr-286.md) D23) to `target/rust-library/nikaia_<name>/` and prints the path. Its public API is the package's `pub` items, lowered as they are for a Nikaia program that depends on the package; it depends on `nikaia-std` and the package's own dependencies, and a Rust crate takes it as a path dependency. It is generated: the next build overwrites it. `[features]` (13.3) become the crate's Cargo features ([ADR-393](adr/adr-393.md)). A `[rust-library]` table splices hand-written Rust in (ADR-rust-boundary-1 D23): `root` names a file in the package that becomes the crate root, the directory holding it is copied in unchanged, and the lowered items move under the module `native` names (default `native`); a `root` that does not exist, or the table where the artifact is not a rust-library, is `NK1348`.

**A call into foreign code is judged by what its arguments can reach.** Where no lock is reachable from the arguments, transitively and through the fields of a struct, the call is allowed. Otherwise the call is refused with `NK2503` (C.3, worked through in C.6); the way out is to keep the lock out of the call's reach and hand over a copy of what it needs. A lambda among the arguments is its captures, so whether it touches a lock is read off its body (Part II, 12.3). A foreign function a ledger describes is not subject to this rule.

**"No lock reachable" is an answer, not the absence of one.** Where nothing written down says what a value contains, the question is undecided: C.5's third answer, which is not permission and is handed on. A ledger entry with an empty field list, which is what a type whose fields are Rust has, means *nothing recorded* and not *nothing inside* (13.5).

**Mapping Types**
* Rust `i32` -> Nikaia `i32`
* Rust `i64`, `u8` -> Nikaia `i64`, `u8` — the rest of the numeric surface (Part I, 2.2)
* Rust `&str` and Rust `String` -> Nikaia `String`, whose state the compiler
  picks: a Nikaia `String` crosses to Rust `&str`
  for free, and to a Rust `String` the callee owns by being handed over, as
  the list below
* Rust `&OsStr` as a parameter -> Nikaia `String`: a Nikaia `String` is
  UTF-8, which every platform's `OsStr` holds, so it crosses for free
  (`OsStr::new`). Only into Rust: an `OsStr` or `OsString` handed back may
  hold what is not UTF-8 and is not mapped (the supervisor, 2026-11-19, #2314)
* Rust `Option<T>` -> Nikaia `T?` (Nullable)
* Rust `Vec<T>` -> Nikaia `Vec[T]`, and `HashMap<K, V>` -> `HashMap[K, V]`: a
  Nikaia list crosses to Rust `&[T]` for free, and to a Rust `Vec<T>` the callee
  owns by being handed over, as it is, where the compiler follows it back to
  where it was built: through locals, results, the parameters of functions
  whose every call it sees, and the fields of values built in the package. A
  value taken from a channel or handed back by Rust crosses as it is too. Where
  the compiler cannot follow it - a `pub` function's parameter, a value read out
  of a shared value - the call is refused with `NK2506`, and the program writes
  `.clone()`. The value leaves the task's memory budget at the call. A `Vec<T>`
  or `String` a Rust function hands back is taken over without a copy
  ([ADR-327](adr/adr-327.md) D8)
* Rust `Rc<T>` **or** `Arc<T>` -> Nikaia `Shared[T]`. The compiler decides per
  value which it becomes. A `Shared[T]` handed to a call whose body the compiler
  cannot see is refused; a lock is refused by the same rule. The way across is
  what is inside: a view or a copy.

**A crate is described before it is called.** A call into a crate the manifest
declares with `type = "rust"` that no `contracts/<crate>.contracts` describes is
refused with `NK2504`, once per crate, with the command in the message. A written
type from such a crate counts as a call; a name the build did not declare is left
alone (C.4). `nikaia describe <crate>` reads the crate's `pub` signatures, from
rustdoc-JSON where the toolchain offers it and from the sources where it does
not, and writes a draft entry for every function the program calls and the types
those signatures name, translated by the table above. The draft names what it
could not answer. A version dependency is refused with its reason. The draft is
committed as `contracts/<crate>.contracts` and reviewed like code. It is believed
while the crate's version and source hash hold. A file that hashes differently is
`NK2505`, and the way out is the same command and another review. What a
signature cannot say (`touches`, `locks`) is written fail-closed, and what
neither reader can read is written `?`. What a result looks into is read from the
signature's lifetimes; an entry that still does not say it is `NK2736`. The description's entries are read: the
signature types the call and what it hands back, `throws` makes it a place that
can fail, and `sync` makes it one a `sync` function may not make. A described
crate is a package, and nothing about it is imported. Where the backend
disagrees at a call into a described crate (*not a future*, a `?` on what is
not a `Result`, a `Result` where none was expected), the build says *the
description of `X` does not match the crate*, keeps the backend's words as a
note, and the way out is the same command and another review
([ADR-rust-boundary-1](adr/adr-rust-boundary-1.md) D21).

**A crate may ship its reviewed description.** A crate that keeps a
`nikaia.contracts` beside its `Cargo.toml`, with the `[sources]` it was reviewed
against in a `nikaia.derived` beside it, ships its description. For a `path`
dependency on such a crate, `nikaia describe <crate>` adopts that description
instead of drafting one: it checks that the file's `# crate: <crate> <version>`
line names the crate's version and that every source file hashes as recorded,
and copies both files to `contracts/<crate>.contracts` and
`contracts/<crate>.derived`, saying so. A shipped description that names
another version, or whose sources hash differently, is refused, and the way out
is another review in the crate. The project's copy is the one the build
believes, under the rule above ([ADR-rust-boundary-1](adr/adr-rust-boundary-1.md) D22).

**Thread Safety (Send/Sync)**
Whether a value may cross into foreign code is decided from the Nikaia type of
the argument. No crate metadata is read.

* A type the compiler knows may cross is allowed in a free task
  (`async(detached)`) and in a foreign call.
* A type it knows may not, such as a `Shared[T]`, is refused with `NK2502`
  (C.5); where what it may not cross with is a **lock**, the refusal is about
  the call and the code is `NK2503` (C.6). Either diagnostic names the Nikaia
  type.
* Every other type is C.5's third answer, undecided.

```toml
# nikaia.toml: a Rust crate
[dependencies]
image = { type = "rust", version = "0.24" }
```

```nika
// In code
use image                    // a Rust crate: nikaia.toml declares it with type = "rust"

fn process() {
    // Allowed because the argument is text, and text may be passed to another thread.
    let img = image::open("test.png")
}
```

**A package may call its own Rust** ([ADR-rust-boundary-1](adr/adr-rust-boundary-1.md)
D24-D28). The Rust a package splices in with `[rust-library]` (D23) is reached
from its Nikaia code, test blocks included, by a plain call whose path starts at
the crate root: `rt::config::Config::parse(text)`. The item must be `pub(crate)`
or wider. Like any Rust it is described before it is called, in
`contracts/crate.contracts` with `contracts/crate.derived` beside it, under the
rules of a foreign crate's description; each entry carries `pub = false`, so a
dependent sees none of it, and an entry saying `pub = true` is `NK2508`.
`nikaia describe crate` drafts the entries, and a call with no entry is
`NK2504`, as is a call to an item narrower than `pub(crate)`, which the
refusal and the describer name as such. A Rust module and a Nikaia module of
the package with the same name (a `use` whose prefix is a module of the Rust
root) is `NK2507`: nothing is resolved by order. `std` keeps these entries in `std.contracts`. The file
is separate from `nikaia.contracts` because that ledger is regenerated on every
build (13.5) and these entries are written and reviewed like code.

### 15.3. WebAssembly (WASM) Synergy
WebAssembly runs in a single-threaded host with a linear memory. `wasm32-unknown` is a target without threads, so `user-pool` is one there and cannot be raised ([ADR-threads-v3](adr/adr-threads-v3.md) D7).

**Zero overhead.** `nikaia build --target=wasm32-unknown` produces compact
binaries. The runtime it starts is the I/O worker and nothing else. A
`Shared[T]`'s owner count and a lock are chosen per value as on every target
(Part I 6.2, Part II 12.2): the cheap ones where nothing crosses. The verdict on
a crossing does not move with the target: a call whose body the compiler cannot
see is refused a lock and a `Shared` here too.

**A library for the web** is the same build with `artifact = "c-library"`
(15.1): the `pub extern fn` declarations become the module's exports, a
generated `.js` and `.d.ts` stand where the header would, the host obtains its
buffers from `<package>_alloc`, and a function that may pause is a Promise
driven from the host's event loop. There is no `extern "wasm"`.

`nikaia build` writes `<package>.wasm`, `<package>.js` and `<package>.d.ts`
into `target/nikaia/c-library/`. A page or a Node program imports the `.js`,
hands `load` the module (a `Response`, a promise of one, an `ArrayBuffer` or a
compiled `WebAssembly.Module`), and then calls the entry points by their names:

```js
import * as vcfcheck from './vcfcheck.js';

await vcfcheck.load(fetch('vcfcheck.wasm'));  // instantiates, then calls init()
vcfcheck.greet('Ren');                        // 'Hello, Ren'
vcfcheck.count_lines(bytes);                  // a Uint8Array in, a number out
const counter = new vcfcheck.Counter();       // a handle is a class
counter.bump(2);
counter.close();                              // or left to the FinalizationRegistry
```

Text crosses as a `string`, bytes as a `Uint8Array`, an `i64` as a `number`
where it is exact and a `bigint` where it is not, an absent value as `null`, an
`extern` struct or `extern enum` as a plain object. A status other than `OK`
is thrown as an `Error` whose `code` is the header's name, such as
`VCFCHECK_E_NEGATIVE`, and whose message is the library's last error.

An entry point that takes a callback (`each: fn(ref String) -> bool sync`,
the stream of [ADR-284](adr/adr-284.md) D20) takes a JavaScript function, which
the `.js` calls once per item with the item decoded as above, text as a
`string`; its `false` ends the stream (D21), and the `.d.ts` declares its
type, `(a0: string) => boolean`. The module reaches the function through an
import of the callback's shape, which `load` supplies: a WebAssembly module
calls no function it was not given. What the callback throws, or an answer of
the wrong type, ends the stream, and the call throws it once the module has
returned, as Node's binding does:

```js
vcfcheck.words('a b c', (word) => { console.log(word); return word !== 'b'; });  // a, b
```

The target has no source of randomness of its own, and a keyed map needs one
(ADR-010 D5). Every module imports one function, `env.nikaia_random(ptr,
len)`, and nothing else besides the imports of its callbacks: the `.js`
supplies it in `load` and fills those `len` bytes of the module's memory with
`crypto.getRandomValues`, at most 65536 bytes a call; the module exports the
function behind it, `__getrandom_v03_custom`, which no host calls. A host that loads the
`.wasm` without the `.js` supplies it the same way, even for a module whose
code never asks for random bytes; what asks is a `HashMap` or a grammar that
interns. The keys are drawn once per instance, so they are new after
`shutdown` and `init`, and never written into the `.wasm` (#276).

The target has no clock of its own either. A module whose code reads the
monotonic clock (`time::now`, `Instant::elapsed`) imports
`env.nikaia_monotonic()`, and one that reads the wall clock
(`time::since_epoch`) imports `env.nikaia_wall()`; each returns milliseconds
as an `f64`, and a module that reads no clock imports neither. The `.js`
supplies both in `load`, always: `performance.now()` and `Date.now()`, and a
host that loads the `.wasm` without the `.js` supplies whichever the module
imports the same way. A `time::Instant` there is a reading of the first,
kept in whole microseconds: it never goes back and means something only
within the instance ([ADR-368](adr/adr-368.md) D1, #4291).

A pausing entry point is a function of the `.js` that returns a Promise and
takes, after its arguments, an optional `{ signal }`. Underneath it is the
callback form `<prefix>_<name>_async` (D9) alone, with no blocking form: it
runs the call on the calling thread until the call pauses, and returns. The
host is the module's I/O worker: where the module would wait for a time, it
imports `env.nikaia_timer(id, millis)`, which the `.js` answers with
`setTimeout` and then the export `<prefix>_wake(id)`, which polls every paused
call again. The call ends in the import `nikaia.__nikaia_done(status, ctx)`,
which settles the Promise; an `AbortSignal` that fires calls
`<prefix>_cancel` and `<prefix>_wake(0)`, and the Promise rejects with
`<PREFIX>_E_CANCELLED` ([ADR-284](adr/adr-284.md) D19, D24, D25, #4292).

A file is the host's too (#4338): `fs::read`, `fs::read_to_string` and
`fs::write` import `env.nikaia_io(id, kind, path_at, path_len, data_at,
data_len, flags)`, kind 0 a read and 1 a write, the flags a write's append and
create. The `.js` answers over the origin private file system: the directory
handle `load(source, { storage })` names, else
`navigator.storage.getDirectory()`; then the export `<prefix>_io_done(id,
status, at, len)`, status 0 or the errno of not found, permission or already
exists, polls every paused call again. A read's bytes come in memory the `.js`
took with `<prefix>_alloc`, which the module owns from then on. A name that
leaves its root is `IoError::Outside` before the host is asked (17.1).

Standard output and standard error are the host's too (#4380): the
runtime's buffer writes the bytes it would write, at the same points and in
the same order (ADR-output-buffering-v1), through the synchronous import
`env.nikaia_write(stream, at, len)`, stream 1 standard output and 2
standard error. `Auto` buffering is by line there, there being no terminal
to ask, and every entry point empties standard output before it returns or
pauses. The `.js` decodes the bytes as UTF-8 and, by default, calls
`console.log` (standard output) or `console.error` (standard error) once per
complete line, without its line end; a line not yet ended waits for its end,
or is written as a line when the entry point returns or its Promise
settles. `load(source, { stdout, stderr })` takes a function per stream,
`(text: string) => void`, which receives the decoded text as it is written,
with no line splitting, in place of the console. A module that never prints
does not import `env.nikaia_write`. Standard input stays refused (`NK1404`):
a library takes its input as arguments.

An entry point that hands back a `String`, bytes or a list of structs takes
two slots `int32_t *at, int32_t *len`, which the `.js` allocates before the
call and, for a pausing one, keeps until `done`. When the function returns, the module allocates the result with the allocator behind
`<prefix>_alloc`, writes its offset into `at` and its length (bytes, or
structs for a list, D16) into `len`. The
`.js` then, in `done` for a pausing one, copies the result out (`string`, `Uint8Array` or an array of the
struct's objects) and frees it with `<prefix>_free`. A failed or cancelled
call writes nothing, so nothing is freed. The call gives, or its Promise
resolves to, `string`, `Uint8Array` or `Rec[]`
([ADR-284](adr/adr-284.md) D16, D23, D24, D37, #4337).

A panic in an entry point traps the module, since this target's `std` aborts
and cannot unwind; the `.js` turns the trap into an `Error` with the code
`<PREFIX>_E_PANICKED` and the message and `.nika` site the panic hook wrote
into the last-error buffer, marks the instance poisoned so every later call
throws the same without entering the module, and on `shutdown` then `init`
instantiates the compiled module again with fresh memory, so no call runs on a
heap the trap interrupted; a handle made before the reset is dead
([ADR-284](adr/adr-284.md) D35).
Until 17.2 has its `wasm32` rows, such a library builds only the entry
points that touch nothing outside memory: one whose ledger entry (13.5)
`touches` no `file(path)`,
`stdin`, `stdout`, `stderr`, `args`, `socket`, `env` or `process(p)`
(`lock`, `handle(p)` and `channel(p)` are memory; `clock` has its row, read
from the host). Any other entry point is
refused at its declaration with `NK1404`, which names the target, the resource
and the call that reaches it, and says that the rows of 17.2 are not built for
this target. Each row, once built, takes its resource out of the refusal
([ADR-284](adr/adr-284.md) D36).

**JavaScript Interoperability (`dsl js`)**
Nikaia does not map the DOM to Nikaia structs. A program embeds JavaScript with the `dsl` keyword (Part II, 10.5).

```nika
// main.nika
fn main() {
    let message = "Hello from Nikaia!"

    // The 'js' grammar parses the code. ':msg' is a parameter hole -
    // a deferred parameter, not string interpolation, so the value cannot
    // be spliced into the source text and change its meaning.
    let script = dsl js {
        document.querySelector("#submit").addEventListener("click", () => {
            window.alert(:msg);
        });
    } eod

    // Subject: none ; Config: msg
    script.exec(msg: message)
}
```

---

## Chapter 16: Hardware Instructions (via DSL)

Hardware instructions are **not** part of the Nikaia core language. They are provided by
library-defined DSLs, `dsl backend::x86`, `dsl backend::arm64` and `dsl backend::wasm`, each
of which validates its own operands.

**Before assembly: lanes and instructions as functions** ([ADR-371](adr/adr-371.md)). `std`
offers a portable vector of lanes - loaded from a `Bytes` at a position, checked as that cut and
proved as it is, compared into a mask whose first set lane is a position - with `crc32c` and a
prefetch hint beside it; each has a meaning on every target, an instruction where there is one.
An instruction of one architecture is a safe function of its module, `std::backend::x86::pext(x,
mask)`, callable only in a build for a CPU level that has it and refused elsewhere at compile
time. No `unsafe` is written for any of it; the assembly below is for what neither offers.

`hash::crc32c(crc: u32, word: u64) -> u32` is the CRC-32C (polynomial `0x1EDC6F41`, reflected)
of `word`'s eight bytes, lowest first, continued from `crc`, with no inversion before or after
([ADR-371](adr/adr-371.md) D5). Its value is the same on every target.

`hash::sha256_hex(data: Vec[u8]) -> String` is the SHA-256 digest of `data` (FIPS 180-4) as
64 lowercase hex characters, the same text on every target.

`target::has(i: target::Instruction) -> bool` answers whether the CPU level the program is built for
(`--cpu`, 13.3; without it the target's baseline, never the machine that builds) has the instruction `i`: `Crc32c` (x86-64 from `x86-64-v2`, AArch64 with `crc`),
`Bmi2` and `Avx2` (x86-64 from `x86-64-v3`). In a `comptime` (Part II 10.2) it answers for that
level, not for the machine that builds; at run time it answers the same. A `comptime` result that
reads it is kept per CPU level ([ADR-371](adr/adr-371.md) D6).

`hint::here(value)` says that `value` is computed by this point of the program: the code generator
may not move its computation after it ([ADR-hint-here-v1](adr/adr-hint-here-v1.md)). It changes no
value, returns nothing and is never needed for a program's meaning; it is for a hot loop where a count
of instructions shows the gain. The value must fit one register of the target: an integer, a float, a
`bool`, or a `simd` vector of at most 16 bytes, 32 on x86-64 from `x86-64-v3`. Anything else, a text, a
list, a struct, a tuple, is refused with `NK1420`; for a pair, call it once for each of the two. On
`wasm32` it compiles to nothing, and the width is checked all the same.

### 16.1. Why not a core construct

The core language has no `asm` block and no register constraints. Each backend DSL defines the
operand model its hardware has and the grammar that validates it.

### 16.2. Usage

Assembly uses the standard `dsl` syntax. The assembly DSL uses **immediate capture**
(`meta::capture`, Part II 10.5): it binds variables from the current scope and injects machine
code at the call site. In an assembly block, `val` is the `val` in the enclosing scope.

```nika
use std::backend::x86

fn fast_add(val: i64, ptr: Array[i64]) -> i64 {
    let mut result: i64 = 0

    // The grammar parses the bindings and resolves 'val', 'ptr' and 'result'
    // from the enclosing scope.
    dsl x86::Asm {
        // 1. Binding header - syntax defined by the x86 grammar
        $v = in(reg) val
        $p = in(mem) ptr
        $r = out(reg) result

        // 2. Instructions
        mov $r, $v
        add $r, $p
    } eod

    return result
}
```

The constraint vocabulary (`reg`, `freg`, `mem`, `imm`, clobber declarations) belongs to the
`x86` grammar and is documented with it. A stack-machine backend declares
a different vocabulary: `dsl wasm` has locals and a value stack, not registers.

### 16.3. Consequences

*   **Portability:** the language core makes no assumption about the target's execution model.
*   **Validation:** the DSL parser checks instruction operands at compile time and reports
    errors through the same diagnostics contract as the rest of the compiler (Appendix C).
*   **Optimization:** a backend DSL can emit target-specific or SIMD instructions without any
    change to the language.
*   **`unsafe`:** `unsafe { … }` is a construct, and the word is on Part I 2.1's list. 15.1
    writes it for a call across the C boundary.

---

## Chapter 17: The Standard Library and the Official Packages

The standard library is the core the language stands on: input and output, files, text, collections, tasks, locks, processes, time, the command line and numbers. It consists of universal modules, with the same API on every target, and target-specific capabilities. A format or a protocol is an **official package** (17.3).

### 17.1. Universal Modules
These modules rely on the unified types and behave identically at every value of every build option. Their implementation differs to match the runtime model.

**`std::io` — standard input**

A stream is not a file: the surface has no `map`, no `seek`, no length, and no second read of the same
bytes. Standard input's bytes do not exist until they are read, so a program that wants views into its
input owns the buffer first.

```nika
pub fn read_to_string() -> String throws   // all of it, UTF-8 validated
pub fn read() -> Bytes throws              // all of it, as bytes
pub fn lines(; numbered: bool = true) -> Lines throws  // one line at a time
pub fn read_line() -> String? throws       // the next line; null at the end
pub fn read_exact(n: i64) -> Bytes throws  // exactly n bytes
pub fn byte_lines(; line_cap: i64 = 1048576) -> ByteLines throws  // one ByteLine at a time
pub fn bytes() -> ByteStream throws        // chunks as they arrive

impl Stream {                              // a byte stream, read a buffer at a time
    pub fn stdin() -> Stream               // standard input
    pub fn file(path: ref fs::Path, root: ref fs::Root) -> Stream throws
    pub fn read(mut self, mut into: Vec[u8]) -> i64 throws  // how many; 0 at the end
}
```

**Every read above can be given a deadline** ([ADR-external-waits-v1](adr/adr-external-waits-v1.md)). `read`, `read_to_string`, `read_line`, `read_exact` and `Stream::read` each have a form with `within: time::Duration`; `lines`, `byte_lines` and `bytes` take `within:` as an option that bounds each step. When the time runs out first, the call throws `task::TimedOut` and consumes nothing: bytes that came before the deadline stay in the buffer for the next read. A step of the three walks resumes after it (`resumes(task::TimedOut)`), so a `catch` at the loop's end that handles it reads on. A read without `within:` waits as long as the input stays open and costs what it did. The same holds outside `std::io`: `net::connect`, `net::Listener::accept`, `net::Connection::write`, `net::Stream::read` and `process::Child::wait` take `within:` (their contracts in `std.contracts` are their reference); `write(within:)` that runs out closes the connection, and `Child::wait(within:)` leaves the child running.

`read_line` and `read_exact` read a framed message, a header line and then exactly the body's length of bytes, as LSP's `Content-Length` framing needs: both pause, and both take from the one buffer `lines()` takes from, so the three can be mixed; `null` from `read_line` is the end of the input, and an input that ends before `read_exact` has its `n` bytes is an error, not a shorter result (Part I 6.4). What they read is from outside the program unless the manifest's `[trust]` says `stdin = true` ([ADR-trust-v1](adr/adr-trust-v1.md)), and neither takes a `trusted:` option: a line is proved by a guard ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D16.1).

**`byte_lines` hands out every line as an `io::ByteLine`, text or not**: `bytes`, the line as `Bytes` without its `\n`, and `ended`, whether a `\n` ended it. Every line but the last has `ended == true`; the last has `false` exactly where the input's last byte is not `\n`, so a filter can give its input back byte for byte, and an input that ends in `\n` has no empty line after it. It reads from the one buffer `lines()`, `read_line()` and `read_exact()` read from, so all four can be mixed. Its lines are owned, as `lines()`'s are: a stream's bytes are gone once consumed. A step fails where the input cannot be read, never on encoding, so it has no `NotText` and no `numbered:` option; it counts the lines it hands out in the reader's count, so a later `NotText` from `lines()` or `read_line()` still says its line ([ADR-not-text-v1](adr/adr-not-text-v1.md) Option D). A program that wants the bytes of a line that is not text, a filter that passes it through or a counter of bad lines, walks `byte_lines()` and calls `.text()` on each line's `bytes`.

**A line of `byte_lines` is capped, at 1 MiB unless `line_cap:` says otherwise**, and a longer line is an error, not a cut ([ADR-byte-lines-v1](adr/adr-byte-lines-v1.md) D2-D4). The cap counts the line's bytes without its `\n`; the reader keeps a line's first `line_cap` bytes, reads the rest and drops it, so it never holds more than the cap and one buffer of a line, and memory is bounded without naming a limit. Once it has read such a line to its end, the step fails with `io::LineTooLong`, an error of its own and not a variant of `io::IoError`, whose record `io::LineTooLong(t)` names: `t.head` the line's first `line_cap` bytes, `t.length` its full length without its `\n`, `t.ended` as above, and `t.line` its line, counted from 1 in the reader's count. The step resumes (`resumes(io::LineTooLong)`), so a `catch` at the loop's end that handles it reads on with the next line; a program that does not handle it fails, as with any failed step, and one that wants the cut writes it in the `catch` with `t.head`. A `line_cap` below 1 written as a constant is refused (`NK1400`); a computed one stops the program at the call. `byte_lines(within: d)` takes the same option and hands out the same record.

```nika
use std::io

fn main() throws {
    for line in io::byte_lines() {               // capped at 1 MiB unless line_cap: says otherwise
        print(line.bytes)
        if line.ended { print("\n") }
    } catch {
        io::LineTooLong(t) => eprintln(f"line {t.line}: {t.length} bytes, left out")
        else => throw error
    }
}
```

**`bytes` hands out standard input in chunks as they arrive, as `Bytes`, text or not.** Each step hands out the next chunk, at most one buffer long, in the input's order, and the walk ends at the end of the input; a last line without a newline is in the last chunk as it is. It reads from the one buffer `lines()`, `read_line()`, `read_exact()` and `byte_lines()` read from, so what `read_line()` read ahead comes first. Its chunks are owned, as `byte_lines()`'s lines are. A step fails only where the input cannot be read, never on encoding, so it has no `NotText`. Like the rest of standard input, the chunks are from outside the program unless `[trust]` says `stdin = true` ([ADR-019](adr/adr-019.md) D1, [ADR-trust-v1](adr/adr-trust-v1.md)). It is written over `io::Stream::stdin()`, below.

**`io::Stream` reads input in order, a buffer at a time, and holds none of it whole** ([ADR-stream-buffers-v1](adr/adr-stream-buffers-v1.md) D1). `Stream::stdin()` reads standard input, and what `read_line()` and `read_exact()` read ahead comes first, so a header read with them leaves the rest to the stream; `Stream::file(path, root)` opens a file to be read from its start, and fails where it cannot be opened. `read(into)` puts the next bytes the stream has into `into` and says how many, at most `into.len()` and `0` at the end; it fails only where the stream cannot be read. A `@stream` grammar entry takes a stream as it takes a `String` ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D7). What a stream reads is from outside the program ([ADR-trust-v1](adr/adr-trust-v1.md)).

**`net::Stream` is a connection read so too, and its walk pauses** (#3431). `net::Stream::of(conn)` takes a `net::Connection` and reads it from the next byte its peer sends; `read(into)` is `io::Stream`'s, except that it waits for the peer's bytes, giving the thread up, where `io::Stream`'s blocks, and `0` means the peer closed. A `@stream` entry takes one as it takes an `io::Stream`: the walk awaits each refill in the task it is in, with no thread of its own, so the function it is in pauses (Part I's pause inference). It is its own type so that a walk over standard input or a file stays blocking and costs what it did. A TLS session's plaintext that does not fit a read is held for the next. For now the walk is a `for` whose body does not pause.

**A line that is not UTF-8 fails with `io::IoError::NotText(io::BadText)`, which says where it was.** `what` is where the bytes came from (`standard input`), `bytes` the bad line without its `\n`, a view of the reader's buffer, `offset` its first bad byte's position from the start of the input, counted from 0, and `line` its line, counted from 1. The reader counts the lines it hands out, so `line` is set; `io::lines(numbered: false)` counts nothing per line, and `line` is `null` ([ADR-not-text-v1](adr/adr-not-text-v1.md) D3, D4). `read_line` and `read_exact` share that reader's count. The walk of `io::lines()` resumes after it (`resumes(io::IoError::NotText)`, [ADR-iterator-v2](adr/adr-iterator-v2.md) D9): a `catch` at the loop's end that handles it reads on with the next line.

**A step of `lines` can fail, and the failure leaves the function.** Nothing marks the loop. The compiler requires the enclosing function to declare `throws`:

```nika
use std::io

fn tally() -> i64 throws {          // NK2701 without the `throws`
    let mut n = 0
    for line in io::lines() { n += 1 }
    return n
}
```

A failed read is never indistinguishable from the end of the input. Part I 6.4 refuses that at the closing brace of a block; this is the same refusal at the top of a loop.

**A line that is not UTF-8 is consumed before its step fails, so a caught failure reads on from the next line.** The reader has passed the bad line, up to and including its `\n`, when the step fails with `NotText`. A fresh `io::lines()` or `io::read_line()` after the `catch` starts at the following line. The resume is sound because a `\n` byte never occurs inside a UTF-8 character, so the next newline is a character boundary. Given the four lines `GET /a`, `GET /` followed by the bytes `ff fe`, `GET /c` and `GET /d`, this prints `1: GET /a`, then `1: GET /c` and `2: GET /d`, then `bad: 1`:

```nika
use std::io

fn count() -> i64 throws {
    let mut n = 0
    for line in io::lines() {
        n += 1
        println(f"{n}: {line}")
    }
    return n
}

fn main() throws {
    let mut bad = 0
    let mut done = false
    while !done {
        count() catch {
            bad += 1
            continue
        }
        done = true
    }
    println(f"bad: {bad}")
}
```

The form that handles the failure inside the loop, a `catch` at the loop's end whose `continue` reads on, is [ADR-loop-failure-v2](adr/adr-loop-failure-v2.md) D8. It is specified but not yet built (#3409).

The surface is `std::fs`'s shape minus what a stream cannot keep. A read looks blocking and is not: no `async` on the signature, no `await` at the call. A `for` over `lines()` is the same: each step may pause, nothing in the loop says so, and the thread is given up between lines. On a single-threaded runtime the event loop runs another task while the pipe is empty; with threads the read may resume on a different one. A `sync` function cannot call it (Part II, 12.1), so a `par_iter` body cannot wait on a pipe.

`lines()` yields **owned** text, where a file's lines are views into the mapping they came from
(`fs::map(path, root)` and `.lines()`, below). An iterator may hand out views into a buffer it does
not own, and never into one it does.

There is one standard input, so these are functions rather than a handle. Reading it a second
time yields nothing.

**Provenance** follows the rule files follow: standard input is **Untrusted**. A program that
knows who writes it says `stdin = true` in its manifest's `[trust]` (13.3, [ADR-trust-v1](adr/adr-trust-v1.md)).

**Writing output**

`println(text)` writes a line to standard output, `print(text)` writes without the newline, and
`eprintln` / `eprint` are the same two on standard error. They are in the prelude rather than in
a module. A write that fails (the reader closed the pipe, the disk is full) throws
`io::IoError`; none of the four panics, so a function that prints says `throws` or catches
([ADR-392](adr/adr-392.md)). `println` and `eprintln` write the line and its newline as one
piece, under every buffering, so no other task's output comes into it; two tasks that print
whole lines are accepted, and their lines come in any order ([ADR-races-v1](adr/adr-races-v1.md)
D1).

**Standard output is buffered** ([ADR-output-buffering-v1](adr/adr-output-buffering-v1.md)):
by line when it is a terminal, by block otherwise, and in every mode emptied before the program
waits: when a runtime thread parks, before a blocking read, before standard error is written,
before a child process starts and at every end of the program. `io::stdout().buffering(mode)`
chooses `io::Buffering::Auto` (the default), `Line` or `Block`, and `io::stdout().flush()`
empties it now; both throw `io::IoError`. A write that fails while the buffer is emptied at a
point the program did not call is thrown by its next `print`, `println` or `flush`. Standard
error is not buffered.

Each thread has its own buffer, so a `print` takes no lock. What one `print` or `println` call
writes arrives whole, whatever line ends it holds; at a terminal every call is written at its
end, a line end or not, so a prompt needs no `flush`. Several calls that may not be cut, such as
a record written in parts, go in a `whole` block, which arrives as one piece:

```nika
io::stdout().whole fn {
    print(f"{{\"id\": {id}, ")
    println(f"\"rows\": {rows.len()}}}")
}
```

Into a pipe, the output of different threads arrives in blocks of whole calls; their order is
open. Starting a child process and the end of the program empty every thread's buffer; a panic
empties its own thread's.

The argument is an ordinary interpolated string (Part I, 2.5), so a hole is written where the
value goes and `{{` is a literal brace:

```nika
print(f"{name}: ")
println(f"{count} rows")
```

`print` is for output composed piece by piece, where a newline after every fragment would be wrong.

**`std::time` — a span of time**

A span is made by a method on an integer and read back by its mirror on the
span ([ADR-150](adr/adr-150.md) D2, D5):

```nika
use std::time

fn main() throws {
    let timeout = 90.seconds()          // also nanos, micros, millis, minutes, hours
    time::sleep(timeout)
    println(f"{timeout.in_minutes()}")  // 1: whole units, cut off
}
```

`in_hours`, `in_minutes`, `in_seconds`, `in_millis`, `in_micros` and
`in_nanos` answer an `i64`; a span longer than an `i64` counts reads as `i64::MAX`, as a count too
large to make a span saturates. A span has the integers' `saturating_add`,
`saturating_sub`, `saturating_mul(n)`, `min` and `max` (ADR-402): below zero is
no time at all and past the longest span stays there, where plain `+ - *`
stop the program. `time::sleep` pauses, and gives the thread up while it does.

**`http` — a package, not a module of `std`**
An HTTP/1.1 server: `GET` and `POST`, bodies by `Content-Length`, connections kept alive between requests. Chunked bodies, TLS, HTTP/2 and a client are not built. `http` is not part of `std`: it is a package reached by path, `http = { path = "../http" }`.

`http::listen` stands on `net::serve`: each connection is a task, on one thread at `user-pool = 1` and on the pool at more. A panic in a handler ends its connection with `500` where the response has not begun, and the server goes on. `http::serve(listener, handler; …)` does the same on a listener the program bound with `net::listen`: it can read the address first (port `0`), and a client it starts after the bind is never refused for coming too early ([ADR-net-serve-v1](adr/adr-net-serve-v1.md) D11).

```nika
use http

fn main() throws {
    // Starts a server on 127.0.0.1:8080.
    // The code looks the same at every `user-pool`; only the threads differ.
    // The handler is a trailing lambda, outside the parentheses. There is one,
    // and it looks at the path and decides.
    http::listen("127.0.0.1:8080") fn(request) {
        if request.path() == "/" {
            return http::Response::text("Hello World")
        }
        let who = request.query("name") ?? "world"
        return http::Response::text(f"Hello, {who}")
    }
}
```

**The handler and the request.** A handler is a lambda, so its arguments follow Part I 5.3: the
first and only one is the request. It returns an `http::Response`, a value with named fields built
where it is returned: `http::Response { status: 400, content_type: "text/plain", body: "id is
required" }`. `http::Response::text(body)` is a 200 in plain text, and `http::Response::not_found()`
a 404. The limits are options after the `;` with defaults, and a program names only what it
changes: `body_cap`, `head_cap`, `head_timeout`, `body_bytes_per_second`, `idle_timeout` and
`connections` ([ADR-http-server-v1](adr/adr-http-server-v1.md) D2, D5-D7,
[ADR-net-serve-v1](adr/adr-net-serve-v1.md) D13).

**Timers.** The whole head of a request arrives within `head_timeout` (10 s), counted from the
accept for a connection's first request and from the first byte for a later one. A body keeps
`body_bytes_per_second` (500) on average since its first byte, after a start-up period. Past
either the server answers `408` and closes. Between requests a connection waits `idle_timeout`
(75 s) and then closes; under load the server may end a connection early, only by saying
`Connection: close` on its next response. A connection handed to another protocol, a WebSocket
after its upgrade, is that protocol's.
`examples/hello-http/` is a server built this way.

**Decided, not built yet** ([ADR-service-v1](adr/adr-service-v1.md),
[ADR-http-v1](adr/adr-http-v1.md), [ADR-http-layers-v1](adr/adr-http-layers-v1.md),
[ADR-http-body-v1](adr/adr-http-body-v1.md)): what follows, to the end of this module's description,
except the last paragraph on the request's views. A server is given a **service**, an ordinary struct,
and offers its `pub` functions:

```nika
pub struct Orders { db: shop::Db }

impl Orders {
    pub fn get(self, id: i64) -> Order throws { … }                       // GET /orders/{id}
    pub fn list(self, caller: User) -> Vec[Order] throws { … }            // GET /orders
    pub fn create(self, customer: i64, items: Vec[Item]) -> Order throws { … }  // POST /orders
    @service::Allow(Right::CancelOrder)
    pub fn cancel(self, id: i64) -> Order throws { … }                    // POST /orders/{id}/cancel
    @service::Internal
    pub fn rebuild_index(self) throws { … }                               // not offered
}

fn main() throws {
    http::Server(Orders { db }; caller: User)
        .get("/health") fn { "ok" }
        .listen(":8080")
}
```

**The URL follows from the names, the method from what the function does.** The struct's name is the
first segment, words joined by `-`:

| Function | Request | Success |
| :--- | :--- | :--- |
| `list(…)` | `GET /orders` | 200 |
| `get(id)` | `GET /orders/{id}` | 200 |
| `create(…)` | `POST /orders` | 201 |
| `update(id, …)` | `PATCH /orders/{id}` | 200 |
| `delete(id)` | `DELETE /orders/{id}` | 200 |
| another, with `id` | `/orders/{id}/cancel` | 200 |
| another, without `id` | `/orders/open-orders` | 200 |

A function without a result answers 204. The last two rows are GET where the function only reads and
POST where it changes something; the compiler works that out from the function's touch set (13.5). A
`get` or `list` that changes something is refused while the program is built. One that may write on
the side, an access log or a usage counter, says so: `@service::Incidental` on the function that
writes, or `@service::Read` on the one that is offered.

`id` comes from the path. The other parameters come from the query for GET and DELETE, and from the
body for POST and PATCH: a single struct is the body, several are members of it. A default makes a
parameter optional.

**Who may call.** `caller:` names the type of who is asking, and then every function needs a valid
caller; `@service::Public` opens one function to everybody. A parameter of that type is filled by the
server. `@service::Allow(right)` asks the caller's `may(right)` before the function runs, in every
protocol. A right to one object, "their own order", is ordinary code in the function. Without
`caller:` the whole service is open.

An error answers as `application/problem+json`: 400 for a value that does not convert, 401 without a
valid caller, 403 without the right, 404 for not found, 415 for a format the server does not name, 422
for what the service refuses, 500 for a failure, without a text and with the error logged.

**The exception is a route at the server.** It takes a function of the service, which is then reached
there instead of by its derived URL, or a handler of its own:

```nika
http::Server(Orders { db }; caller: User)
    .delete("/orders/{id}", Orders::cancel)
    .get("/orders/{id}/label?copies") fn(id: i64, copies: i64 = 1, user: User) -> Bytes throws { … }
    .get("/files/{path...}")          fn(path: fs::Path, agent: Header[http::USER_AGENT]?) -> http::File { … }
    .post("/newsletter")              fn(data: Body[Address], key: Header["X-Api-Key"]) { … data.value … }
    .listen(":8080")
```

**A handler gets only what its signature declares.** The method is the call - `.get`, `.post`, `.put`,
`.patch`, `.delete`, and `.route(methods, path)` for several - and the path, a `comptime` parameter
(`fn get[F: Fn](self, comptime path: String, handler: F)`, Part I 4.6), names the values it carries; a
path that does not read is refused at the string in the call:

| In the path | Means |
| :--- | :--- |
| `{id}` | a whole segment |
| `{year}.pdf` | part of a segment |
| `{path...}` | the rest of the path, last; its value without the leading `/`; `/files/` matches with `""` |
| `?expand` | a query value named as the parameter |
| `?page-size={page_size}` | a query value whose name on the wire differs |

A parameter of that name gives the type and, with a default, makes the value optional; a value that
does not convert answers `400`. A name the path gives no parameter, and a plain parameter the path
does not name, are refused while the program is built. The raw path is split at `/` before each
segment is decoded; a `.` or `..` segment or a `%2F` in a rest answers `400`, and nothing is
normalised. A literal segment wins over a partial one, a partial one over `{name}`, `{name}` over
`{name...}`; two routes as specific as each other are refused while the program is built, whatever
their parameters' types, and so is a route that meets a derived one. There are no optional segments.

What a handler returns is what answers the request:

| returns | becomes |
| :--- | :--- |
| `String` | 200, `text/plain; charset=utf-8` |
| `html::Raw` | 200, `text/html; charset=utf-8` |
| `Bytes` | 200, `application/octet-stream` |
| `Response` | itself |
| nothing | 204 |
| any other type | 200, in the format the request accepts |
| `T throws` | the value on success; an error as above |

Every other input is a type implementing `http::Extract`, whose `extract` declares its own inputs
as typed parameters. The caller's type is found the same way:

```nika
impl http::Extract for User {
    fn extract(cookie: Cookie["session"]) -> User throws {
        return sessions::load(cookie.value) ?? throw http::Reject(401)
    }
}
```

`Header[name]` and `Cookie[name]` take the name on the wire as a value parameter (Part I 4.6);
`http` declares the standard names as constants, and a name not of a header's form is refused while
the program is built. Only `http`'s own extractors read the raw request; a failed one answers its
`Reject`'s status and the handler does not run. `Body[T]` names no format: `Content-Type` chooses
the one a body is read in and `Accept` the one a result is written in, among the server's
`formats`, and another answers `415`. A format that cannot express `T` is refused while the program
is built. A wrapper is read with `.value`. An input no parameter declares is not reachable; a
handler that needs the raw request declares `request: http::Request`. Shared values reach a handler as
`State[T]`, filled from the server's `state:`, which holds one value per type; a service keeps what it
shares in its fields. The service's functions, the paths, every parameter and every extractor's inputs
are read while the program is built (Part II 10.3), and an API description is made from them.

**Work around the answer is a layer** ([ADR-http-layers-v1](adr/adr-http-layers-v1.md)): a value given to
the server, `.layer(http::Compress())`, whose kind implements `http::Layer` with any of three phases.
`before(…typed inputs…) -> R throws` runs before the handler and may refuse or answer itself;
`after(r: R, response) -> Response` changes the response; `observe(exchange)` reads method, path,
status, time and sizes after the response is sent. The handler runs at most once, and only the
runtime starts or cancels it: no layer calls, skips or repeats it. `before`s run in written order,
at once only where neither depends on the other's result and their effects stand whichever refuses.
`after`s run one by one, innermost first, and an error response passes through them too; a failing
`after` either lets the response pass or turns it into a `500`, as its layer declares, and after a
stream's first byte a failure ends the connection. `observe` cannot change a response; what waits
for it is bounded, and past the bound an observation is dropped and counted. A timeout, a body's
size limit and a panic's `500` are `std`'s layers. A server's layers wrap everything it answers, and
the first one written is the outermost. Two `after`s writing one header, and a layer whose inputs a
request cannot give, are refused while the program is built.

A status code, a header or a body of the handler's own is a `Response`, built where it is
returned: `http::Response { status: 400, body: "id is required" }`, with headers a field like the others.

**A body need not be bytes the program allocated.** `Bytes` is the shared buffer of Part I 6.6
and `Mapped` derefs to it, so a page mapped once, outside the handler and handed to the server as
state, is a body that costs a reference count per request. The handler answering with it duplicates
the handle rather than moving it:

```nika
use std::fs
use http

fn main() throws {
    let page = fs::map("index.html", fs::Root::Dir("site"))
    http::Server(state: [page])
        .get("/") fn(page: State[fs::Mapped]) { page.value }
        .listen("127.0.0.1:8080")
}
```

**A response may be a file the program never read:** `http::File("index.html", fs::Root::Dir("site"))` is a body whose
bytes go from the page cache to the socket without entering the process. Its `Content-Type`
follows the extension. Its length, and any failure to open it, are settled before the status line.
Whether the transfer is `sendfile(2)`, a mapping or an ordinary read is the library's choice at
run time. `http::File` is unavailable under TLS and under HTTP/2.

**When the request names the file, the name and its root arrive together.** A download route:

```nika
// The request chose this name; the call says which directory it may not leave.
http::File(request.query("file") ?? "", fs::Root::Dir(store))
```

Every `std` function that takes a path takes its root right after it, with no default:
`http::File` like `fs::map`, `fs::read` and `fs::write`. The root is an `fs::Root`: `Dir(store)`,
under which the joined name is resolved and compared component by component, or `Anywhere`, which
performs no check and is listed per site by `--trust` (on `nikaia build` and `nikaia lower`); a name from outside the program under `Anywhere` is a raw sink (14.2, `std::fs`). A name that leaves its `Dir` is
`io::IoError::Outside`, and the handler answers 404. The call refuses; it does not rewrite. Under
`Dir`, nothing is inferred about where the name came from; a `../../etc/shadow` is stopped at the call, before
the headers are written. Whether `fs::map` trusts the file's content is a different question.

What the library keeps between requests is bounded, dropped when the file's identity or
modification time changes, and sized by the operator rather than the program. A page that must be
held for certain is mapped by the program itself, outside the handler, as in the mapped-page example
above.

The request's strings are **views** into the bytes the connection read: `path()`, `header(name)`
and `query(name)` yield a `String` that is a view, so a parameter used inside the request's scope costs nothing and
one kept past it has to be owned (Part I, 6.6). `query` and `header` return the nullable type of
Part I 3.5 rather than an empty string, and `method()` returns an enum rather than a string.

A handler does I/O, so it is not `sync`. It carries no `async` marker and no `await`; the build
option chooses the executor and nothing else.

**`html`** (an official package, 17.3)

HTML escaping, on which a template's contract rests.

```nika
pub fn escape(text: String) -> String from text  // for a text node or a quoted attribute
pub fn is_plain(part: String) -> bool           // none of the five characters `escape` handles
pub struct Raw                                  // "this is already markup"
impl Raw {
    pub fn(keep markup: String) -> Raw          // html::Raw(markup): the audit point
    pub fn escaped(text: String) -> Raw         // markup made by escaping `text`
    pub fn as_str(self) -> String               // the markup, to write it out
}
pub trait Render { fn render_into(self, mut page: String) sync }  // what may stand in a hole
pub enum HtmlError { NotPlain(String) }         // a part from outside that is not plain (14.2)
```

A template grammar escapes **every hole, unconditionally**. No flag at a hole turns it off, and
trusted provenance exempts nothing. The one way to say a value is already markup is to give it
the type `Raw`, so the decision is made where the value is built rather than where it is used.
`html::Raw` is a raw sink (14.2): each part of `markup` from outside the program meets
`html::is_plain(part)`, none of the five characters below, or `untrusted-markup` admits it (13.3).

`escape` handles the five characters that change what HTML means in a text node or a quoted
attribute value, `&`, `<`, `>`, `"` and `'`, and returns its input unchanged when none of them is
present. It does **not** make text safe inside `<script>`, inside CSS, in an unquoted attribute or
in a URL. A hole in one of those positions is a compile error naming the position.

**The template, and where it is compiled.** `dsl html { … } eod` is compiled where it is
written: the body is split into literal markup and holes at compile time, and the output is plain
string building. The escaping is a compile-time property. The holes are escaped by the package, so the
file writes `use html`; a template without it is `NK1117`.

```nika
use html

fn row(name: String, shade: String) -> String {
    return dsl html {
        <tr class="{shade}"><td>{name}</td></tr>
    } eod
}
```

`{{` is a literal brace, the same rule an interpolated string follows. The framing whitespace —
the newline after `{` and the indentation before `} eod` — is not markup and is removed;
whitespace inside the body is kept exactly.

What may go in a hole is decided by the **type**, through the `Render` trait: a `Raw` renders
itself, text renders escaped, a type of the program's own implements `html::Render`, and a type
with no impl cannot be placed in a template. The compiler emits the same call for every hole; the type chooses. The rule holds on every hole,
including one whose type the checker does not know.

**Control flow is written as an element:**

```nika
<table>
<for row in :rows><tr><td>{row.id}</td><td>{row.message}</td></tr></for>
</table>
```

`:rows` carries the colon because it is **captured from the enclosing scope**: the colon is
where the template's names end and the program's begin. The loop runs over the captured
collection and borrows rather than copies. The position check runs through a loop's body; a hole
in a `<script>` is refused inside a loop too.

**`std::fs` (Compiler Magic)**
File system access looks **blocking**. The compiler transforms each call into a **non-blocking** state machine backed by the runtime's reactor. User code never blocks the thread and never writes a callback.

Every function below may fail for environmental reasons, so every one of them `throws` (Appendix A.1). **What they throw is `io::IoError`**, with `NotFound`, `PermissionDenied`, `NotText` — which carries an `io::BadText`: where the bytes came from, the bad line as a view, the first bad byte's offset and its line, counted on the failure path where the whole input is in hand ([ADR-not-text-v1](adr/adr-not-text-v1.md) D1, D2) — `Outside` — where a name would leave the `fs::Root` it was given — and `Other`. A handler that only passes the failure on names nothing; one that takes it apart writes `use std::io` and `io::IoError::NotFound(p)`. None of them takes an `async` marker, and none is awaited.

**Whole-file access**

```nika
// Subject: the path, and the root it may not leave ; Config: options
pub fn read(path: Path, root: Root) -> Bytes throws                  // whole file, as bytes
pub fn read_to_string(path: Path, root: Root) -> String throws       // whole file, UTF-8 validated
pub fn walk(path: Path, root: Root) -> Vec[Path] throws             // every file under a directory
pub fn canonical(path: Path, root: Root) -> Path throws         // the absolute name, links and . and .. resolved
pub fn write(path: Path, root: Root, data: Array[u8]; append: bool = false, create: bool = true) throws
```

**A path is an `fs::Path`** ([ADR-319](adr/adr-319.md)): a file name in the platform's own
encoding — the bytes as they are on Unix, WTF-8 on Windows, UTF-8 where names are Unicode. Text
stands wherever a `Path` is asked, as a view without a copy, so a literal or a `String` is a path.
A `Path` is made from text, by the operating system (`walk`, `read_dir`, a program's arguments,
the environment) or by the operations on one: `==` against a path or text, `starts_with`,
`ends_with`, `file_name`, `extension`, `with_extension`, `parent`, `join`, `strip_prefix` and `parts`,
each handing back a `Path`. Paths have an order, so a `Path` is a key of an ordered map or set
(`BTreeSet[fs::Path]`, `BTreeMap[(fs::Path?, i64), T]`) and of a hash map: whole parts are
compared one after the other, each by its bytes, which is the order `==` agrees with
([ADR-319](adr/adr-319.md) D9). `p.strip_prefix(base)` is the rest of `p` after the whole parts of
`base`, or `null` where they do not lead it; it reads no file system. `p.parts()` is the `Vec[Path]` of
the whole parts in order, the root first where there is one, `..` as written and `.` only where it leads; joined again they
make a name `==` to `p`, and it reads no file system either (ADR-319 D10). `fs::canonical(path, root)`
is the absolute name with every link, `.` and `..` resolved; it throws `NotFound` for a name that
does not exist and, under `Dir(store)`, `Outside` where the resolved name leaves the store. There is no constructor from arbitrary bytes, so no call fails for a name's encoding. An
`f"…"` builds a `Path` where its use asks for one (Part I 2.5). `p.to_text()` gives the
`String`; it `throws io::IoError::NotText` for a path whose source is the operating system, on
every target, and never for one made from text. `p.display()` gives text for showing, with `�`
for what is not text, and never fails. `NotFound`, `PermissionDenied` and `Outside` carry the
name as a `Path`, `Other` carries a message, and `Root::Dir` holds a `Path`.

**Every path names its root.** `root` is an `fs::Root`. `Dir(store)` resolves the name under
that directory and throws `io::IoError::Outside` where it would leave it; `Outside` is a case of
`io::IoError`, not an error type of its own. `Anywhere` performs no check. `--trust` (on `nikaia build` and `nikaia lower`) lists
every site that writes `Anywhere` or `Dir("/")`. There is no default and no exception for a
literal: a relative name is resolved against the working directory. A call that leaves the root
out is refused with `NK1101`, whose help names both forms.
`fs::map(path, fs::Root::Anywhere)` is the form for a command-line program whose path the
operator typed, read with `cli::args()` under `[trust] args = true` (13.3). A path under `Anywhere` or `Dir("/")` is a
raw sink (14.2): it takes no part from outside the program, whatever its text, unless
`untrusted-paths-anywhere` or the key of its operation admits it (13.3). So is the directory of
`Dir(p)` with `p` from outside ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D11).

**A directory of one's own.** `pub fn scratch() -> Root throws` makes a fresh, empty directory and
hands it back as `Dir`, so what is written under it is checked to stay there
([ADR-testing-v1](adr/adr-testing-v1.md) D10). Under `nikaia test` it is inside the test's own directory and is
removed with it (14.1); elsewhere it is a new directory under the system's temporary directory.

**A root for a directory one walks.** `root.join(part)` is a root for the directory `part` under
`root`, under the same check: `Dir(dir)` becomes `Dir(dir.join(part))` and `Anywhere` stays
`Anywhere`, so a name `read_dir` hands back is opened under it and a link planted in the directory
that points out of it throws `Outside` ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D13).
`root.path()` is the directory of a `Dir` as an `fs::Path`, for a program's argument, and `.` for
`Anywhere`, which hands a name to the operating system as written, so `f"{root.path()}/x"` names the
file `root` opens for `"x"` under either root ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D12).

**`std::path` — a path from outside proved by a property of its own**

```nika
pub fn is_component(p: String) -> bool sync   // one component: no `/` or `\`, not empty, `.` or `..`
pub fn is_below(p: String) -> bool sync       // relative: no root, no drive letter, no `..` component
```

`path::is_component(p)` holds for one component of a path, with no separator, never empty, `.`
or `..` ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D14). `path::is_below(p)` holds for a path
that stays below the directory it is joined to: relative, with no root, no drive letter and no
`..` component, so `.` is below ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D14). Both are pure,
and a guard on either is a fact after it, as `html::is_plain`'s is ([ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md) D7);
neither says where a symlink points, which under `Dir` the run time check does.

**A directory walk.** `walk(path, root)` hands back every file under the directory `path`, as
names relative to it with `/` between the parts, sorted, so two runs over one tree agree
([ADR-rust-boundary-1](adr/adr-rust-boundary-1.md) D14). Directories are not listed, and each is visited once, so a link
back up the tree ends the walk. Under `Dir(store)` the root holds for every name the walk finds:
an entry that leads out of it, a symlink pointing away, is left out rather than failing the walk.
It throws where the directory itself cannot be read; a name that is not text is handed back
like any other. A name it hands back opens under the same root: `fs::read_to_string(name, root)`
after `fs::walk(".", root)`.

**The reactor.** `read`, `read_to_string` and `write` go through the runtime's reactor. Where the
machine has a completion queue, the kernel performs the operation and reports when it is done;
otherwise the runtime's own I/O thread performs it. Which one serves is decided when the program
starts, never when it is compiled, and an operator may pin it (13.3b). The reactor runs before
the program's first statement, so an operation costs no thread start and no thread wake-up.
`map` is not on the reactor: it hands back pages the operating system owns. A read is a slot the
caller polls rather than a call that blocks its thread, and the executor runs something else
while it is in flight. Two reads are put in flight together by `async` (Part I 8.1.2), never by the
compiler.

`read` returns **`Bytes`**, not a `Vec[u8]`: one shared buffer, and slices that outlive its scope are tethered to it (Part I 6.6). A parser can therefore hand back thousands of names that all point into a single allocation.

`Bytes` is a language type, written bare, and is one reference-counted buffer over memory it allocated, a `Vec[u8]` handed over (`Bytes(v)`, no copy), or a mapping. A tethered slice keeps its buffer alive in whatever keeps the slice; nothing is written for it.

**Reading a large file: `map`, and the grammar**

There is no `fs::lines` and no `fs::bytes`. A program maps the file and walks the lines of its text. `fs::map(path, root)` owns the pages, `.text()` checks them once, and `.lines()` borrows views of them: tethered `String` views, no allocation per line, constant memory.

```nika
let data = fs::map(path, fs::Root::Anywhere)
for line in data.text().lines() { … }
```

A file that is a **record per line** is read with the grammar protocol: `@frame(boundary: "\n")` says so, and the grammar drives itself over the pages, in parallel at more than one worker (Part II, 10.7).

`map` is a compile error on `wasm32-*`.

**Handles**

```nika
pub fn open(path: Path, root: Root; write: bool = false, append: bool = false,
            create: bool = false, truncate: bool = false) -> File throws
```

`File` implements `Cleanup` (Part I, 6.4): the compiler flushes and closes it at the end of the scope, on the normal path and while an error is bubbling up, and a flush that fails surfaces as an error. A program calls `close()` explicitly where it handles that error at a precise point.

```nika
impl File {
    pub fn read(mut self, mut into: Array[u8]) -> i64 throws
    pub fn write(mut self, data: Array[u8]) -> i64 throws
    pub fn line(mut self, text: String) throws      // text and "\n" in one write; a "\n" in text panics
    pub fn flush(mut self) throws
    pub fn seek(mut self, to: Seek) -> i64 throws   // Seek::Start(n) | Current(n) | End(n)
    pub fn len(self) -> i64 throws
    pub fn close(self) throws                        // explicit opt-in; otherwise Cleanup does it
}
```

**A file written in whole lines from several tasks** ([ADR-races-v1](adr/adr-races-v1.md) D2):
two places that write the same file only through `line`, each on a handle opened with
`append: true`, are not refused by `NK2104`; each line lands at the file's end whole, and the
order of the lines is open. Any other write to that file meets as before.

**Memory mapping**

```nika
pub fn map(path: Path, root: Root) -> Mapped throws     // read-only memory map
```

`Mapped` derefs to `Bytes`, so a mapped file is a tethered buffer like any other: it may be given wherever a `Bytes` is taken, read or kept, at a count, and the file stays mapped while any holder lives. The pages are the buffer, nothing is copied, and `fs::map` checks nothing. **`m.text()` is the mapping as text:** the first call checks UTF-8 over the whole of it and throws `io::IoError::NotText` with the earliest bad byte; later calls hand back the same view without checking again. A cut, `m[a..<b].text()`, checks only that cut. A grammar run over a mapping checks the text it reads, and a byte that is not UTF-8 is an error at its position ([ADR-016](adr/adr-016.md) D5).

**Retention.** A slice that escapes the mapping's scope tethers to it, and a tether keeps the whole map alive. The compiler warns where a small extract outlives a large buffer and suggests `.clone()` ([ADR-tether-v1](adr/adr-tether-v1.md) D6). The mapping is released once the last tether is gone, which may be later than the end of the block that created it. Slices that never leave that scope cost nothing and hold nothing. At process exit a read-only mapping with nothing observable attached to it is left to the operating system rather than unmapped page by page.

**Availability is a property of the target, and of nothing else.** `fs::map` is available at every value of every build option on any target whose platform provides memory mapping: a single-threaded program compiled for Linux, macOS or Windows maps files exactly like a parallel one. On `wasm32-*` `fs::map` is a **compile-time error**. What `std::fs` offers on `wasm32-*` in place of `fs::map` is decided with that target (17.2).

**Metadata and directories**

```nika
pub fn exists(path: Path, root: Root) -> bool throws
pub fn metadata(path: Path, root: Root) -> Metadata throws   // len, is_dir, is_file, modified, links, file_id
pub fn read_dir(path: Path, root: Root) -> DirEntries throws
pub fn create_dir(path: Path, root: Root; recursive: bool = false) throws
pub fn remove(path: Path, root: Root; recursive: bool = false) throws
pub fn rename(from: Path, to: Path, root: Root) throws       // both names under one root
pub fn copy(from: Path, to: Path, root: Root) -> u64 throws
pub fn copy_between(from: Path, from_root: Root, to: Path, to_root: Root) -> u64 throws
```

`copy_between` copies a file from one root into another: `from` is resolved under `from_root` and `to` under `to_root`, each refused as `Outside` where it leaves its own root, and the copy keeps the file's permission bits ([ADR-platform-layer-v1](adr/adr-platform-layer-v1.md) D4, D7).

`m.modified()` is the last modification as a `time::Duration` since the Unix epoch, on the wall clock `time::since_epoch()` reads, and zero where the platform does not say; `m.links()` is the number of hard links, `1` off Unix; `m.file_id()` is the device and inode as `(u64, u64)?`, the same for two names of one file, and null off Unix ([ADR-319](adr/adr-319.md), #922).

**Availability by target**

Every value of every build option has the same `std::fs` surface; only the target changes it.

| API | Native | `wasm32-*` |
| :--- | :--- | :--- |
| `read`, `read_to_string`, `write` | yes | yes — backed by OPFS |
| `open` | yes | yes — backed by OPFS |
| `map` | yes | **compile error** — the platform has no memory mapping |
| `exists`, `metadata`, `read_dir`, `create_dir`, `remove`, `rename`, `copy`, `copy_between`, `free_space` | yes | yes — OPFS, within the origin's sandbox; they pause on `wasm32-unknown` (17.2) |
| stdio: `print`, `println`, `eprint`, `eprintln` | yes | yes — `console.log` / `console.error`, or `load`'s `stdout` / `stderr` (15.3); standard input is refused |

`std::thread` (17.2) and `fs::map` are barred only by the **target**.

The `wasm32-*` column is the decision, not yet the whole build: on `wasm32-unknown`, `read`, `read_to_string` and `write` are built, done by the host over OPFS (15.3, #4338); a library entry point there that reaches a file through any other call is refused with `NK1404`, which names the call (15.3, [ADR-284](adr/adr-284.md) D36). A name is checked against its root by component, nothing canonicalised, before the host is asked: one that leaves its root is `IoError::Outside`. `Root::Dir(d)` is the directory `d` under the OPFS root, made by a write where it is missing; `Root::Anywhere` is the OPFS root itself.

**`std::collections` — and where keys come from**

**The ordered and the hashed collections offer the same entries**
([ADR-collections-v4](adr/adr-collections-v4.md)). `BTreeMap` has what `HashMap`
has apart from hashing, and `BTreeSet` what `HashSet` has: `m.entry(k)` with
`or_insert`, `or_insert_with`, `or_default` and `and_modify` on both maps, and
`s.extend(items)` on both sets, as on `Vec`. `or_default()` is
`or_insert_with(fn { V() })`, for a `V` made with no arguments: a collection,
`String`, a number, `bool`, or a struct every field of which has a default;
another `V` is `NK1102` ([ADR-collections-v4](adr/adr-collections-v4.md) D10). `extend` takes a list, a set or a
sequence of owned elements, and keeps them; `s.extend(xs.clone())` copies the
elements, never a list in between. A whole `Bytes` handed to one that holds
bytes is copied out of and lent, as its cut is, so it is used again after the
call. Only what depends on order (`first`, `last`) is the ordered kind's alone.

**A set is walked as a list is** ([ADR-collections-v4](adr/adr-collections-v4.md)
D9): `s.iter()` lends the elements one at a time, the sequence `Vec::iter()` is,
so `any`, `all`, `filter`, `map`, `count` and `collect` follow. A `BTreeSet`
hands them back smallest first and from either end (`rev`); a `HashSet` in no
order, as `HashMap::keys` does, so a program that prints them says which order
it means.

Every input carries a **provenance**, because the compiler knows where a buffer came from (Part I 6.6):

* **Untrusted**: someone the program cannot vouch for may have chosen these bytes. HTTP requests, sockets, IPC, rows read back from a database, standard input, every file read while the program runs, the variables of the environment a CGI host fills (`HTTP_*` and RFC 3875's meta-variables) and the whole environment where the manifest declares it untrusted ([ADR-397](adr/adr-397.md)), and the command line, `cli::args()` and `main`'s parameters ([ADR-399](adr/adr-399.md)).
* **Trusted**: the build or the operator chose these bytes. The project's assets read while building (`asset("…")`), the rest of the environment ([ADR-397](adr/adr-397.md) D1) and a source the program's manifest names in `[trust]` ([ADR-trust-v1](adr/adr-trust-v1.md)).

A value inherits the provenance of the buffer it comes from, and a collection takes the most cautious provenance of everything put into it. Where the compiler cannot tell, across a dynamic call or from a foreign library, the answer is Untrusted.

**The log escapes untrusted text** ([ADR-398](adr/adr-398.md)). Where untrusted text reaches `eprint`, `eprintln`, a `panic` or `assert` message or an uncaught error, control characters, the line separators U+2028 and U+2029, bidirectional controls and the backslash are written in string-literal form (`\n`, `\\`, `\u{1b}`). In an f-string each hole goes by its own provenance; trusted text is written as it is, and nothing is refused. `text::escape_control(s)` gives the same escaping to a log the program writes itself, and `--trust` lists every call that escapes. Standard output, files and sockets are data and are not touched.

The hasher follows from the provenance: untrusted keys get a keyed hash with a per-process random seed, and trusted keys get a fast one. Within that, the keys' shape picks the function: a fixed-width type, text of a known length, or text of unknown length. A program may name its own with `hasher:` where it makes the map, and `--trust` lists the choice for every map ([ADR-316](adr/adr-316.md)). Nothing else about the map changes: same table, same API, and keys are always compared in full.

**One map, one hasher, decided for the whole package** ([ADR-010](adr/adr-010.md) D9). Maps that a value passes between - a field and the map it is initialised from, a parameter and its argument, a result and what receives it, two maps compared with `==`, the arms of one `if` or `match` - are hashed the same way, and get the keyed hash if any key that reaches any of them is untrusted. The compiler decides it after reading every file of the package: which file builds or fills a map, and the order the files are read in, change nothing. A map whose declaration is not part of a `pub` item's signature or type has one hasher at every use of that declaration.

**At the package's boundary, each use chooses, as with a generic.** A map in the signature of a `pub` function or method, or in a `pub` type, takes the hasher of the map handed in or taken out at each use, in the package and in its callers; a function has one hasher for each group of its positions that its body makes one map, so two maps it only reads from one another may be hashed differently. The package's ledger says what each such function puts into those maps (13.5, `maps`), and a caller counts it with its own keys. A map in a trait method's signature, in a described crate's signature or in a binding for another language always gets the keyed hash. So does a map a `pub` function or method hands on to one of those, or to a private function with a map of its own, and the maps of a `pub` type one of whose methods hands a map of `self` on to one. Rust code that names a `pub` Nikaia type holding maps gives one type argument per map, in the order its fields declare them, `nikaia_std::hash::Fast` or `nikaia_std::hash::Keyed`; one it leaves out is `Keyed`.

Two maps that must be hashed the same way but are made with two different `hasher:` choices are refused with `NK1246`.

**The program has the last word, in its own manifest:**

```toml
# A benchmark reading a file it generated itself.
[trust]
args  = true
files = true
```

`[trust]` says the program's operator chose those bytes (13.3, [ADR-trust-v1](adr/adr-trust-v1.md)); no call says it. The table, and every call it covers, is recorded in the ledger. A grammar for a wire format can pin the floor for everyone who uses it, `@untrusted grammar HttpHeaders`, so that no application can lower it ([ADR-010](adr/adr-010.md) D3-D4).

`--trust` (on `nikaia build` and `nikaia lower`) prints where the program's bytes came from, which source said so, and which hasher its maps got:

```text
$ nikaia lower 1brc.nika --trust
input provenance: trusted
    fs::map is trusted: `files = true` in nikaia.toml:4, at 1brc.nika:7
hash for a map keyed by the input: fast, fixed seed - no adversary chooses these keys
```

An untrusted map is seeded randomly, so **its iteration order is not stable between runs**. A program that needs an order asks for it explicitly.

**Other key modules:**
* **`std::text`**: what text says, written in Nikaia (`std/text.nika`).
  `text::parse_i32(s)`, `parse_i64`, `parse_u8`, `parse_u32`, `parse_u64`,
  `parse_f32` and `parse_f64` are the number the whole of `s` writes, or
  nothing where it writes none or one the type does not hold:
  `text::parse_i32(s) ?? 0`. An integer is an optional sign and decimal digits,
  and an unsigned one takes no `-`; a float adds an optional `.` and digits and
  an optional exponent, `e` or `E`, or is `inf`, `-inf` or `nan` in any case
  (`NaN`, `-Inf`). No space,
  no `_`. `text::digit_value(c)` is one digit's
  value. A text whose shape has to be explained when it is wrong is a grammar's
  to read, with `dec[T](p)` (Part II 10.8).
* **`json`** (an official package, 17.3): serialization using compile-time code generation, with zero-allocation parsing where possible.
* **`std::cli`**: parsers for command-line arguments, environment variables and ANSI terminal colours. It reads the words into `main`'s parameters and checks `main`'s preconditions before the body runs (Part I 5.5); `cli::args()` returns every word as given. The words are untrusted, `main`'s parameters too, unless the program's manifest says `[trust] args = true` ([ADR-399](adr/adr-399.md), [ADR-trust-v1](adr/adr-trust-v1.md)).
* **`std::env`**: the process's environment. `env::var(name: String) -> String?` is the
  variable's value, null where it is unset, empty or not Unicode; `env::temp_dir() -> fs::Path`
  is the directory for temporary files; `env::current_exe() -> fs::Path?` is the program that was
  started: under `nikaia run` and `nikaia test` the toolchain, a built program itself, null where the
  platform cannot give it; `env::current_main() -> fs::Path?` is the file the program stands in as:
  the `.nika` file `nikaia run` was given, the project's entry point, the test's file, a built program
  itself ([ADR-program-path-1](adr/adr-program-path-1.md)). The toolchain hands both over in
  `NIKAIA_EXE` and `NIKAIA_MAIN`; `env::var` calls them null, `env::vars` leaves them out and no child
  inherits them. `env::vars(prefix: String) -> [(String, String)]`
  lists every variable whose name starts with `prefix`, as (name, value) pairs sorted by name. The
  prefix is required, so a program asks for the variables it uses and not for every secret beside them;
  `env::vars("")` lists all of them, and says so. It sees what `env::var` sees: a variable that is empty
  or not Unicode is left out, never a panic, so the list holds no name `env::var` calls null. All five are
  `sync` and touch `env read`, so a read of the environment conflicts only with a change to it
  (13.5, [ADR-touch-kinds-v2](adr/adr-touch-kinds-v2.md) D4). A variable's value is the operator's, trusted, with no marker at the call
  ([ADR-397](adr/adr-397.md) D1), except where a stranger is known to choose it: a name a CGI host
  fills (`HTTP_*`, `QUERY_STRING`, `REMOTE_ADDR` and RFC 3875's other meta-variables), a name the
  compiler does not know while building, and an `env::vars` prefix such a name can start with are
  untrusted, as standard input is (17.1, D2); `[build] environment = "untrusted"` (13.3) makes every
  value untrusted (D4). A program started with more rights than its caller (setuid, setgid, file
  capabilities: `AT_SECURE` on Linux, `issetugid()` on macOS and the BSDs) ends before `main` with
  exit status 1 unless its manifest declares the environment untrusted (D3); the question is asked by the crate `crates/unsafe/privileged-start` ([ADR-218](adr/adr-218.md) D1), which holds its `unsafe`. `std` does not change the environment of the running program (no
  `set_var`): a child gets another one through `process::Command`'s `.env`, `.env_clear()` and `.env_remove`
  ([ADR-243](adr/adr-243.md) D5).
  **The values may be secrets** (tokens, passwords, keys): do not print, log or send the list as it
  is. A job runner that sets variables from a stranger's input controls the program before `main`
  (`LD_PRELOAD`, `PATH`), and `sudo` with `env_keep` starts no privileged start: neither is caught by
  provenance (ADR-397 §5).
* **`std::net`**: low-level TCP sockets for building custom protocols — `listen`,
  `connect`, `accept`, `read`, `write`, and `net::Stream`, a connection read as a
  byte stream that a `@stream` grammar entry walks (17.1, `std::io`). Everything that waits gives the thread up,
  `connect` too, so one thread serves many connections at every number of workers.
  An address is `host:port`, an IPv6 host in brackets (`[::1]:8080`); a host
  that is no IP address is resolved by the platform's resolver, and `connect`
  tries each address it gives in turn ([ADR-net-syscalls-v1](adr/adr-net-syscalls-v1.md)).
  **What comes off a socket is `untrusted`.**
  `net::serve(at) fn(conn) { … }` accepts connections and runs each in a task of
  its own; every protocol, `http` among them, stands on it ([ADR-net-serve-v1](adr/adr-net-serve-v1.md)).
  No number of connections is configured: a strategy, `net::Admission`, decides
  beside the hot path how many are open, from what the runtime counts; `std`
  provides an adaptive one and a package may provide another. At the system's
  ceiling or over the limit the server stops accepting, and never ends for it.
  A read can carry a deadline; `serve` sets no idle limit of its own, which is a
  protocol's to set. An error a handler ends with is a detached task's error
  (Part I 8.2): printed in the long form, and a fatal one replaces the exit
  status at `main`'s end ([ADR-351](adr/adr-351.md) D6).
  **An address is a `net::IpAddr`** ([ADR-ip-address-v1](adr/adr-ip-address-v1.md)):
  an `enum` of `V4(Array[u8, 4])` and `V6(Array[u8, 16])`, the bytes in network
  order, read by a `match`; it copies, and `==` and a map's key compare it by
  its bytes. `net::IpAddr::parse(text)` takes a `Bytes`, a text's `bytes` or a
  piece of either and hands back the address it writes, or `null`: a dotted
  quad whose four parts are 0 to 255 with no leading zero, or an IPv6 address
  in RFC 4291's text, with at most one `::` and a dotted quad as its last two
  groups. `a.mask(bits)` keeps the first `bits` bits and zeroes the rest, 0 to
  32 for an IPv4 address and 0 to 128 for an IPv6 one; outside that it panics,
  and a constant width no address takes is refused (`NK1401`). `a.is_v4()` and
  `a.is_v6()` say which it is. `a.to_text()`, and a hole of an `f"…"`, write
  the dotted quad, or RFC 5952's form of an IPv6 address: lower case, no
  leading zeros, the longest run of two or more zero groups as `::` (the first
  where runs tie), and an IPv4-mapped address as `::ffff:a.b.c.d`. All of it is
  Nikaia; `conn.peer_addr()` hands back the peer's `(net::IpAddr, i64)`, its address and port, one
  conversion from the host's address where it crosses over (D3), where
  `conn.peer()` keeps its text.

* **`http1`** (an official package, 17.3): HTTP/1.1's **text half** — where a head ends, what its lines
  say, which header the client sent, what the query string says, and where the
  body starts. It reaches no socket, so everything in it is `sync`: a program
  reads bytes with `net` and hands them over. It is not a `std` HTTP module;
  **the protocol is the `http` package's**. It is named `http1` because a
  program reaches a *package* by the word `http`.

### 17.2. Availability by Target
Some modules are available, or behave restrictively, depending on the target. *Note (2026-12-01): this section also depended on the build option `user_parallelism`, removed by [ADR-threads-v3](adr/adr-threads-v3.md).*

**`wasm32-unknown` has rows only for `std::fs`, `std::thread`, standard output and error, and the clock so far**, and of `std::fs` only `fs::read`, `fs::read_to_string` and `fs::write` are built: the host reads and writes the whole file over OPFS (15.3, #4338). **Standard output and standard error** are built: they reach `console.log` and `console.error`, a line at a time, or the functions `load` was given (15.3, #4380); standard input stays refused. `net`, `process` and `env` have none yet. **The clock** is read from the host (15.3): `time::now`, `Instant::elapsed` and `time::since_start` read `performance.now()` through the import `env.nikaia_monotonic`, and `time::since_epoch` reads `Date.now()` through `env.nikaia_wall`; `time::sleep` waits through a host timer, `env.nikaia_timer`, answered by `<prefix>_wake` (15.3). Until a row is built, a library for this target (15.3) refuses, with `NK1404`, every entry point whose ledger `touches` names that resource; an entry point that touches only memory builds, a pausing one as a Promise ([ADR-284](adr/adr-284.md) D36).

**On `wasm32-unknown` a file call pauses** ([ADR-blocking-calls-v1](adr/adr-blocking-calls-v1.md) D4). The target has no threads, so no thread can wait for the host; `fs::exists`, `metadata`, `read_dir`, `create_dir`, `remove`, `rename`, `copy`, `copy_between` and `free_space` are suspension points there, and their contract entries say `pauses-on = ["wasm32-unknown"]` (13.5). A `sync` function, a door or a `par_iter` lambda that calls one is refused with `NK2202` in a build for that target, with two hints: call it before the `sync` part and hand in its result, or build for a level where it does not pause.

```
error[NK2202]: `bytes_of` is `sync`, and `fs::metadata` can pause on `wasm32-unknown`
  help: call `fs::metadata` before the `sync` part and hand its result in
  help: or build for `wasm32-unknown-v2`, where it does not pause
```

**A target has levels** (D5). A level is the target plus what its hosts are required to offer, written `<target>-v<N>`; the plain name is the base level. `wasm32-unknown-v2` requires the host to suspend WebAssembly on a Promise (JS Promise Integration), and on it the file calls are blocking calls again, not suspension points.

**A target without an operating system** is one more column of this section. `user-pool` is one on it. `fs`, `net`, `process`, threads and memory mapping do not exist on it, and neither does the `http` package, which is built on `net`. Everything the language itself is carries over: `async`, a free task as a coroutine, the four doors, `Cleanup`, `Seen`, grammars, `comptime` and Chapter 16's assembly. The emitted Rust is `no_std`, the executor is the target's with interrupts as wakers, an interrupt handler is a `fn() sync` that touches no lock, a lock is a critical section the length of its block, and a build may forbid allocation after start.

* **`std::process`**: starting another program and waiting for it
  ([ADR-process-command-v1](adr/adr-process-command-v1.md), which keeps
  [ADR-243](adr/adr-243.md)'s rules). **A command is a value**
  (D1): `process::command(program, args)` makes a `process::Command`, each
  link returns a new one and changes nothing in place, so a half-built command
  is kept, passed and reused, and building it runs nothing. Only an ending
  starts a process (D3): `.run()` runs it to the end and hands back its exit
  `code`, whether it was `ok`, its `stdout` and `stderr` as text, and what the
  run cost: `elapsed`, the `Duration` from its start to its end on the
  monotonic clock; `user_time` and `system_time`, the processor time it used;
  and `max_rss_kib`, the most memory it held resident in KiB, an `i64?` that
  is `null` where the platform does not report it. Each figure is that one
  program's ([ADR-368](adr/adr-368.md)), as the operating system reports it;
  on Linux `max_rss_kib` is never below the most memory the caller had held
  resident before it started the program. A non-zero exit is an answer and
  not a failure; what throws `io::IoError` is a program that cannot be
  started, or output that is not UTF-8. `.text()` hands back its standard
  output where it exited with `0`, and throws `process::ProcessError` naming
  the program, its code and its captured standard error otherwise. The wait
  gives the thread up, so other tasks run while the program does. A call of
  `process::run` or `process::spawn`, the functions this replaced, is refused
  with the edit to the chain, `NK2732` (D6).
  **The child's environment** (ADR-243 D5-D8) is the caller's, changed by
  links in a fixed order, whatever order they are written in: `.env_clear()`
  starts it empty instead; then each name of `.env_remove(name)` is taken
  out, which after `env_clear` does nothing; then each `.env(name, value)` is
  set in the order written, a later one replacing an earlier one of the same
  name, and a name both removed and set is set. `.envs(pairs)` and
  `.env_removes(names)` are the same as their link once per entry, in the
  list's order. Names are compared as the platform does: byte for byte on
  Unix, without regard to case on Windows. `.dir(path)` is the directory it
  starts in. **The program is a raw sink**
  ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D10): a `program` from outside the
  program is refused, `NK1308`, unless `[allow] untrusted-program` admits it; a
  literal, a constant and a value of the operator's environment pass, and the
  help writes a `match` over literal names. **The start of each argument is a
  raw sink too** ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D18): an element of `args` whose first part is from outside is refused,
  `NK1308`, unless `process::is_operand(part)` (it starts with neither `-`
  nor `/`) guards it or `[allow] untrusted-option` admits it; an element
  whose first part the program wrote, such as `"--output=" + name`,
  `"./" + name` or a path of a `Dir`, passes. A leading `/` is refused on
  every target, since a Windows program reads it as an option (`findstr
  /G:file`, D18 item 6), and a literal `"--"` earlier in the list ends only
  the `-` options, so it does not prove an outside element after it. A
  function that checked `process::is_operand` of the value it returns hands
  back the proof (D14). Under `raw-sinks = "warn"` an unproved element
  written in the list literal, or a list bound or handed on whose elements
  are not in sight (each element then asked), is checked where it runs, in a
  function that `throws` or under a `catch` that guards the call: one that
  `process::is_operand` refuses makes the ending start nothing and throw
  `io::IoError::Other` naming it (D7). Each step of a joined command is
  checked so (ADR-process-command-v1 D5). A `program` with no path separator is looked up on the
  **caller's** `PATH` as it is at the call, never on the child's, and started
  by the full name found. A name that is empty or holds `=` or a NUL, or a
  value that holds a NUL, is invalid: every entry is checked before anything
  starts, and the ending then starts nothing and throws `io::IoError::Other`
  naming every invalid entry; a literal one is refused while building
  (`NK1286`). `env_clear` only decides which variables the child sees: it
  runs as the same user with the same rights and reach, and it is not a
  sandbox; a program that needs a variable to start (`SystemRoot` on
  Windows) does not get it back.
  **A deadline** (ADR-243 D9): `.within(span)` bounds the run, every step of
  a joined command. At the deadline the program and everything it started are
  killed and `run` hands back its `Output` with `timed_out` `true`, `code`
  `-1` and `ok` `false`; `stdout` and `stderr` hold what was written until
  then. Without `within`, `timed_out` is `false`. On Unix such a program runs
  in a process group of its own, which `SIGKILL` ends as a whole; a program
  that leaves the group is not reached, and a terminal's interrupt does not
  reach the group. On Windows the program itself is killed. `.group(true)`
  starts it in a process group of its own without a deadline.
  **Its streams** (ADR-243 D10, ADR-process-command-v1 D2): `.stdin(input)`
  is what the program reads: `process::Input::Closed` (the default), an input
  at its end at once; `Inherited`, the caller's own standard input; `File(path)`,
  the file opened for reading before the start; or `Text(s)`, which the
  ending writes while it reads the output, so a program that writes before it
  reads does not block, and then closes; a program that ends before it has
  read all of `s` is no failure. `.stdout(stream)` and `.stderr(stream)` each
  say where that stream goes: `process::Stream::Captured` (the default) into
  `Output` as text, or `Inherited`, the caller's own stream, which the program
  writes as it runs; an inherited stream is `""` in `Output`. `within` bounds
  a run with inherited streams too. A stream may also be `Discarded`, the
  null device; `File(path)`, a file created or truncated before the program
  starts (ADR-243 D11); `Append(path)`, a file written at its end; either is
  `""` in `Output`; `Tee(path)`, captured and written to the file; or
  `IntoStdout` / `IntoStderr`, where the other stream goes. A stream sent
  into itself is refused while building, `NK2730`. A file that cannot be
  opened starts nothing and throws the `io::IoError` naming its path. The
  path is read from the caller's working directory, not from `dir`, and it is
  a raw sink like every path the program opens
  ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D11): one from outside is
  refused, `NK1308`, unless `[allow] untrusted-paths-write` admits it.
  **Joined commands** (ADR-process-command-v1 D4): `.pipe(next)` makes this
  command's standard output `next`'s standard input, both running at once;
  `.and(next)` runs `next` after this one only if it succeeded, `.or(next)`
  only if it failed. A pipe fails when any step fails: `ok` is true only when
  every step exited with `0`, and `code` is the code of the last step that did
  not; a step that ends because the next one stopped reading is no failure.
  Its captured standard error is each step's in the order of the steps, its
  standard output the last step's. `and` and `or` answer as the last command
  that ran, its captured output after that of the commands before it. No
  step runs a shell.
  **A program started and not waited for** (ADR-243 D11, ADR-process-command-v1
  D3): `.spawn()` starts it and hands back a `process::Child` at once, with
  the same links and rules, so the same command starts the same child; a
  spawned command with a deadline is refused while building, `NK2731`.
  A joined command spawned is one `Child` over every step, each in a process
  group of its own: `wait()` answers as its `run` does, `kill()` ends every
  step, and a step not yet started then starts no more.
  `child.id()` is its process id, an `i64`; `try_wait()` its exit code once it
  has ended, `kill()` ends it (as a group where it was started with
  `.group(true)`), `wait()` waits and hands back its `Output`, its captured
  streams read lossily, and `wait(within: d)` waits at most `d`. A spawned
  program outlives the caller: neither dropping the `Child` nor the caller's
  end stops it. Its captured streams are read only while the caller runs, so
  one that should outlive it takes `Discarded`, `File` or `Inherited` streams.
  `process::exit(code)` throws `process::Exit(code)`, a fatal error
  (Part I 7.1), with `code` an `i64` from `0` to `255`; it never returns a
  value, and a function that calls it says `throws`
  ([ADR-345](adr/adr-345.md)). Arriving at the end of `main`, it ends the
  program on the path a return from `main` takes (A.2), with exit status
  `code`. In a task it ends the task, and whoever joins the task receives it.
  A code outside the range is a panic; a constant outside it is refused with
  `NK1116`.
  **No shell** ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D9): `std` runs no
  shell, on any platform. A call to `process::shell` is refused, `NK1314`, and
  the help writes the command as `process::command(program, args).run()`.
* **`std::time`**: a span of time and a clock. `5.seconds()` (also `hours`,
  `minutes`, `millis`) is a `time::Duration` ([ADR-150](adr/adr-150.md)), and
  `time::sleep(d)` waits it out. `time::now()` reads a monotonic clock as a
  `time::Instant`; `i.elapsed()` is the `Duration` since it, `b.since(a)` the
  one from `a` to `b`, zero where `b` is earlier. An `Instant` never goes back,
  says nothing about the calendar, and means something only within the run
  that read it. A `Duration` also reads as `d.in_nanos()`, an `i64` saturated
  at its largest value as the other `in_*` readers are ([ADR-368](adr/adr-368.md)).
  `time::since_epoch()` reads the wall clock, the `Duration` since the Unix
  epoch: it compares with `fs::Metadata::modified`, but it is not monotonic and
  measures no span within a run ([ADR-368](adr/adr-368.md)).
* **`std::thread` / `async(detached)`**:
    * **On a target with threads:** full concurrency. The primary mechanism is `async` (Part I 8.1.2).
        * **Strict implicit move:** ownership of the ordinary data used inside an `async(detached)` block is transferred to the new task. A handle on a shared value is the one exception and is duplicated instead, so the name outside keeps working (Part I 6.2).
    * **On `wasm32-*` and a target without an operating system:** direct use of `std::thread` is a **compile-time error**.

The runtime starts its I/O workers and nothing else; the pool for user code, sized by `user-pool` (13.3b), starts at the first spawn that needs it. At `user-pool = 1` no worker starts, a task interleaves in the executor and no user code runs concurrently; at more a task runs on a thread of the pool.

> Interleaved is not concurrent.

**`db` (an official package, 17.3: the protocol, and nothing else)**
`db` holds what two database drivers must agree on without depending on one another: the `Connection` and `Transaction` traits, the `Statement` protocol a `dsl` block's prepared statement speaks, and the values a row may carry: the language's numbers, `bool`, `String`, `Bytes`, and `T?` for `NULL`. **No SQL, no grammar, no dialect**: the compiler knows none. A dialect is a grammar in a **driver package** (`sqlite`, `postgres`, a vendor's own), which also brings the DDL grammar for the schema, the connection and the target adapter.

* **The driver checks the query while the program is built.** `dsl sqlite::Sql(schema: APP) { SELECT name, email FROM users WHERE age >= :min_age } eod` hands the statement and a schema file (a `comptime` asset) to the driver's grammar. A missing table or column is a build error at the query, every `:hole` is a typed named parameter, and the grammar returns a description of the statement (`meta::Statement`), from which the compiler derives a **row type** with named, typed fields (Part II 10.5). No live database is opened while building; whether the one opened at runtime still matches the file is the driver's check at `open`.
* **Zero-blocking guarantee:** database operations pause without a mark in the source. They never block the event loop, nor the compute scheduler where there is one.
* **Architecture adapter**, the driver's: on native targets the runtime's own I/O thread carries the blocking calls; on the web a **Web Worker** with **OPFS** (Origin Private File System) does, so a persistent database runs in the browser without freezing the UI thread.
* **No expression capture and no object-relational mapper**: a query in memory is the `Seq` combinators, the row type is the mapping, a migration is a SQL file. Dynamic SQL is a driver's `raw(text)` with untyped, `Untrusted` rows. `db::raw` is a raw sink (14.2): its values go as `parameters:`, and each part of `text` from outside the program meets `db::is_identifier(part)`, `[A-Za-z_][A-Za-z0-9_]*`, or `untrusted-sql` admits it (13.3).

```nika
use sqlite                                    // a driver package, not `std`

comptime APP = asset("schema.sql")            // the schema, read while building

fn query_data() throws {
    // Transparently starts the required sidecar (thread or worker). The
    // connection is typed by the schema it was opened for (ADR-database-v2), so a
    // statement checked against another schema is refused at `execute`.
    let db = sqlite::open("app.db"; schema: APP)

    // The driver's grammar checks the statement against the schema while
    // the program is built, and declares the columns; the row has fields.
    let active_users = dsl sqlite::Sql(schema: APP) {
        SELECT name, last_login FROM users WHERE last_login > :since
    } eod

    for u in active_users.execute(db; since: 0) {
        println(u.name)
    }
}
```

### 17.3. Official Packages

`json`, `toml`, `csv`, `html`, `http1`, `gzip` and `db` are **official packages**: maintained with the toolchain and shipped with it, each with a version of its own, and published as every package is (`nikaia_json`, 13.3). `std` lists them with the version this toolchain ships. A `use` of one that neither `[dependencies]` nor a directory of the project names takes it in at that version and records it in `nikaia.lock`; a `[dependencies]` entry names another version. A single file outside a project takes one in by its `use` too, and has no `nikaia.lock`. `json`, `toml` and `csv` each read a text into values and write values into a text. A program carries only what it calls, whether it is in `std` or in a package.

An official package's source is `packages/<name>/` in the toolchain's repository, with a version of its own.

**`json`.** `json::read[T](text)` reads a text into a `T` and throws `json::Error` where it fails; `json::write[T](value)` writes a `T` as text, fields in declared order. `json::Error` has the form of a grammar's `ParseError` (Appendix C): the line and the column, and the stack of what was being read there, its object members and list elements written as a path (`$.contacts[3].email`). `json::read[T]` forwards to the entry `Json::read[T]` of the package's `pub grammar Json`, which the compiler emits once per `T` and which fills each struct with `members[S]` (Part II 10.8, [ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md)); `json::write[T]` is generated from `T::fields` while the program is built (Part II 10.3). A member matches the field of its name, or the name `@json::Name` gives; never by position. A member given twice is an error where the text is read; a member `T` has no field for is skipped. A field with no member takes its default if it has one (Part I), is `null` if its type is a `T?`, and is otherwise an error where the text is read. A member that is `null` goes into a `T?`; for any other field it takes the field's default if it has one, and is otherwise an error. A field's type is `bool`, an integer or float type, `String`, a declared struct, an enum whose variants carry nothing (written as the variant's name), or a `T?`, `Vec[T]` or `Map[String, T]` of one; any other is `NK1250`, a type with a text form of its own (`json::Value`, `time::Instant`) and a variant that carries a payload among them.

For JSON whose shape no struct declares, `json::parse(text)` reads into a `json::Value` and throws `json::Error` as `read[T]` does. A number in a `Value` is kept as its text and converted when it is asked for as a type (`as_i64`, `as_u64`, `as_f64`); the members of an object keep their order.

```nika
comptime SCHEMA = asset("contact.schema.json")
struct Contact { name: String, email: String? }
let c = json::read[Contact](text; schema: SCHEMA)
```

A `schema:` is a JSON Schema read while the program is built; `T` is checked against it by the same rules and a mismatch is `NK1251`.

**`gzip`.** `gzip::decompress(bytes)` takes a whole gzip stream (RFC 1952) and gives its text; a `gzip::Decoder()` takes it in chunks and gives it in pieces of at most 64 KiB. A stream is one member or several, so a bgzip file (`.vcf.gz`) is read whole; zero bytes may stand after the last member. `feed(chunk)` takes the next chunk, which may end anywhere; `piece()` gives the next piece, or `null` where the decoder needs another chunk; `end()` throws where the stream is cut off. The CRC-32 and the size of each member are checked, and a damaged stream throws `gzip::Error`: what is wrong (`fault`) and at which byte of the input (`offset`), after the text before it has been given. Every function is `sync` and touches no file, so the package builds for `wasm32-unknown`. It does not compress.

```nika
use gzip
use std::io

fn main() throws {
    let mut decoder = gzip::Decoder()
    for chunk in io::bytes() {
        decoder.feed(chunk)
        while true {
            let piece = decoder.piece() ?? break
            print(piece)
        }
    }
    decoder.end()
}
```

---

# Appendix A: Error Hierarchy

Nikaia distinguishes between errors caused by the environment, which are recoverable, and bugs in the program logic, which are not.

### A.1. Recoverable Errors (`throws`)
Errors arising from external circumstances, such as a missing file or a network timeout.
* **Mechanism:** declared in the function signature with `throws`.
* **Handling:** enforced by the compiler through `catch{}` blocks or propagation.

### A.2. Unrecoverable Errors (`panic`)
Errors indicating an inconsistent program state: an index out of bounds on a **list** (a map read through the brackets is a `T?` and never panics); division by zero; **arithmetic overflow**; a handle a C declaration claimed and C did not hand back (15.1); and an explicit `panic()`.

An overflow is in this list at **every** build. In a chain whose lambdas touch nothing, it may stop the chain after its last element instead of at its own, and still names its own line (Part I 4.5). A loop that only adds the elements of a long list of `i64` may be checked a block at a time ([ADR-checked-sum-blocks-v1](adr/adr-checked-sum-blocks-v1.md)); it still stops at the element that overflows. Where a program means to wrap or to stop at the limit, it says so by name (Part I, 2.2). A conversion is not in the list: one that can lose a value is written `as` only where it is shown to fit (`NK1241` otherwise), and `checked_i32` and `truncating_i32` are how a program asks for the rest (Part I, 2.2).

A constant that cannot fit the type it is given is refused with `NK1116`, and a division whose divisor is a constant zero is refused with `NK1118`. Neither takes a case out of the list: a divisor the compiler cannot evaluate is divided by at run time, and a zero there is unrecoverable. The compile-time refusal replaces the run-time message only where no program had to run to know it (C.1).

A panic depends on where it happens and on the `target`:

| Where | Panic Behavior | Consequence |
| :--- | :--- | :--- |
| **a task** | **The task ends** | At every number of workers ([ADR-net-serve-v1](adr/adr-net-serve-v1.md) D12). Its cleanups run, and the program goes on. A value a lock held for it is poisoned and never read (Part I 6.3). |
| **`main`** | **The program ends** | The stack unwinds and the cleanups run. |

**How the program ends.** `main` ends by returning, by an error that leaves it, or by a panic. An error that leaves it is `process::Exit(code)` (17.1) or another error, which is exit status `1` (Part I 7.1). Returning and an error take one path: the values `main` and every frame below it hold die in order and their cleanups run (Part I 6.4); the tasks nobody joined run to their end and the parked cleanups run, both bounded by `cleanup-deadline`; then the process ends, with `0` after a return, `code` after `Exit` and `1` after another error. **Before `main` runs**, a word that does not fit its parameters or breaks one of `main`'s preconditions ends the program with **exit status 2**, one line on standard error and the short usage; nothing of the body has run and no cleanup is owed (Part I 5.5). Built with `skip-free-at-exit:on` (13.3), the values that die after `main`'s last statement are not freed; they still die in order and their cleanups run, and nothing else on this path changes ([ADR-348](adr/adr-348.md)). The panic hook does not run for an error. A task does not end the program: an `Exit` that arrives in one ends the task and goes to whoever joins it (Part I 8.2). A **detached** task's error is printed on standard error in the long form; if it is fatal, its code replaces the status `main` ends with, after `main` has ended and before the drain, the first such error counting. The drain and `cleanup-deadline` are unchanged ([ADR-346](adr/adr-346.md) D6).

**One end that is not a panic and is not success either.** A `cleanup-deadline` that expires ends the program with **exit status 70** (`EX_SOFTWARE`) and a message naming every resource whose cleanup was cut off, delivered on the panic path: standard error and the panic hook. An error `main` ended with is printed before it. No build option and no runtime configuration turns that into a `0`. `cleanup-deadline = "0"` does not drain and therefore never expires.

The `target` decides independently: on `wasm32-unknown` a panic is a **trap** and the
module is done, whatever `user-pool` says. A build with `artifact = "c-library"` unwinds instead (15.1): every entry point catches the panic and returns `E_PANICKED`, and the library is poisoned until `shutdown` and `init` have run. A library built for `wasm32-unknown` traps too, since that target's `std` aborts; its generated `.js` keeps the same contract over the trap (15.3, [ADR-284](adr/adr-284.md) D35): the panic hook has written the message and site into the library's last error, the call throws `E_PANICKED` with that text, every later call throws it too, and `shutdown` then `init` instantiate the module again with fresh memory.

**The third build option changes nothing on this page.** `reentrancy-check` (13.3) decides whether a compiled program notices a lock taken while a lock is held. Taking one is refused at build time, so in a program the compiler accepted the check cannot fire; if it fires, the refusal has a hole. The re-entrancy panic Part II 12.2 describes for a `Local` lock is that check, so the table above has no row for it. 

On **every** panic path, including the abort and the WASM trap, the application's **panic hook** runs first (Part I, 7.2): one global `sync` handler receiving message, location and stack trace, for crash dumps and reports. It runs before aborting even under `panic = abort`.

**The abort names the `.nika` line.** Every program carries a table of
generated line to Nikaia file and line, and the hook looks the site up before it
prints anything. An overflow, an index out of
bounds and a written `panic()` all read
`src/main.nika:2: the program stopped: attempt to multiply with overflow`, and
never name a generated file. In a task the sentence is `a task stopped:`, because the
program goes on (ADR-net-serve-v1 D12). A location the table does not know, such as a panic
inside `std`'s own Rust or a foreign crate's, is left in the words of whoever
wrote it.

**A proof that does not hold stops the program too.** Built with
`proven-bounds-checks:keep` or `proven-overflow-checks:keep` (13.3), a check the
compiler proved is the language's own check, as an unproved one is, and the
table lists its place by line and column of the generated file; where it
fails, the proof was wrong, and the program stops as above, at the `.nika`
line, with exit status unchanged, and the hook names the proof:
`src/main.nika:5: the program stopped: the compiler proved this index inside
the list and it does not hold: index out of bounds: the len is 3 but the index
is 3 (a defect of the compiler, not of the program)`. The words after `proved
this` name the claim (`sum inside i64`, `cut inside the list`), the words after
`does not hold:` are the language's own message ([ADR-prover-checks-v2](adr/adr-prover-checks-v2.md) D14).

# Appendix B: Compiler Internals & Annotations

To enforce the contextual capture rules (Part I 5.4) without hard-coding function names into the compiler, Nikaia uses internal attributes. They belong to the standard library.

`@detached` is a ledger fact and not a word a program writes: whether a function-typed parameter is run or kept is inferred from the body (Part I, 5.4 C).

### B.1. Capture Attributes

| Attribute | Internal Name | Default | Description |
| :--- | :--- | :--- | :--- |
| None | `capture_mode = "immediate"` | Yes | The lambda executes within the caller's stack frame. Captured variables are **Borrowed** (views, Part I 6.5). Used by `map`, `filter`, `lock.access`. |
| `@detached` | `capture_mode = "detached"` | No | The lambda escapes the current stack frame (stored, spawned, or deferred). Captured variables are **Moved** (Owned). Used by `async(detached)`, `defer`. |

### B.2. Standard Library Signatures

Common standard library functions are annotated internally as follows:

```nika
// std::collections::List
// Standard immediate execution
pub fn map[U](self, op: fn(T) -> U) -> Vec[U]

// std::task (tasks, Part I 8.1.2, 8.2; ADR-async-v7)
// `async e`, `async(handle)`, `async(deferred)`, `async(detached)` are the language's;
// A child handle borrows from its group: no `Send`, no heap; it cannot leave the group (NK2122)
pub fn ChildHandle[T].join(self) -> T throws E | Crashed | OverBudget
// `join(within:)` limits this wait: on `TimedOut` the task runs on and the handle is still live (Part I 8.2);
// `on_timeout: task::OnTimeout::Cancel` cancels the task then and takes the handle
pub fn ChildHandle[T].join(self; within: time::Duration, on_timeout: OnTimeout = OnTimeout::Keep) -> T throws E | Crashed | OverBudget | TimedOut
pub fn ChildHandle[T].cancel(self)      // the one way to cancel a task; no fallback runs
pub fn ChildHandle[T].start(mut self) // a deferred handle only; exactly once on every path (NK2121)
// A free task's handle, `async(detached)`: takes its captures, may outlive the group
pub fn TaskHandle[T].join(self) -> T throws E | Crashed | OverBudget
pub fn TaskHandle[T].join(self; within: time::Duration, on_timeout: OnTimeout = OnTimeout::Keep) -> T throws E | Crashed | OverBudget | TimedOut
pub fn TaskHandle[T].detach(self)      // nobody waits; errors go to the fallback, else the log (Part I 8.2)
pub fn TaskHandle[T].cancel(self)
pub fn TaskHandle[T].start(mut self) // `async(detached, deferred)` only
// `spawn(task: @detached fn() -> T throws E) -> TaskHandle[T]` stays until the move is built
// What a `join(within:)` does with the task when its limit runs out
pub enum OnTimeout { Keep, Cancel }
// A supervisor does not restart a fatal error; it ends and hands it on.
// A full memory block ends a task with this error (Part II, Chapter 12)
pub struct OverBudget
// Who decides when the next task starts; `std` provides the default
pub trait Admission { fn decide(mut self, load: Load) -> Decision sync }
```

# Appendix C: The Diagnostics Contract

Nikaia compiles through the Rust toolchain. The backend's error messages, about lifetimes, borrow traits and generated code, never reach a Nikaia program's author. Diagnostic quality is a **testable requirement**.

### C.1. The Iron Rule

> **An untranslated backend (rustc) error reaching the user is a Nikaia compiler bug.**

The compiler reads every backend diagnostic from `rustc --error-format=json` and places it on the `.nika` span that produced it ([ADR-300](adr/adr-300.md) D1, D7). Each borrow, ownership and lifetime error class is mapped to a Nikaia diagnostic with Nikaia vocabulary, `.nika` spans and a concrete fix-it. An unmapped error is reported as an internal error, never as normal output: `NK1343`, *internal compiler error*, at the line of the expression the failing Rust came from, with the rustc text below it under `rustc output:` and a request for a bug report. `nikaia build`, `nikaia run` and `nikaia check --rustc` (which runs `cargo check` on the lowered program) report it the same way, and `nikaia test` counts it as a failure that `--bless` never blesses. The error catalogue below is also a test suite: every entry has a minimal `.nika` reproduction that must produce the documented message.

### C.2. Requirements for Every Diagnostic

1. **No prior knowledge assumed.** The message is understandable without Rust or systems-programming background. The terms "lifetime" and "borrow checker" and Rust error codes never appear.
2. **Always say what to do next.** Every error names at least one concrete way out (clone, use `Shared`, use `retain`, mark a function `sync`, move the I/O out of the lock, …), as paste-ready code where possible.
3. **Narrate cause chains.** An error caused by a change (through the ledger, 13.5) shows both sides: the edit that changed the contract and the caller that broke.
4. **Positive guarantees over prohibitions.** Where the language removes a danger structurally (tethered slices, scope waiting), the documentation and the messages state the guarantee, such as *the buffer cannot die while a token lives*, not the forbidden thing.
5. **Spoken to the reader, in plain sentences, at the places it is about.** A message says what *you* wrote, why it cannot work, and what to write instead, in the words a colleague would use: *You're changing `count`, but it wasn't declared as mutable.* Not *`count` is changed, and a `let` that is changed says `mut`*, which is correct and reads like a rule being recited. The source is shown at every place the explanation needs, each underlined whole and named: `^` under the place the error is, `-` under a place that explains it (*declared here without `mut`*). References to the specification and the decision records stay in the documentation, not in the message. **Every message has one layout**, whichever part of the compiler says it — a parse error, a checker finding, a refusal of the lowering, a relayed `rustc` message: the headline as a sentence, `-->` and the place, the source line with the place underlined, then `= note:` and `= help:`. A message with no code of its own (a parse error) is headed `error:` alone. A message that names no word of its own underlines its statement's first line:

   ```text
   error[NK1139]: You're changing `count`, but it wasn't declared as mutable.
     --> app.nika:4:9
      |
    2 |     let count = 0
      |         ----- declared here without `mut`
     ...
    4 |         count += n
      |         ^^^^^ changed here
      |
      = help: Add `mut` where it's declared: `let mut count`.
   ```

### C.3. Error Code Catalogue (NK codes)

<!-- A row per code, in the order of the numbers: `nikaia run scripts/spec_rows.nika -- --write` puts them so. -->

**`NK1xxx`: Syntax & types.**

| Code | Meaning |
| :--- | :--- |
| `NK1101` | a call passes the wrong number of arguments. In a grammar also a rule given more or fewer types than it declares, `v:P[T, bool]` for `rule P[T]` ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D1). The same code refuses a lambda with a parameter for each part of the one tuple it is handed, `filter(fn(name, ty) { … })` over `(String, Ty)` items; the help writes `fn((name, ty)) { … }` ([ADR-patterns-v1](adr/adr-patterns-v1.md)). |
| `NK1102` | an argument is not what the parameter takes. So is the value given to a reflected field's `.of(value)` that is not of the struct whose fields the loop goes through ([ADR-304](adr/adr-304.md) D2). The same code refuses a bound of `comptime(steps: …, ram: …)` that is not a number the build knows, and one that is not above 0, each in its own sentence (Part II, 10.2). It also refuses a part of a value the body owns, `local.body` or `items[0].name`, handed to a list of views that was there before the value and outlives it, `out.push(local.body)` into `mut out: Vec[ref Tree]`; the help names `.clone()` ([ADR-views-v5](adr/adr-views-v5.md) D5). A whole value the body owns (a call's result, a literal, or a name bound to one), kept where the items are declared views, `out.push(make())` into `Vec[ref Tree]`, is refused as well; the help says to declare the items without `ref`. |
| `NK1103` | a `let` says one type and is given another, or an option or a field that is not `T?` has `null` for its default. The same code refuses a `??` whose left side holds a type of the program's own, a number, text, `bool` or `scalar`, and whose fallback is of another type, a number written out among them (Part I, 3.5); beside a number, an integer written out is not a float, a float written out is not an integer, and a number of another type goes in only where a `let` takes it (Part I, 2.4), and a `catch` whose block hands back a value of another type than the one it guards; the block's type is the type it guards, or `null`, which widens that type to `T?` (Part I, 7.1). It also refuses a `match` arm whose pattern is of another type than the value, where both are certain: a literal of another kind than a value that is a number, text, a `bool`, a `scalar` or one of the program's structs or enums, `match 5 { "a" => … }`, or a variant of another of the program's enums (Part I, 3.4). A number against a `scalar` is not asked. And a pattern that writes type arguments other than the value's, or than those of every error that can arrive, `Mode[i64]::Back(_)` over a `Mode[String]`, and one that names a type whole with its arguments, `Slow[i64]`, anywhere but over `error` ([ADR-generic-enums-v1](adr/adr-generic-enums-v1.md) D9). |
| `NK1104` | a `return`, or a body's last expression, is not what was declared; an empty body hands back nothing. So does a body whose last expression is an `if` without `else`. A body whose last statement is a `while true` that no `break` leaves is not asked ([ADR-276](adr/adr-276.md) D6). |
| `NK1105` | an assignment is not what the target holds. |
| `NK1106` | a struct literal gives a field the wrong type. |
| `NK1107` | a field that is not there, in a read, a literal or a struct pattern. On a row a `dsl` block's grammar declared, a column two fields would share is no flat field, and the help names the qualified paths and `AS` (Part II, 10.5). |
| `NK1108` | a condition that is not a `bool`. |
| `NK1109` | a call names an option the callee does not have (Part I, 5.1), or a `comptime(…)` names a bound other than `steps` or `ram` (Part II, 10.2). The same code carries a `dsl` statement's parameters handed to a callee that is not a **driver**, one declared with `...args: Self::dsl`: nothing else has a place for them to arrive (Part II, 10.5). |
| `NK1110` | a call reaches an item, or a field, another **package** keeps private (Part I, 9.2): *`secret` is private to `http`*, and *`http::Request.method` is private to `http`* for reading such a field, for giving one a value in a struct literal and for naming one in a struct pattern. A field's `pub` is in the ledger. `NK1101`–`NK1110` are answered from the ledger (13.5), so a call into a library is checked against the contracts the library ships. |
| `NK1111` | (**warning**) a plain string holds what looks like a hole, or a doubled brace; the fix is `f"…"`. |
| `NK1112` | a call does not pass a parameter the DSL statement it is given declares; `NK1113` a call names one that statement does not have (Part II, 10.5). Both are answered from the statement's body, where a `:name` is written. |
| `NK1114` | is **retired** and not reused; a body that reaches for `a`, `b` or `c` meets `NK1117`. |
| `NK1115` | a call wants a shared value and is given a plain one (Part I, 6.2). The way out is an explicit wrap at the call, `Shared(db)`, never an implicit one. |
| `NK1116` | a constant does not fit the type it is given (Part I, 2.2): at an annotated `let`, the default of an option or a field, a `return` against a declared result, an argument whose parameter says what it takes, a bare `let` where an operand's declaration pins the type, a constant no type holds, a constant reached through a name, **an operation over names whose type is pinned, wherever it stands** - an `f"…"` hole, a condition, a list, a receiver - once, at the innermost operation that overflows, and a number its uses typed (Part I, 2.4) that is given one the type does not hold, with a note naming the use. The same code refuses a shift whose count is a constant below 0, or as large as the left side's type is wide or larger (Part I, 2.2). A `comptime` whose value a use cannot hold is reported at the use, with a note at the `comptime` that computed it. A literal standing with nothing beside it keeps its type-less reading (Part I, 2.4), and an expression between those cases is widened rather than refused. The refusal replaces the backend's message (C.1). |
| `NK1117` | a statement is one name and nothing declares it. A word the scannerless grammar has no rule for is read as a name, and a name on its own is a legal statement; `assert c` and a leading `_000` are refused here. `1_000` is the number `1000`. The help explains a word that is not reserved: `loop { … }` is answered with *write `while true`*, `const X = …` with *write `comptime`*, and `macro` and `quote` with *Nikaia has no macros*. Four things declare a name: a local or parameter in scope, a function either ledger describes, a type declared here, and a module of this program. A name this compiler cannot see is not refused (C.4). **The same code carries a `match` pattern `name(…)` whose one-word name declares no enum or struct** (#2033), at any depth, where the subject's type is certain: `some(_)` over a `T?` is no pattern of it (a bare name binds the `T`, ADR-patterns-v1), and a variant's pattern names its enum (Part I 3.4); a `match` on a kind keeps its `Maybe(A)` (ADR-type-kinds-v1 D4). **The same code carries a call by a bare name** nothing declares — *nothing declares a function `dobled`*, with *did you mean `doubled`?* where a function of this program or a bare `std` name is near. A bare name has nowhere else to come from: a `use` of a module brings none in, so a package's function is written with the package's name in front (Part I, 9.1). A name a `use` item ends in, or renames to, counts as declared. **The same code carries the prelude's two rules**: a `std` name that lives in a module written **without** its prefix — *`std` has `text::digit_value`* — and a module used **before** it is introduced — *`fs` is used here and introduced nowhere*. Both hand over the line to add. Both are asked only where `std`'s ledger has exactly one entry for the name, and never about a module of this program or a package. What needs no `use` is the list in Part I 1.3: the entries `std`'s ledger keys **bare**. |
| `NK1118` | a division, or a remainder, whose divisor is a constant zero. A division by zero at run time stays where A.2 puts it. `NK1116` and `NK1118` read the same constant fold: a literal, an immutable `let` whose value folded, `+ - * / %` and a negation, in a magnitude and a sign (65 bits), each step held to the type a declared operand gives it; nothing is claimed about a divisor the fold cannot evaluate. |
| `NK1119` | a `let`, a `for` binding, a lambda's argument or a struct field called `self`. `self` is the one reserved word that is a name; every other reserved word does not parse in a name position. A parameter named `self` is refused by the grammar, because the receiver takes the word. |
| `NK1120` | is **unused** and the number is not reused. |
| `NK1121` | a `?.` through a list's index whose element is not a `T?`; the help names the length check. Through any other value that cannot be absent it is `NK1217`. Asked only where the receiver's type is known (C.4). |
| `NK1122` | an `as` names a type Part I 2.2 does not offer - `n as usize`, `n as u128` ([ADR-285](adr/adr-285.md) D14). |
| `NK1123` | a hull written a second way, or a hull of a hull: `Shared[Locked[T]]` is `SharedMut[T]`, and the message carries the replacement; `Shared(x)` where `x` is already a handle adds a second count around one value. |
| `NK1124` | a door over several locks written wrong: handed something that is not a lock, handed one where several are wanted, or given a block that does not name one value per lock. A number is refused there although a literal carries no type (Part I, 2.4). |
| `NK1125` | a member reached off a `T?` with a plain `.`, `NK1121`'s mirror. `a?.b.c` guards `a` and nothing else, so the unguarded `.c` reaches into a `T?`; a `T?` is a type of its own (Part I, 2.3), and a member of `T` is not a member of it. The way out is the guarded form, or `??` and then the plain `.`. |
| `NK1126` | a field, a method or a function (`T::empty()`) reached on a **type parameter** that no bound of it declares, or a value of one where its text is wanted: a hole of an `f"…"` or a print call, which no bound of the language gives. A `T` with no bound can be moved and passed and nothing else. The message says *no bound* rather than *no such method*. |
| `NK1127` | a `comptime` binding, or an option's default (Part I, 5.1), this compiler cannot evaluate while it builds. A `let` may fold; a `comptime` must. What may be evaluated is Part II 10.2's: values of the shapes that cross, and a **call** to a function or method the ledger lets run at build time. The message names the way out: `let`. A check handed no build-time directory of its own computes such a `comptime` in the shared one, `user_cache_dir()/build-time` ([ADR-321](adr/adr-321.md) D19); where that directory can't be created or written, or a caller asks for no place, a `comptime` that calls a function is refused with this code too, and the note says which, naming the directory; it never leaves the value open. |
| `NK1128` | a name the **language below** reserves and cannot escape: `crate`, `super` and `Self`. Every other such name is written escaped and stays a name, so a field called `type` is accepted. Asked at every position that declares a name, including an item's own name. |
| `NK1129` | a trait's method that an implementation **pauses** in where the declaration says `sync`. Without the word a method may pause. `Error`'s `message`, `Eq`'s `eq`, `Ord`'s `compare` and `Hash`'s `hash` are the language's and never pause. |
| `NK1130` | an `impl` and the `trait` it names disagree about **which methods exist**: one the trait does not declare, or one it declares that the `impl` leaves out; two messages under one code. An `impl` of a trait this unit does not declare is not checked. |
| `NK1131` | a `mut` parameter whose type is a view, handed back: the caller's view is changed in place, and what would come back is a view of that view; the help takes the parameter without `mut` and walks a local. `NK1131` also: a field of a **borrowed** subject (`self`, a lent parameter, a `for` binding over a list, a `let` over a place) or an element a list or a map keeps (`first()`, `last()`, `get(i)`, `m[k]`, `m.get(k)`) bound by value where a view is not what the line can mean: handed whole to a `mut` parameter or changed through a `let mut`. So is an element read by its index (`xs[0]`, `self.xs[i]`, `xs[0].part`), whoever owns the list, put into a list, a tuple or a struct literal; a tuple's slot that declares a view is lent an element of a lent list. The compiler writes no `.clone()`; the help writes `.clone()`, for a field `s.inner.clone()`, for an element `…?.clone()`, and the message names the whole path (`l.ty`, `x.inner.ty`). Asked only where the type is known and does not copy: a number, a `bool`, a `scalar` and a view take nothing away, and nothing is claimed about a value this compiler cannot type (C.4). Handed back, at a `return` or as the body's last expression, such a field or element is a view of its subject and is not asked ([ADR-views-v5](adr/adr-views-v5.md) D7, D8). The same field bound or handed to something that keeps it is `NK2106`. `NK1131` also: a `mut` parameter, a `for mut` element or a borrowed `self` that a kept lambda or a detached task reads, where it does not copy; both take what they read (Part I 5.4), and one that copies is copied. |
| `NK1132` | a `break` or a `continue` with no loop to act on (Part I 3.3): there is no loop, or a function boundary stands between (a lambda, a task an `async` form starts, or a DSL fold's step), and a jump does not leave a function. A `catch` handler is not such a boundary and is not refused. |
| `NK1133` | a statement after a `break` or a `continue`, in the same block; and after any other statement that leaves it on every path: a `return`, a `throw`, a call that never comes back, a `while true` no `break` leaves (but for the `return` ADR-276 D6 leaves legal after it), or an `if` or a `match` every branch of which leaves ([ADR-never-v1](adr/adr-never-v1.md) D10). `break` carries no value, so a value written after it parses as a statement of its own. |
| `NK1134` | a `catch` over an expression that **cannot fail**. An expression whose failure could not be looked up is not refused. |
| `NK1135` | a **type** nothing declares, a type the backend has and the language does not offer (`usize`, `i16`, `u128`, `str`, outside an `extern "C"` declaration, with `i64` or `String` as the help), or one written **without its module**: *`HashMap` is written without its module*, with `use std::collections` and `collections::HashMap` handed over. A type that lives in a module is reached through it, as a package's is; what needs no prefix is the list in Part I 1.3, the names `std`'s ledger keys **bare**. Only `std`'s modules say `use std::…`; a package's prefix is the package's name. The known set is Part I 2.2's own types, the ledger's `types` map and the declaration's own type parameters; a qualified name is left alone. A bound naming a trait neither this unit nor a ledger declares is the same refusal, with the message saying *trait*. `char` is the same refusal, and its help names `scalar` and `u8` ([ADR-320](adr/adr-320.md)). |
| `NK1136` | a `let` that binds several names and is given a type: the names are taken apart by position, and one written type cannot say which of them it is about. |
| `NK1137` | a `ref` written in an expression outside an `extern "C"` declaration: at a call, in a `for`, at a `return` (Part I, 6.5). The caller writes nothing; whether the argument is lent, changed or kept is read off the callee's parameter ([ADR-views-v5](adr/adr-views-v5.md) D1, D4). The help removes the word. |
| `NK1138` | a parameter a body **changes** where the declaration does not say `mut`. `fn fill(mut out: Vec[i64])` is where in-place change is written, and the caller's value is what changes. Raised only where the change is certain: an assignment into the parameter or into a place rooted at it, or a method every candidate entry marks `mutates`. A name a `let` has bound is no longer the parameter, so `let mut v = x` is a way out, and a method no ledger describes is not refused on (C.4). The receiver is such a parameter: a change to `self` in a method that does not take `mut self` is refused the same way. So is a change through a `let mut` that is a view of a place of the parameter, `let mut v = b[0]` then `v.push(3)` ([ADR-views-v5](adr/adr-views-v5.md) D18): the message names both, and the help writes `mut b` or the copy, `let mut v = b[0].clone()`. Said once per parameter, with the caret on the declaration. For a fold's accumulator it is asked at a door and nowhere else: `par_fold(…, fn(acc, m) { acc.record(m) })` compiles. |
| `NK1139` | a **`let`** whose value is changed, and no `mut` on it ([Part I 2.1](10-nikaia-light.md)). A name handed to a `mut` parameter is changed, so a `let` without `mut` handed to one, or a field of it, is refused too, and a parameter without `mut` is `NK1138` (Part I, 6.5). The same code refuses a change to a `for` binding without `mut` (Part I, 3.3); over a list or an array the help writes `for mut x in xs` and says the change reaches `xs`, and for a change meant for the turn only `let mut y = x.clone()` ([ADR-views-v5](adr/adr-views-v5.md) D31). It also refuses a change through a `let mut` that is a view of a place of a `let` or a `for` binding without `mut`, `let mut v = a[0]` then `v.push(3)` (D18). It also refuses `for mut` over a list the function may not change, labelled at the list. It also refuses `raw::address_mut` of a place the function may not change (15.1, [ADR-pointers-v1](adr/adr-pointers-v1.md) D3). A `comptime` is such a place: it is written into the program as a constant, so a change to it, a `mut` hand-over of it, `for mut` over it and `raw::address_mut` of it are refused, and the help changes a copy ([ADR-287](adr/adr-287.md) D7). A `match` arm's binding is the arm's own and may be changed (Part I, 3.4). It is separate from `NK1138` because a parameter's `mut` also decides what the caller sees, where a `let`'s is only about this body. Both read the binding in scope, so an inner block's `xs` stops being it when the block closes and an outer `mut xs` is it again. |
| `NK1140` | the same comparison for `throws`: a body that fails under a declaration without the word, and a `drop` that says `throws`, since the language's `Drop` declares `drop` without it (Part I 6.4). |
| `NK1141` | an `update` block that hands a value back. The block takes `mut v` and changes it, and the change is the result. Asked of the shape only: a last statement that can only be a value, or a `return` carrying one. A last statement that is a call is left alone (C.4). |
| `NK1142` | is **retired** and not reused: a function type stands in a field, a result and a `let` (Part I 5.4). |
| `NK1143` | a call to a name an `extern` block declares, **outside** an `unsafe` block (15.1). The same code refuses an operation on a raw pointer outside one: taking, reading, writing, offsetting or casting it, converting it to or from an integer, `raw::alloc` and `raw::free`, indexing it as a place, `p[i]`, and cutting it as a run, `p[a..<b]` (15.1, [ADR-pointers-v1](adr/adr-pointers-v1.md) D2, D14, D15). |
| `NK1144` | A warning: `let _ = expr` where `expr` makes a value that has a `Drop` or a `Cleanup`, its own or one it holds. `_` ignores the value, so it ends on that line and not at the end of the block (Part I 2.1). The message says to give it a name, which holds it, or to write `expr` on its own. |
| `NK1145` | a field of an `extern` struct, or of a variant of an `extern enum`, that is not a C value: text, a list, an optional, a lock, a `Shared`, a function or a struct without the word. The message names the handle as the shape to use. |
| `NK1146` | a struct literal written like a **call**: `Name { field: value }` is the literal, and `Name(first)` calls the constructor, so an options-only call is unambiguous. Asked where the name is known to denote a type a literal builds, before the call resolves (C.1); a library type with no fields, such as `collections::BTreeSet`, is not one, and its constructor's options answer (`NK1109`). A name nothing declares is not this: `Widgit(size: 3)` is `NK1117`'s call to a function nothing declares, and the brace form keeps `NK1135`'s claim. |
| `NK1147` | a grammar's rule reached through a **dot**: a rule of a grammar is a qualified name, `Json::value(input)`, and the dot is for a value's members. Asked only where the receiver is a grammar of this file and the name is one of its rules; the message carries the whole rewrite. |
| `NK1148` | a name declared twice in one file: a `fn`, a `struct`, an `enum`, a `trait` and a `grammar` declare a name; a **method** belongs to its type and a **rule** to its grammar, and neither declares one. Across the files of one package it is the same code, at the second declaration, naming both files; `nikaia lower` outside a project skips the module layer. The caret is on the second declaration, and the message names both kinds. |
| `NK1149` | a type's constructor written `Type::new`: a type is constructed the way a `.nika` file declares one, `Vec()`, `String()`, `HashMap()`, `Stats(first)` (Part I 4.2). Asked of the name and not of the position, so a constructor handed over as a value goes with it: `par_fold(M, Summary, …)`. A qualified name is left alone, as for `NK1135`. |
| `NK1150` | a `match` arm written `_`: the catch-all arm is `else`, and `_` is the **ignore pattern**, for a value that arrived. Raised by the parser. |
| `NK1151` | a `match` that does not cover every case. An **enum** is complete when every variant is named; anything else needs `else`, and `bool` is complete with `true` and `false`. A `match` over a `catch`'s `error` is complete when every non-fatal type in its set is covered; where the set holds `"?"` or an unreplaced `from(p)` it needs `else`. Where a callee's set grew, the message names the new type and the call that brings it in, from the ledger diff ([ADR-357](adr/adr-357.md)). A bare name catches and covers, and so does a pattern of the scrutinee's struct whose every field is a binding, `_` or left to `..` (`Point { x, .. }`). Where the scrutinee's type is not known, nothing is claimed (C.4). |
| `NK1152` | a build-time body the rule forbids: a callee that can **pause**, or whose touch set is anything but the build's own parameters. Distinct from `NK1127`, which says *this compiler cannot evaluate it*, and from `NK1244`, a run the rule let start that stopped by itself. The rule is two ledger columns and not a list of allowed functions. It also refuses a Nikaia dependency whose ledger disagrees with what this build derives from its sources, naming the package and both answers; a call into a dependency without sources; and a call that reaches a Rust crate's function, other than `std`'s, directly or through the functions it calls. The same code carries the **step budget**, the **memory bound** and the **call depth**: a build-time run that takes more turns of a loop and calls than its budget, holds more bytes than its bound, or recurses past the depth, is refused, naming the `comptime`, the bound and the call path (Part II 10.2).  |
| `NK1153` | an **empty list** whose element type nothing ever says: `[]` carries none, so it takes one from the first use that needs one. Asked once the whole body has been walked, and only where nothing at all uses the name; a use this checker cannot read a type out of is left to the language below (C.4). The same code refuses a map made without an annotation that nothing writes into or types, and such a set that nothing puts an element into or asks for one ([ADR-285](adr/adr-285.md) D43). |
| `NK1154` | two elements of one list literal that do not agree: two types with no common type (Part I, 2.2), or a number beside something that is not one. The message names the two types, or the kind (*a number* beside *text*) where an element has no type yet. Once per literal, and the only code said about it: the place the list goes into, `let v: Vec[f64] = [1.0, 2]`, is not refused again. |
| `NK1155` | the alternatives of an `|` pattern bind different names. Every alternative binds the same set. Recursive, so an `|` inside a tuple's part is the same refusal one level down. |
| `NK1156` | a `use std::…` whose last segment is a **type**: a `use` names a module and brings no name in, for `std` as for a package. Where the type lives in a module the help names that module — `use std::fs` and `fs::Mapped` — and a type keyed without one needs no line at all (Part I, 1.3). A ledger key is a type's when its entries are called on a value (`self`), and a module's when they are not. A module nothing describes is `NK1186`'s question. |
| `NK1157` | a list literal standing where an `Array[T, N]` is wanted, with a different number of elements, or a `[v; n]` whose `n` is not `N` or not known while the program is built. The message names **both** numbers. The literal takes the array type from its use; an element that is not what the array holds is refused under the code of the `let`, the argument or the field. |
| `NK1158` | a `ref mut` written outside an `extern` declaration. It exists for the C boundary only: a parameter this language may change is written `mut name: T`, a receiver `mut self` ([ADR-views-v5](adr/adr-views-v5.md) D3, D4). |
| `NK1159` | a length handed to an `extern` declaration beside a buffer it cannot be shown to fit. A `ref Array[T]` and a `usize` right after it are one fact in C. Two shapes are accepted: the buffer's own `len()`, and a constant a known length covers — an `Array[T, N]` carries its length and a `Vec[T]` does not; a zero is covered by every buffer. Nothing is claimed where the callee is not a foreign declaration, or where the buffer's type is unknown (C.4). |
| `NK1160` | a field, an index or a **call** reaching past an `opaque` handle. A handle is an address this language never dereferences, and nothing here constructs one. |
| `NK1161` | a `throw` of something that is not an error (Part I 7.1). What is thrown implements `Error`, and the `impl` line says so; a number, a `bool`, a character and text are Part I 2.2's own types and never do. Only those are refused: a type this file declares may have its `impl` in another file of the same package, a package's type is not this compiler's to answer for, and a caught error re-thrown is a `?` (C.4). A `struct` or `enum` the package declares is refused too where no file of the package writes its `impl Error`; the help writes the `impl`. The **kind** is asked and not the type, because a bare `3` fits every numeric type and arrives as `?` (Part I, 2.4). |
| `NK1162` | a compound assignment on a **map** slot: `m[k] += 1` reads the slot as well as writing it, and a map read is a `T?`, so the line has to say what an absent key counts as — the message hands over `m[k] = (m[k] ?? 0) + 1`. A **sequence** is untouched, because `xs[i]` is a `T`. Asked only where the read is nullable, so nothing is claimed about a container this compiler cannot type (C.4). |
| `NK1163` | a name that needs **no** `use`, written with a `std` module in front of it: `io::println("x")`. It is `NK1117`'s rule read the other way. Both halves are required: the module has no such name **and** the bare one is a name `std` keys. |
| `NK1164` | a call passes a type that does not answer for the bound its parameter carries: a type with no `impl` of the trait (the help writes the `impl`), a type whose `impl` of a generic trait has other arguments than the bound's, the message naming both lists ([ADR-generic-traits-v1](adr/adr-generic-traits-v1.md) D6), a parameter of the caller's own whose bound lacks it (the help widens the bound), or a type the declaration does not make what a shape bound (`Struct`, `Enum`) asks for, which no `impl` answers. The standard bounds `Eq`, `Ord`, `Hash` and `Clone` are answered by the language where no `impl` is written; a type that does not hash where `[T: Hash]` is wanted (a float, and until a program's own type can hash, any type it declares) is this code ([ADR-010](adr/adr-010.md) D13); and an `impl Fatal for T` where `T` has no `impl Error`, which a fatal type is too ([ADR-345](adr/adr-345.md) D1). |
| `NK1165` | is **retired** and not reused; an index past the end at build time is `NK1244`, with the words the run gives. |
| `NK1166` | a `comptime`, or the default of an option or a field, whose value is not the type it declares; an `Array[T]` with no length is one, and the help writes `Array[T, N]` with the length the build computed. |
| `NK1167` | a `comptime` or an option's default whose value owns memory one level in: a field, or what a variant carries, that is a `Vec` or a `String`. The message names the field, because the struct around it is fine. The same code refuses a value of a `std` type whose ledger entry names no `constant` (13.5), and names the type. |
| `NK1168` | a `comptime` that depends on itself; the message names the chain. |
| `NK1169` | a `Fixed` map (Part II 10.2) with one key twice; the message names both pairs. |
| `NK1170` | a `Fixed` map whose keys are not text. |
| `NK1171` | a member a known head or receiver does not have: a `Type::member` that names nothing `::` reaches (no such variant, a field read from a value with a dot, or a field or variant reached by a type's name where a bound, `[T: Struct]` or `[T: Enum]`, is what reaches it), and a method, associated function, module function or field that neither the program, `std`'s ledger, a crate's description nor an `extern` block declares, also where the backend has one by that name (`String::from`, `"x".as_str()`, `opt.is_some()`); the help names the language's spelling where there is one, otherwise the nearest name (C.4). |
| `NK1172` | one field set twice, in a struct literal or a `with`, or named twice in a struct pattern. |
| `NK1173` | a `with` on what is not a struct value it may copy: an `enum`, another type, a view of a struct that does not copy, or a value whose type could not be worked out. |
| `NK1174` | a `with` that changes no field, which is only a copy. |
| `NK1175` | an `asset` this build may not read: no list of readable files is in effect (`--allow-read-from-list=…`), the path is not in it, the path is absolute or climbs out with `..`, the listed file cannot be read, or it is not UTF-8. Each reason carries its own way out. |
| `NK1176` | an `asset` whose path is computed rather than written out, so the list cannot be checked against the line. |
| `NK1177` | an `asset` outside a `comptime`; the help offers `comptime` or `fs::read`. |
| `NK1178` | a grammar this compiler could not run while it built: the parser refused its input (its diagnostic is relayed whole), the result has no build-time form, the grammar would run inside another still running, there is no directory to compile the parser in, or the generated parser did not compile or its result could not be read. The last two are this compiler's defect and say so. |
| `NK1179` | a field declared as a view of a list something else keeps, given a list this body owns: a parameter lends a list on its own, a field does not. |
| `NK1180` | a member of a reflected field from `T::fields` other than `.name`, `.of(value)`, `.ty`, `.doc`, `.default`, `.attribute(X)` and `.attributes(X)`, or of a variant from `T::variants` other than `.name`, `.is(value)`, `.attribute(X)` and `.attributes(X)`; what a variant carries is read with a `match`. Also a member of a function from `S::functions` that it does not have, and `f.call(service) fn(p) { … }` on one that takes `mut self` or `keep self` or has type parameters of its own ([ADR-function-reflection-v1](adr/adr-function-reflection-v1.md) D3). |
| `NK1181` | a path whose head is none of the five things a word in front of `::` may be: a type, a package `use` brings in, a package `nikaia.toml` declares, a Rust crate a description covers, or a `std` module, in a call (`nowhere::wobble(1)`) as in a value; the help is a `use` (with a `[dependencies]` line or `nikaia describe` where the head is not yet declared), never a new file, and names a known head one edit away first (*did you mean `fs`?*); the refusal fails open (C.4). Also a directory of a dependency written behind the dependency's name (`lib::rows::load(1)`, `lib::model::rows::load(1)`), in a call, a type or a pattern: the sentence names the directory, and the help is the `use` line and the short name (*Write `use lib::model::rows`, and `rows::load(1)` here.*; [ADR-286](adr/adr-286.md) D42). |
| `NK1182` | an `Array[T]` with no length as a field, an element or a result that would have to own: no piece of a buffer flows into it, so it cannot be a view (Part I 2.2, [ADR-views-v5](adr/adr-views-v5.md) D11). The help offers `Vec[T]`, `Array[T, N]`, or a named length, `fn f[comptime N: i64](xs: Array[T, N]) -> Array[T, N]` (Part I 4.6). |
| `NK1183` | a `let` that declares an owned `T` that does not copy for the element a `for` lends (a type that copies is copied, ADR-387 D1); the help removes the type, or writes `.clone()` for a copy. |
| `NK1184` | a `\` in a literal that the escape set does not name, or a `\u{…}` naming a surrogate (U+D800-DFFF). The set is Part I 2.5's: `\n \r \t \0 \\ \' \" \xNN \u{…}`. Asked of a `"…"`, an `f"…"` and a `'…'` alike (C.1, C.2). The refusal reads the same table the build-time decoder does, and the help is read off the escape: a malformed `\x` or `\u{…}` is told the form it should have had, and anything else is a backslash to double. |
| `NK1185` | a `??` whose left side is a **view** and whose fallback **owns**. `user?.name` is a view of `user` where `name` does not copy, and `?? "nobody".clone()` asks for one value that is both. The help is `?? "…"`, a text literal, which is already a view (C.2). `.clone()` is read **by name**; `.to_string()` of text is the text itself and stays a view ([ADR-text-representation-v2](adr/adr-text-representation-v2.md) D8), and only of a number or a value whose type is not known is it owned. Both sides have to be known (C.4). The same code carries a **map's value that is not text**: `m[k] ?? []` reads a view of the list the map keeps, beside a fallback of its own, and the help hands over `m[k]?.clone() ?? …`, the copy written where one is wanted. `m.get(k)` is the same read, and so is a name a `let` bound to either: `let found = m.get(k)` is a view of what the map keeps, and `found ?? []` is refused as `m[k] ?? []` is. A map's text beside a name that is a view of text is a view whichever side answers. |
| `NK1186` | a `use std::…` whose module **`std` does not have**. The accepted modules are what `std`'s ledger declares, joined with the modules this specification names without a ledger entry — `db`, `json`, `process`, `thread`, `panic`, `build`, `task`, `backend`. The prefixes the ledger keys that are **not** modules are subtracted: `str::len` and `list::ListExt::map` sit beside `fs::read`, and a primitive and a trait need no line (Part I, 1.3, 2.2). Only the **second** segment is asked, so `use std::db::postgres` is answered by the module it starts at. A module `nikaia-std`'s crate has and `std` does not offer gets its own message: `tools` holds the Rust-signature grammar, which the compiler calls and a program cannot reach. |
| `NK1187` | a **grammar element** the page names and this engine does not have: `tag` and `digit1`, each answered with the spelling to use — a string literal and `digit+`; and `here` or `span(p)` in a grammar entered with both text and a `Bytes`, where each is of a type the input decides ([ADR-text-positions-v3](adr/adr-text-positions-v3.md) D7). |
| `NK1188` | `==` or `!=` on a type **two values of which cannot be compared**. A type compares when every part of it does, walked structurally: the language's own types from a list, a container exactly when what it holds does, a declared `struct` or `enum` from its parts, and a type whose parts are Rust from the ledger's `compares` column - `std`'s or a described crate's - whose absence is **no**; a lock, a mapping, a socket, a task's handle and a channel's ends do not compare. A name nothing knows - no declaration, no ledger entry, a module no ledger knows - is not asked: it is already `NK1135`'s, `NK2504`'s or `rustc`'s ([ADR-204](adr/adr-204.md) D1). The help is one the source can take (C.2). Asked of one side and only where its type is known (C.4); the two sides disagreeing stays `NK1102`. The same code refuses `<`, `<=`, `>` or `>=` on a type **that has no order**: one that is `Ord` by Part I's *`Eq` and `Ord`*, or a float; a declared `struct` or `enum` has one only through `impl Ord`, and a type whose parts are Rust only where the ledger's `orders` column says so. An operator on a type parameter stays `NK1248`. |
| `NK1189` | a copy written `.to_owned()`: a copy is `.clone()`, for text and for everything else. `.to_string()` is the text form of a value and stays. |
| `NK1190` | a type called like a function with nothing to call: a `std` type whose ledger describes no constructor, or a struct of this program with no anonymous constructor, whose help hands over the literal. |
| `NK1191` | an arithmetic operator, or its compound assignment, on something that has none: text or a `bool` (`"a" - 1`, `true + 1`; `+` joins two texts and nothing else), a list, a map or a set (Part I 4.5), a tuple (`(a, b) += (1, 2)`, `t += (1, 2)`; [ADR-tuple-assignment-v1](adr/adr-tuple-assignment-v1.md) D3), a `text::Pos` ([ADR-text-positions-v3](adr/adr-text-positions-v3.md) D1), or a `struct` or an `enum` this unit declares - there is no overloading and no trait that gives a type an operator. The same code refuses `-` on anything but a number and `!` on anything but a `bool`, an integer, a vector or a mask. `-=` is asked as `-` is, and `+` or `+=` onto text stays a concatenation. Where a struct has exactly one numeric field and the side is a name, the help names the field: *Did you mean a field, like `a.balance -= 30`?* Asked only where a side is known to be one (C.4). |
| `NK1193` | a pattern that looks inside a part that holds its own type further than the lowering reaches: one such part per arm is looked into (the arm is then taken only where the part has the shape, and covers no variant on its own for `NK1151`), but not a part inside that part, and not from an `|` below the top of the arm's pattern; an `|` at the top is one arm per alternative ([ADR-246](adr/adr-246.md) D4, D5). A guard may read a name bound in there, and a part bound whole out of a box: it reads them through the box. |
| `NK1194` | an `assert` whose condition could pause, fail, touch anything or change a value (14.2): every call in it has to be `sync`, throw nothing, touch nothing and change nothing, and one nothing describes is not known to. |
| `NK1195` | an `assert` of another shape: other than one `bool`, an option other than a text `message:`, or the name alone. |
| `NK1196` | an `impl` method that takes its `self` another way than the trait declares, asked of a trait of the same file and of `Error`, `Drop` and `Cleanup`. |
| `NK1197` | a bit operator written beside a comparison without parentheses: this language binds `&` tighter than `==` and C binds it looser, so the line reads two ways; the help hands over `(a & mask) == 0` ([ADR-285](adr/adr-285.md) D10). |
| `NK1198` | `&`, `|`, `^` or a shift on something that is not an integer; on a `bool` the help names `&&`, `||` or `!=`. |
| `NK1199` | two number types in one operation that have no common type (Part I, 2.2) - `u64 + i64`, or an integer and an `f64` - with the conversion to write; a shift's count is the one side that may be any integer. Each is asked only where both sides are known (C.4). |
| `NK1200` | one number without an annotation, two uses that ask two types of it - handed to an `i32` and to an `i64` - naming both, with the annotation to write (Part I, 2.4). The same code refuses a `let` of a `'…'` whose uses ask a `u8` and a `scalar` of it, with `let c: u8 = …` in the help (Part I, 2.6). An index asks for an `i64` only where nothing else asks. |
| `NK1201` | a value with no text form in an `f"…"` hole - a list, a map, a set, a range, a tuple, a `SharedMut[T]` or a `Locked[T]`, whose value is reached through a door (Part I 6.3), or a struct or `enum` of the program that is not an error type -, or the same value handed to `print`, `println`, `eprint` or `eprintln` (#873), or an `fs::Path` in a hole of an `f"…"` that is text. A hole is written as its value's text, and so is a print call's argument (Part I 2.5): text, a number, a `bool`, a `scalar`, and an error, whose text is its message, have one; a collection, a range, a tuple and any other struct or `enum` have none. The help joins a list's elements first, `let text = data.iter().join(", ")`, and names a struct's fields as holes of their own. A path has none either where the `f"…"` is text; the help names `{p.to_text()}` and `{p.display()}`. Asked only where the hole's type is known to be one (C.4), and not of a hole whose `:` asks for a form with a `?`. |
| `NK1202` | an `assert` about data from outside the program, which a guard checks instead ([ADR-contracts-v1](adr/adr-contracts-v1.md) D5). |
| `NK1203` | and `NK1204` are retired: a call that does not prove its callee's precondition checks it, and a function handed on as a value checks it in its body (ADR-contracts-v1 D4). |
| `NK1205` | a `match` over a `T?` with no `null` arm whose arm names a variant or a literal of `T`: the pattern says nothing about `null`. The help hands over `??` first, and a `match` of what it gives. |
| `NK1206` | a `for` over a `T?`: a `for` walks a list and not the maybe of one, and the lowering walked the option, once, with the whole list as the binding. The help hands over `?? []`; for a map read, `NK1185` then hands over the copy, `m[k]?.clone() ?? []`. The same code refuses a `for` over a value that holds no elements, a number, a `bool` or a `struct` or `enum` the program declares (Part I 3.3); the lowering asked rustc for `.iter()` (#1421). |
| `NK1207` | an `assert`, a call to a function with a precondition, or an index or a `+`, `-` or `*` whose check would stop the program, that the compiler shows false with values - every time it is reached, or for a value it shows reaches it - and a warning only under `refuted-claims = "warn"` (13.3); where it read a call's result by its callee's body, the note gives each such value and where it came from ([ADR-359](adr/adr-359.md) D8) ([ADR-contracts-v1](adr/adr-contracts-v1.md) D7). |
| `NK1208` | (a warning) a `pub` function's precondition is stronger, or its postcondition weaker, than the committed ledger says ([ADR-contracts-v1](adr/adr-contracts-v1.md) D15); the same code says it keeps a parameter the committed ledger lends, or its result views a parameter the committed ledger does not name ([ADR-views-v5](adr/adr-views-v5.md) D10). |
| `NK1209` | an `impl` without a trait on a type the program does not declare (Part I 4.7). |
| `NK1210` | a method of a number that `std` does not describe, and `collect()` on a list, whose `map` and `filter` hand back a list already. |
| `NK1211` | a `??` after a list's index whose element is not a `T?`; the help names the length check. After any other value that cannot be absent it is `NK1216`. Asked only where the left side's type is known (C.4). |
| `NK1212` | a `'…'` that is not one `u8` or one `scalar` its use can take: more than one scalar, a scalar that is not ASCII where a `u8` is wanted, or `'\xNN'` above `\x7F` where a `scalar` is; the help hands over the text literal where it is a grapheme (Part I 2.6). |
| `NK1213` | (a warning) a `'…'` stored as several scalars that normalise to one, which it is taken to be; the note says the editor stored it decomposed. |
| `NK1214` | a text cut in brackets, `t[a..<b]`: a text takes no `[…]`, and the help names `before`, `after` and `between` ([ADR-text-positions-v3](adr/adr-text-positions-v3.md) D3); and a text cut, moved or searched at something that is not one of its positions - a number, a position of another text, or of a text chosen at run time; the help names `forward` and the view ([ADR-text-positions-v3](adr/adr-text-positions-v3.md) D5). |
| `NK1215` | a computation with `&`, `|`, `^`, `!`, `<<`, `>>` or a `wrapping_`, `saturating_` or `truncating_` name, in a narrower integer type than the place it is put states, with both conversions to choose from: `(a as i64) << 3` and `(a << 3) as i64` (Part I, 2.2). |
| `NK1216` | (**warning**) a `??` whose left side cannot be absent: the answer is the left side and the fallback never runs; the help says to remove it (Part I, 3.5). |
| `NK1217` | (**warning**) a `?.` through a value that cannot be absent: it is the plain `.`, and the help writes `.name` or `.name(…)` (Part I, 3.5). |
| `NK1218` | a `dsl` block's `-> T` names a type that is not a struct the program declares, or a field of it whose type no column can be and that is no group: a scalar, its `T?` or a struct is (Part II, 10.5). |
| `NK1219` | a column of a block with `-> T` has no field; the help names the field to add and `extra_columns: true`. |
| `NK1220` | a field of the `-> T` struct has no column; the help names the column and, for a `T?` field, `missing_fields: true`. |
| `NK1221` | a column that may be `NULL` goes into a field that is not a `T?`, or a column's type is not the field's; the help names `T?`, `COALESCE(…)` and `WHERE … IS NOT NULL`. |
| `NK1222` | a flat field of the `-> T` struct names a column two tables of the query have; the help names `AS`, a group field and the block without `-> T`. |
| `NK1223` | a grammar declares `extra_columns` or `missing_fields`, which belong to the compiler. |
| `NK1224` | a system library a package names is not found; the message names the package, the library and the `pkg-config` name looked for (13.4). |
| `NK1225` | `pkg-config` returned a linker flag outside 13.4's list; the message names the flag and the package. |
| `NK1226` | an `extern(library: …)` names a library the manifest has no `[library.<name>]` entry for, or an entry names a library no block does; the help writes the missing entry with its `pkg-config` line (13.4). |
| `NK1227` | `extern "C"`: the C convention is the only one, and the help writes `extern` (15.1). |
| `NK1228` | a `dsl` block names a package where a grammar stands, `dsl sqlite { … }`; the help names the package's `pub` grammars, `dsl sqlite::Sql` (Part II, 10.5). |
| `NK1229` | a supervisor's child captures a `mut` binding, or a value an attempt would keep, hand on or use up; the next attempt would not start fresh, and the help names building the value inside the child's function, or `.clone()` there (Part II, 12.8). |
| `NK1230` | a value where a parameter list holds a type, or a type where it holds a value: `schema(user)` for `fn schema[T](T)` (the help writes `schema(User)`), or `hand(User)` for `fn hand[T](x: T)` (Part II, 10.3). The same code refuses a struct or enum of the program named as a value where it has no constructor (`let c = Conn`). |
| `NK1231` | a `meta::Type` that would reach the running program: kept in a value of it, or handed to code that runs then; it carries types, which exist only while the program is built. |
| `NK1232` | is **retired** and not reused: a function type's kind is `Fn(F)` ([ADR-function-reflection-v1](adr/adr-function-reflection-v1.md) D1). |
| `NK1233` | (**warning**) a call names a function's type arguments in brackets, `id[i64](3)`, where a value argument's type could have said the type (not where the brackets alone say it, `json::read[Contact](bytes)`, [ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D11); the form is allowed while its uses are collected, and the help asks for the use case at [#514](https://github.com/Nikaia-Foundation/Nikaia/issues/514). |
| `NK1234` | a struct literal leaves out a field that has no default (Part I, 4.1). The same code refuses a struct pattern that leaves out a field and does not end with `..`, `Point { x: px }` over a `Point` with a `y`, at any depth of the pattern (Part I, 3.4). |
| `NK1235` | an attribute names a struct that `@meta::Attribute` does not mark, or stands before a declaration the mark does not name; also `.attribute(X)` where `X` is no attribute (Part II, 10.3), and `@inline` or `@cold` before anything but a function or a method with a body: a trait's method declares none (Part I, 5.6), `@cold` with arguments, and `@text` before anything but a grammar or with arguments (Part II, 10.8). |
| `NK1236` | an attribute stands twice before one declaration, and its mark does not say `repeatable: true`; `@inline` stands once, and so do `@cold` and `@text`. |
| `NK1237` | an entry point, `extern fn` with a body, that is not `pub` (15.1). |
| `NK1238` | an entry point in a build that makes no library: only `artifact = "c-library"` exports one. |
| `NK1239` | an entry point that is generic, or a trait's method: C calls one signature, without dispatch. |
| `NK1240` | an entry point's parameter or result that does not cross to C, and the help names the shape that does: `ref String` for text in, `String` out, `ref Array[T]` of a number, a `pub struct` held as a handle, a callback that is `sync` (15.1). Only a name this file declared `extern`. |
| `NK1241` | a narrowing `as` the compiler does not show to fit - a wider integer to a narrower one, signed to unsigned or back, an `f64` to an integer or to an `f32`: the help names `checked_<T>()` (a `T?`, `null` where it does not fit) and `truncating_<T>()` or `rounding_f32()` (the backend's conversion); a constant that does not fit is `NK1116`. The same code refuses an integer other than a `u8` `as scalar`, a literal too: the help names `scalar::from(n)` (Part I 2.2). |
| `NK1242` | a `dsl` block over a grammar with several entries, none marked `main`, that names none: the help names the entries, `dsl G::entry { … }`, and `main entry rule`. |
| `NK1243` | a grammar with two `main` entries. |
| `NK1244` | a build-time run that **stopped**: the code a `comptime` or a default runs aborted as the program would abort there - an overflow, an index past the end, an `unwrap` of nothing, a `panic()` - and the message is the run time's own, at the line where it stopped, with the `comptime` it was computing. An initialiser of literals the checker folds stops the same way, with the same words. |
| `NK1245` | an expression whose type the compiler cannot tell (C.4). |
| `NK1246` | two maps that must be hashed the same way (17.1) are made with two different `hasher:` choices, or with one the keyed hash a trait method, a described crate or a binding fixes contradicts: the message names both places and the value that joins them, *`seen` and `names` end up in `Index.words`, so they have to be hashed the same way*, and the help says to name the same hasher at both, or to leave one out so the compiler chooses. |
| `NK1247` | the key of a `BTreeMap` or a `BTreeSet`, written anywhere a type is, has **no order**: *`BTreeMap` keeps its keys in order, and `P` has no order*. The language's own types have one, from a list (a number, `String`, `bool`, `scalar`, `Bytes`, and a tuple, list, option or ordered map or set of such); a float has none; a `struct` or an `enum` the program declares has one only where the program writes `impl Ord` for it; a type whose parts are Rust has one only where its ledger says `orders = true`. The help names a `HashMap` or `HashSet`, or a key by a text or a number ([ADR-010](adr/adr-010.md) D10). |
| `NK1248` | an operator on a type parameter that no bound allows: *`<` needs `T: Ord`*, and `==` needs `T: Eq` ([ADR-traits-order-v1](adr/adr-traits-order-v1.md) D3). The same code refuses a type parameter in a hashed position without `[T: Hash]`: a hash map's key, a set's element, or an argument to a parameter bounded by `Hash`; `[T: Eq]` alone is not enough, and the help writes `[T: Hash]` ([ADR-010](adr/adr-010.md) D13). |
| `NK1249` | an `impl Eq`, `impl Ord` or `impl Hash` for a type another package declares, or an `impl Ord` or `impl Hash` for a type that is not `Eq` ([ADR-traits-order-v1](adr/adr-traits-order-v1.md) D5, [ADR-010](adr/adr-010.md) D12). |
| `NK1250` | a type a grammar entry is called with, or a `json::write[T]`'s `T`, that holds a field of a kind no arm of the grammar's `match` covers or that an arm `refuse`s (Part II 10.8, 17.3); the message names the field, the path to it, the rule and the reason. |
| `NK1251` | a `json::read[T]` whose `T` does not match the schema it is given (17.3): a required property with no field, a field the schema does not have, a type that does not match, or a field that is not a `T?` for a property that may be `null`; the message names the property and the field. |
| `NK1252` | an enum written by its type's name alone, `Shape(r)`, where the enum has more than one variant (Part I 3.4, 4.4); the message names the variants and the long form (`Shape::Circle(r)`). |
| `NK1253` | a pattern of a positional variant that names a different number of parts than the variant carries, `E::A(_)` against `A(i64, i64)` (Part I 3.4); the message names both counts and the help writes the pattern with one `_` a part. The same code refuses a pattern of the other shape: `P(x)` naming a struct or a variant with named fields, std's `ParseError(e)` among them, and `E::A { n }` naming a positional variant; the help writes the shape the type has (Part I 3.4). |
| `NK1254` | is **retired** and not reused: a tuple may be nullable, `(A, B)?` (Part I 2.3, [ADR-364](adr/adr-364.md)). |
| `NK1255` | a rest `..` in the brackets of a variant without values, `E::V(..)`; the help names `E::V`. |
| `NK1256` | a `null` arm in a `match` over a value whose type is never `null` (Part I, 3.4). |
| `NK1257` | is **retired** and not reused: `ref` outside an `extern "C"` declaration is refused whatever the type ([ADR-views-v5](adr/adr-views-v5.md) D4). |
| `NK1258` | a pattern with more than one `..`, `[a, .., b, ..]`. |
| `NK1259` | a variant in a `let`, a `for` head or a parameter (`let Some(x) = o`); the help names `match`. |
| `NK1260` | the key of a `HashMap` or a `HashSet`, written anywhere a type is, does **not hash**: *`HashMap` finds its keys by their hash, and `Q` has none*. A type hashes when every part does, walked structurally: the language's own types from a list (a number but no float, `String`, `bool`, `scalar`, `Bytes`, and a tuple, list or option of such); a float, a map and a set do not; a `struct` or an `enum` the program declares hashes from its fields where every field does, and not where the program wrote `impl Eq` for it, unless it also wrote `impl Hash`; a type whose parts are Rust hashes only where its ledger says `hashes = true`. A value handed to a `Hasher`'s `add` that does not hash is the same refusal. The message names the part that does not hash, or the hand-written equality and the `impl Hash` that would answer it; the help names a `BTreeMap` where the key has an order, or a key by a text or a number ([ADR-010](adr/adr-010.md) D11). |
| `NK1261` | is **retired** and not reused: `ref` outside an `extern "C"` declaration is refused, not warned about ([ADR-views-v5](adr/adr-views-v5.md) D4). |
| `NK1262` | an `int` in an `extern "C"` signature or a described Rust contract, where the other side reads the bits; the help names `i64` ([ADR-285](adr/adr-285.md) D38). |
| `NK1263` | (**hint**) a claim that the result summary of a function in another package, read from a path, would decide: the fact it would give and the `assert` on the result that would make it part of that function's contract ([ADR-359](adr/adr-359.md) D4). |
| `NK1264` | an impl of a trait from another package keeps a parameter the trait method's column does not: the trait method, the parameter, the statement that keeps it, and that only the trait's package widens the column ([ADR-277](adr/adr-277.md) D17). Also an impl in any package that keeps a view, or a value that moves, code included, its trait method lends, at the parameter; a value that copies is never asked for ([ADR-views-v5](adr/adr-views-v5.md) D2). |
| `NK1265` | (a warning) the `keeps` column of a `pub` trait method changed, in either direction: the parameter and the impl that changed it, until the ledger is committed ([ADR-277](adr/adr-277.md) D17). |
| `NK1266` | (a warning) a C library a package names has no static archive on this machine, or one that needs a library its `.pc` file does not name, so the whole program links dynamically: the package, the library and the archive not found or the symbol it lacks; `[build] link = "dynamic"` chooses that link and silences it ([ADR-static-link-v1](adr/adr-static-link-v1.md) D2, D3). |
| `NK1273` | a parameter of `main` that no word can be: a type other than `int`, a fixed-width integer, `f64`, `bool`, `String`, one of these behind `?`, or a last subject parameter of `Vec[T]` of one of them; a required subject after a subject of type `T?`; any parameter of `main` on a target with no command line (Part I 5.5, [ADR-cli-v1](adr/adr-cli-v1.md) D2). |
| `NK1274` | an option of `main` named `help`, which the command line keeps for the help (Part I 5.5). |
| `NK1280` | a `[v; n]` whose `v` is not a value that copies, a `String` or a `Vec`: the help writes `(0..<n).map(fn(_i) { v.clone() }).collect()` ([ADR-362](adr/adr-362.md) D3). |
| `NK1281` | (**warning**) a list literal whose only element is a range, `[0..=181]`: a list of one range; the help writes `(0..=181).collect()` for the numbers and `[0; 182]` for that many equal values, and a written type such as `Vec[Range[i64]]` silences it (ADR-362 D5). |
| `NK1282` | a grammar's entry handed an argument that is neither a `String` nor a `Bytes` ([ADR-grammar-input-v1](adr/adr-grammar-input-v1.md) D1). |
| `NK1283` | a tuple pattern whose shape is not the value's: `let (a, b) = (1, 2, 3)`, `(a, b) = (1, 2, 3)`, `let (a, b) = Row { … }`, `for (a, b) in rows` over a list of structs. A value is refused where it is certainly no tuple of that width (a tuple of another, one of the program's structs or enums, a number, a `bool`, a `scalar`, a `String`), at each level of a nested pattern; one whose type is not known is not. |
| `NK1284` | a field of type `text::Pos`; the help names `text::Cursor` ([ADR-text-positions-v3](adr/adr-text-positions-v3.md) D6). |
| `NK1285` | a `forward` or `back` on a position with no unit or with more than one ([ADR-text-positions-v3](adr/adr-text-positions-v3.md) D4). |
| `NK1286` | an environment entry written as a literal at a `process::Command` calink (`env`, `env_remove`, `envs`, `env_removes`) that no platform accepts: an empty name, `=` or a NUL in a name, a NUL in a value ([ADR-243](adr/adr-243.md) D7). |
| `NK1287` | a `bytes::ByteSet` the build proves empty ([ADR-375](adr/adr-375.md) D2). |
| `NK1288` | a struct's rule, the `assert` after its fields, whose claim reads anything but its fields, paths, methods that change nothing, `comptime` values and literals ([ADR-contracts-v1](adr/adr-contracts-v1.md) D18). |
| `NK1293` | `@inline` given anything but nothing, `always` or `never` (Part I, 5.6). |
| `NK1294` | an `assume` outside an `unsafe` block ([ADR-contracts-v1](adr/adr-contracts-v1.md) D25). |
| `NK1295` | an `assume` in `std`'s Nikaia ([ADR-contracts-v1](adr/adr-contracts-v1.md) D27). |
| `NK1296` | `+`, `-`, `*`, `/` or `%` on a vector; the help names `wrapping_add` and `saturating_add` ([ADR-377](adr/adr-377.md) D4). |
| `NK1297` | a `simd::Fixed` whose lane count is not a literal power of two from 2 to 64, or a lane type other than an integer of 8 to 64 bits (D1, D2). |
| `NK1298` | a `shuffle` index that is not a constant or not below the lane count (D3); also a `lookup` whose indices the compiler does not prove below the lane count, the help writes `lookup_or_zero` or the `& splat(N - 1)` (D10). |
| `NK1299` | a lane shift, `<<` or `>>` on a vector, whose count is not a literal below the lane's width in bits (D3). |
| `NK1300` | an `assert` the compiler does not prove, or a precondition a call does not prove; the message says why and that not proved is not false, and `unproved-claims = "warn"` makes it a warning and a check where the claim is reached (14.2, [ADR-contracts-v1](adr/adr-contracts-v1.md)). |
| `NK1301` | `.to_string()` or `.clone()` called on a plain text literal: the literal is already text where text is wanted, so the call is dropped ([ADR-text-representation-v2](adr/adr-text-representation-v2.md) D30); and `.to_string()` on any receiver whose written type is text, since a view is a `String` already: the help drops it or writes `.clone()` where a copy is meant, and `nikaia fix` drops it; a type parameter that is text at a call is not this ([ADR-text-representation-v2](adr/adr-text-representation-v2.md) D8). |
| `NK1302` | an index reached by data from outside the program that the compiler does not prove in bounds, at the call where the data enters; the help writes the guard ([ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md) D6); also an index on a parameter of a `pub` function that its body does not prove and no written precondition states (D6). |
| `NK1303` | a divisor of `/` or `%`, or a plain `+`, `-` or `*`, reached by data from outside the program or on a parameter of a `pub` function, that the compiler does not prove safe; `wrapping_*`, `saturating_*` and `checked_*` are the author's handling and are not refused (D6, D7). |
| `NK1304` | `@unroll` before a `for` over a list that is not a build-time value, naming the list and why it is not known (Part II 10.3, [ADR-specialization-1](adr/adr-specialization-1.md) D2). |
| `NK1305` | a value that may be a run-time value - the loop variable of an `@unroll(up_to: N)`, a `comptime?` parameter in the function as written - where only a build-time value is allowed (D1, D3); also a `raw::static_bytes(b, n)` whose byte or length the build does not know, or whose length is below 1 ([ADR-pointers-v1](adr/adr-pointers-v1.md) D17). |
| `NK1306` | `mut` on a `for` binding that cannot be changed in place: a map's key (a `mut` in front of the whole head of a map, `for mut (k, v) in m`), a set's element, the element a lending adapter hands (`v.iter().enumerate()`). The message gives the reason, each in its own sentence: the key decides where the entry stands; the adapter hands read-only views. The help: take the entry out and insert it again after the loop, change a map's values in place with `mut` on the value alone (`for (k, mut v) in m`), or, for an adapter, the index loop ([ADR-views-v5](adr/adr-views-v5.md) D27, Part I, 3.3). |
| `NK1307` | (code to be reserved) `mut` in front of one name inside a lambda's tuple parameter, `fn((a, mut b)) { … }`, labelled at the `mut`. The form is not supported yet, and the message says so: refused now, possible later, not refused on purpose; in a `let` or a `for` it marks that name alone ([ADR-views-v5](adr/adr-views-v5.md) D24, section 6, #1133). The help writes what works today: `mut` in front of the whole pattern, which marks every name. |
| `NK1308` | a part from outside the program at a raw sink (`db::raw`, `html::Raw`, the `program` of `process::command`, a path under `fs::Root::Anywhere` or `Dir("/")`, a `Dir` root built from outside) that the compiler does not prove meets the sink's precondition and no `[allow]` key admits; a warning at `raw-sinks = "warn"`, the default. The message names the source and the sink; for a path the help names the three ways, a root the program chose, the guard `path::is_component` or `path::is_below`, and the manifest key of the operation and source ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D2-D4, D6, D11, D14, D15). |
| `NK1309` | a dependency's call that its own `[allow]` admits and the program's `[allow.packages.NAME]` does not; the message names the line (D5). The same code refuses a dependency's first operation on a raw pointer where the program's `[allow.packages.NAME]` does not say `unsafe-pointers = true` (15.1, [ADR-pointers-v1](adr/adr-pointers-v1.md) D10). |
| `NK1310` | a `match` in a grammar rule's pattern on a value not known while building (Part II 10.8). |
| `NK1311` | two fields of a struct read by `members[S]` that have one name in the input. |
| `NK1312` | a field `members[S]`'s `name:` leaves unread that has no default and is not a `T?`. |
| `NK1313` | an index, an overflow or a division the compiler does not prove, in a package built at `unproved-checks = "error"`; the walk's reason is a note, and the help writes the guard where the value arrives, after which the check is proved ([ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md) D5). |
| `NK1314` | a call to `process::shell`: `std` runs no shell, and the help writes the command with `process::command` ([ADR-raw-sinks-1](adr/adr-raw-sinks-1.md) D9). |
| `NK1315` | one field declared twice, in a struct or in an enum variant's braces; the message is at the second, the declaration's twin of `NK1172`. |
| `NK1316` | an index a rule over a `pub` field of a `pub` type would prove, in a library, where another package may write the field; a warning at `unproved-checks = "warn"`, an error at `"error"`. The message names the field, a note the guard where the value arrives, and the help the three ways out: the guard, a handling of the case, or the field narrowed from `pub` ([ADR-prover-found-facts-v1](adr/adr-prover-found-facts-v1.md) D3, [ADR-prover-refusals-v1](adr/adr-prover-refusals-v1.md) D5). |
| `NK1317` | one variant declared twice in an enum; the message is at the second. |
| `NK1320` | `meta::Field`, a reflected field's type, standing anywhere but as a parameter's type (Part II 10.3). |
| `NK1330` | a call of a grammar's entry without `words:` whose result can hold a `parsing::Symbol`, in a field, an element, a variant, a tuple or behind `?`, at any depth, where its grammar interns (reaches `ident` or `intern(p)`): the symbols would point into a table nobody can reach after the call. The label is at the call; the help writes `words: table` with a table made by `parsing::InternerContext()`. An entry that interns only on the way, its result holding no symbol, is called without it ([ADR-grammar-input-v1](adr/adr-grammar-input-v1.md) D11). |
| `NK1331` | an `immutable` binding whose value can change: its type reaches a `SharedMut`, a `Locked`, a channel end or another handle to storage changeable through another owner (the message names the path to the first such part), an item-level initializer that can throw (the help writes a `catch` or a `T?`), or a cycle among item-level `immutable`s (the message names it) ([ADR-389](adr/adr-389.md), Part I, 2.1). |
| `NK1332` | a format after the colon of an `f"…"` hole outside its table, or one that does not fit the value: a base on a value that is not an integer, a precision on one that is not a float, a `0` on one that is not a number. The message names the table (Part I, 2.5). |
| `NK1333` | a `ref` written in a declaration outside `extern "C"`: on a parameter, a receiver, a field, an element type, a local binding or a result. The help removes it (Part I, 6.5; [ADR-views-v5](adr/adr-views-v5.md) D4); at a call or in an expression it is `NK1137`, and `ref mut` is `NK1158`. |
| `NK1334` | is a **warning**, not a refusal: a parameter marked `keep` that the body never keeps. The help removes the word (Part I, 6.5; [ADR-views-v5](adr/adr-views-v5.md) D2). Raised in every file; the transition rule of `NK2302` does not apply to it. |
| `NK1335` | a `from` that does not name a way out's source: a way out of the body hands back a view of a parameter the written `from` leaves out, or the `from` names no parameter of the function (Part I, 6.6; [ADR-views-v5](adr/adr-views-v5.md) D8). |
| `NK1336` | a result that is a view, with no `from`, where there is no body to infer its source from: a trait's method, a function type, a foreign or Rust function (Part I, 6.6; [ADR-views-v5](adr/adr-views-v5.md) D8). A `use` line is refused at that line ([ADR-286](adr/adr-286.md) D1, D11, D13, D14): `NK1337` it names a path that is no directory package of the project or of a dependency (*`use` takes a package name only, not a path into it*; ADR-286 D37, D42); `NK1338` it gives a package a name an earlier `use` of the file gave (*`x` is used twice in this file*); `NK1339` it names a package that is not an official one (17.3) in a single file outside a project (*a single file outside a project has no dependencies*); `NK1340` it names a file of the same package (*the files of a package already see each other*); `NK1341` it names a package no dependency declares (*there's no dependency called `x`*), or a directory `[directories]` calls `ignore` or `resources`, which holds no code; code outside a `test` block that uses a directory called `tests` is refused under it too ([ADR-286](adr/adr-286.md) D40). A directory of a dependency that the dependency's own `[directories]` calls `ignore`, `resources` or `tests` is refused the same way, also in a `test` block, and the message names the dependency and the kind (D42). |
| `NK1342` | a value whose type the compiler does not know goes where its form depends on that type: into a `T?` it does not widen into, as the left side of a `??` whose fallback is not a number, or as the key of a map whose key type nothing pinned (C.4, [ADR-005](adr/adr-005.md) D7). Also a `null` a `let` binds that no use gives a type ([ADR-278](adr/adr-278.md) D4). |
| `NK1343` | an internal compiler error: rustc refused the Rust a program the checker accepted was lowered to (C.1); it stands at the `.nika` span the first failing Rust came from, the rustc text follows under `rustc output:`, and a help asks for a bug report. |
| `NK1344` | a root in `[features]` that names nothing, or an item that is not `pub`; the help names the closest `pub` path ([ADR-393](adr/adr-393.md) D2). |
| `NK1345` | a feature of a rust-library that does not build alone or together with the others: rustc refused the crate under that combination; it stands at the feature's root in `nikaia.toml` and names the item the feature lacks (D6). |
| `NK1346` | `[features]` in a package built as a program, or `--features` on such a build (D5). |
| `NK1347` | a feature list, `default`'s or `--features`', that names a feature `[features]` does not declare, or a feature name Cargo does not accept (D2). |
| `NK1348` | `[rust-library] root` names a file the package does not have, or `[rust-library]` stands in a package whose artifact is not a rust-library; it stands at the key in `nikaia.toml` (D7). |
| `NK1349` | an `@stream` entry whose body does not repeat one item on a fixed path: it names no item type, has more than one alternative or an action, or has not exactly one element, through its sequences and groups, that repeats a rule of the item's type (`item*`, `item+`, a counted repeat, `list(item, sep)`) ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D7). |
| `NK1350` | is a **warning**, not a refusal: a `.clone()` that copies nothing new. Of a value that was only just made and that no name holds (a text with holes, a list or struct literal, a call whose result is its own), the help deletes `.clone()`; not where the result is a view or may be either kind of text, where it is a shared handle, whose `.clone()` is another handle, or where the copy is made to be changed. Of a value whose type copies by itself (a number, a `bool`, a `scalar`, a type whose every part copies, [ADR-294](adr/adr-294.md) D9.1), the help deletes `.clone()`, except of a value whose type a grammar rule takes as a parameter, since another copy of the rule may need it ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D1); of a `let` made in the function at its last use on every path, not lent to a view still read and not inside a loop or lambda the `let` stands outside of, the help hands the name itself; of a place a `for` walks whose body neither changes the place nor keeps an element that does not copy, the help deletes `.clone()`, since a `for` lends ([ADR-views-v5](adr/adr-views-v5.md) D5); the body may change another field of the same struct; of a field or element copied into a `let` that is only read (not `mut`, not handed over, handed back or read inside a lambda the `let` stands outside of), the help deletes `.clone()`, since a `let` over a place is a view of it (ADR-views-v5 D5), where from the `let` to its last read nothing changes that place, a part of it or all of the root; `walk.seen += 1` changes no `walk.name`, a root handed on as `mut` changes every place in it, and a list is one place with its elements. A copy whose deletion the compiler would refuse (`NK2305`, `NK2105`, or `NK2108` for a `let` with a written `String` over a `mut` parameter's field) is not said. Of the copies a function without `pub`, or a method of a type's own `impl`, returns of one parameter that is lent (plain or written `ref`) or a part of it, where every other way out is such a place, `null` or a call of the function itself, and at least one call only reads the result and leaves the argument as it is meanwhile, the help deletes them all, since such a function hands back a view (ADR-views-v5 D9, D12), writes `.clone()`, or `?.clone()` where the result may be `null`, at each call that keeps the result, and deletes the `ref` of a parameter written with one, since a plain parameter is lent (ADR-views-v5 D2, D4). A call in another file of the package counts as one that reads, but it may not keep the result, because the edit writes into the function's file alone: there the copy is said only where every call reads the result on the spot, or binds it to a `let` that is only read while its argument, lent to the caller or made there, is only read too; a parameter, a name or a field of the function's name is no call of it. It is not said of a trait's method, of a method whose name another method of the file has, of a function that is `pub`, throws, is generic or is handed on as a value, or of a map's entry. Any other clone of a parameter is not said: a plain parameter is lent (ADR-views-v5 D2). |
| `NK1351` | a program build, or `nikaia run FILE`, of an entry without `fn main`, refused before anything is lowered; the help adds `fn main()` or names a library `artifact` (13.3). *Decided, not built yet:* |
| `NK1352` | a store through a door of `SharedMut[T]` or into a `Locked[T]` field that can close a cycle of handles, with no back edge proved; the message names the line, the cycle and the index form ([ADR-shared-handle-cycles-1](adr/adr-shared-handle-cycles-1.md) D2). |
| `NK1353` | `chars()` called on text (`String` or `str`), which names no unit and which `std` does not have; text is read through `.bytes`, `.scalars` or `.graphemes` ([ADR-320](adr/adr-320.md) D3). The refusal carries an edit, `.scalars` for `.chars()`, which `nikaia fix` makes although the finding is an error. A type's own `chars` method is not text and is not said. |
| `NK1354` | is a **warning**: a `.collect()` whose list is only counted or walked once. Of `IT.collect().len()` the help writes `IT.count()`, which runs every step in the same order and builds no list; of `for p in IT.collect()` it deletes `.collect()`, since a `for` walks a sequence itself, where the loop is not `for mut`, its body names no binding the chain reads (`for k in m.keys().collect() { m.remove(k) }` keeps its copy) and every step of the chain is pure, as an `assert` condition is ([ADR-contracts-v1](adr/adr-contracts-v1.md) D2; a lambda is not shown pure, so a chain with one keeps its list). Only a `std` sequence that neither pauses nor throws, collected into a list, is said: a collect into a set or a map drops duplicates, and a type's own `collect` is its own. `nikaia fix` makes both edits. |
| `NK1355` | a call with a second spread before its `;`, `f(..t, ..u)`, or a spread there of a value that is not a tuple ([ADR-call-spread-v1](adr/adr-call-spread-v1.md) D4); the same for the spread of a struct after the `;` is decided and not built yet (D2, D3). |
| `NK1356` | a `command.run` call that leaves out an option `main` and the picked function share; the help names it ([ADR-cli-v1](adr/adr-cli-v1.md) D11). |
| `NK1357` | two parameters that flatten to the same command-line name inside `main`, inside one function, or in `main` and a function with another type (D11). |
| `NK1358` | a spread of `command.args` or `command.options` into anything but `run` of the same, unchanged `command` parameter (D10). |
| `NK1359` | a `@stream` call whose items view the input it is parsed from (an item type holding a view, ADR-views-v5 D5), used where its walk keeps the parser's thread: held and passed on, handed back, stored, given to a task, or walked by a `for` inside a `catch` or whose body pauses; the message names the use and "The other methods of a `@stream` walk" (#2709); only a `for` over the call, or over a `let` of it that one `for` walks, runs as the parser's `each` ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D7). |
| `NK1372` | is a **warning**: a `let v = SEQ.collect()` of a `std` sequence into a list that is afterwards only read again as the sequence offers it. Where `v` is walked once, by one `for` over it at the `let`'s own level whose body does not name it, the help writes `for c in SEQ` and deletes the `let`, and `nikaia fix` makes both edits where `SEQ` is a name, fields and calls without arguments. Where `v` is only counted and read once, at an index that starts at 0 and grows by 1 as the last statement of the one `while i < v.len()` loop that reads it, the help writes the same `for`. Where `v` is `s.scalars` of a text and every item read from it is only compared with an ASCII character literal (directly, or through a `let c = v[i]`), the help reads `s.bytes[i]` for `v[i]` and `s.bytes.len()` for `v.len()`: every byte of a scalar beyond ASCII is `0x80` or more and fails each such comparison as the scalar does ([ADR-320](adr/adr-320.md) D11); each index is a `let mut` of the block that starts, and is set again, only at 0, within an ASCII prefix a `starts_with` of an ASCII text literal the start stands under has shown, or at a parameter of a function, neither public nor a method, whose every caller in the package hands 0 or such a value for the same text. It says nothing where `v` is changed, kept, handed on or handed back, has an item handed on or copied out, is read at an index computed otherwise (`v[i + 1]`), or is read from an index that starts after a prefix not shown ASCII or that a caller does not answer for. |
| `NK1383` | refuses `len()` called on text (`String` or `str`, or `o?.len()` on an optional one), which does not say what it counts; text is counted through a view that names its unit, `s.bytes.len()` in constant time, `s.scalars.count()`, or asked `s.is_empty()` ([ADR-320](adr/adr-320.md) D3). The refusal carries an edit, which `nikaia fix` makes: `.bytes.len()` for `.len()` (`o?.bytes?.len()` for `o?.len()`), and `s.is_empty()` or `!s.is_empty()` where the length is compared with 0 (`== 0`, `!= 0`, `> 0` and the mirrored forms). A type's own `len` method is not text and is not refused. |
| `NK1385` | is a **warning**: a `let mut out = String()` (or `""`) whose every change is a `push` or `push_str`, inside one loop over a source `s` (`for x in s.scalars`, or another view of `s`; `for i in 0..<s.len()`; `while i < n` with `n` the length of `s` or of a view of it), of a part of `s` (the loop's item, an index or a cut of `s` or of a view of it, `s.between(p, q)`, `s.before(p)`, `s.after(p)`), so that `s.len()` bytes bound it; the message names the loop and the source, and the help writes `String(capacity: s.len())` for the empty text (Part I, *Room ahead is an option of the constructor*; [ADR-149](adr/adr-149.md) D5). It says nothing where `out` has a capacity already, where anything else is pushed (a literal, another value), where a push stands in a nested loop, or where the loop walks another source. |
| `NK1386` | an alternative of a grammar's choice that is never tried, because an alternative before it with an action that cannot fail matches every input, is its start, or is its start but for a last literal that its own begins with (`"<" | "<="`); the message names both alternatives and the rule, and the help asks for the longer one first or the one that always matches last (Part II 10.8). |
| `NK1389` | a `pub` generic function of `std` that is a shape walk: a `match` on its type parameter's kind with an arm that binds a type (`Struct(s)`, `List(it)`, …) or names a kind with parts, a member of the type (`T::fields`, `T::name`, …), or a call handing its own type parameter to a shape walk; `std` is lowered once, before the programs that use it, so no copy per type can be made there. The message names the function and the arm or member, and the help asks for a kind test, whose arms only narrow (`Text`, `Bytes`, `I64`, …, `else`) and which is written once ([ADR-type-kinds-v1](adr/adr-type-kinds-v1.md) D11). |
| `NK1390` | `never` written anywhere but as the result of a function or of a function type: a parameter's, a field's or a `let`'s type, a type argument, `never?` ([ADR-never-v1](adr/adr-never-v1.md) D1). |
| `NK1391` | a function declared `-> never` whose body can reach its end: its last statement is not a `throw`, a `panic(…)`, a call of a `never` function, a `while true` no `break` leaves, or an `if` with `else` or a `match` every branch of which ends so; the message is at that statement (D2). |
| `NK1392` | a `return` in a function declared `-> never`, with or without a value (D3). |
| `NK1393` | `main` declared with a result other than `never`: `main` hands back nothing or is `-> never`, and the exit status comes from a fatal error or `process::exit`; the help asks to leave the result out, write `-> never`, or call `process::exit(code)` ([ADR-never-v1](adr/adr-never-v1.md) D11, Part I 5.5). |
| `NK1394` | is a **warning**, `NK1350`'s twin where the copy stands in the callee: a value made in the argument itself (a call's result, a list or a struct literal) handed to a parameter of a function of the package that copies it whole. Such a parameter is neither `mut`, `keep` nor written `ref`, its body does not keep it, its type does not copy by itself, and its only use is one statement of the body that copies it into a `mut` parameter: a `for t in ts` whose body only pushes `t.clone()` there, or one `.clone()` of the whole pushed or assigned there. The value is copied and dropped where handing it over would cost nothing; the warning stands at the argument, and the help asks the callee to keep the parameter (`keep ts: …`, [ADR-views-v5](adr/adr-views-v5.md) D34) and push its elements themselves (`for t in ts { out.push(t) }`), so a caller that still needs its value after the call hands a `.clone()` and the copy stands where it is needed. A name handed there is not said, nor a parameter the callee keeps, nor a method's parameter. |
| `NK1395` | is a **warning**: a call left at run time that gives the same value every time it is reached. The call stands in the body of a `for`, `while` or `loop`, or of a lambda; each of its arguments, and at least one, is a build-time value by Part II 10.2 (a literal, a `comptime` read by name, a field or an element of one, a list or a pair of such); the callee is a function of the package the build may run, `sync`, touching nothing and failing with nothing as its ledger entry records it; and its result crosses to run time by its type (a whole number, a float, a `bool`, text, a list of such, a `struct` or an `enum` none of whose fields or variants owns memory, a `T?` of one). The warning stands at the call, and the help writes the `comptime` binding at item level that computes it once while the program is built (`comptime PARSE = parse("let x = 1 ;")`), used in its place. It says nothing where an argument is a run-time value, where the callee touches anything (the console, a file, a clock) or can fail, where the result owns memory by its type, at a constructor, or inside a `comptime`'s own initialiser. |
| `NK1397` | a label on a group of a sequence in a grammar, `x:( "[" s:raw_ident "]" )`: a group yields as the pattern inside it and a sequence each of its bindings, so there is no single value to bind; the help names the labels inside, which the action reads (Part II 10.8). |
| `NK1398` | a second `impl` of one trait for one type, with other arguments than the first, `impl Map[String, i64] for Registry` beside `impl Map[String, String] for Registry`; a type implements a trait once, over every ledger the program reads; the message names the first `impl` (D4). |
| `NK1399` | a trait named against its parameters: a trait with type parameters named without its arguments, with too few or too many, in a bound or an `impl`'s head, or a trait without parameters named with brackets; the help writes the trait's parameters ([ADR-generic-traits-v1](adr/adr-generic-traits-v1.md) D2). So is a pattern whose brackets hold too few or too many arguments for its type, or stand after the variant, `Mode::Back[E](p)` ([ADR-generic-enums-v1](adr/adr-generic-enums-v1.md) D9). |
| `NK1400` | an `io::byte_lines(line_cap: n)` whose cap is a constant below 1, which no line with a byte in it would fit, or a `@stream` entry's `item_cap: n` below 1, which no item would, or a grammar entry's `depth: n` below 1; the help names a value of at least 1 ([ADR-recursion-depth-v1](adr/adr-recursion-depth-v1.md) D7; [ADR-byte-lines-v1](adr/adr-byte-lines-v1.md) D2, Part III 17.1; [ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D15); and a grammar's `until(t; keep: n)` below 1, `until(t; max: n)` below 0, or either bound not known when the grammar is compiled ([ADR-grammar-until-bound-v1](adr/adr-grammar-until-bound-v1.md) D2). |
| `NK1401` | a `net::IpAddr`'s `mask(bits)` whose width is a constant no address takes: below 0, above 128, or above 32 where the address is written as `net::IpAddr::V4(…)`; the help names the widths that are ([ADR-ip-address-v1](adr/adr-ip-address-v1.md) D2, Part III's `std::net`). |
| `NK1405` | a handle parameter of an `extern` declaration that says neither `ref` nor `mut`, or one of the handle's release that says either; the help names both words and what each claims (15.1, [ADR-c-boundary-v2](adr/adr-c-boundary-v2.md) D20). |
| `NK1406` | `ref` before a parameter's name other than `ref self` and a handle parameter of an `extern` declaration (15.1, D20). |
| `NK1407` | a `len` that names neither a number parameter, an out-parameter of a number, a constant, nor a call of a declaration of the same block over this one's parameters whose every handle parameter is `ref`; the help names the four sources (15.1, D15). |
| `NK1408` | a result clause that does not fit: `of` naming no handle parameter, `of` on a result that is not a `ref Array[T]`, a `ref Array[T]` result without `of` or `len`, a `Vec[T]` result without `released by` and `len`, or a `released by` or `grown by` naming no declaration of the block that takes the address (15.1, D16, D18, D19). |
| `NK1409` | a `Vec[T]` a C function hands back whose element type does not cross by value: neither a number, `bool`, `scalar` nor a `pub extern struct` (15.1, D16). |
| `NK1410` | a grammar rule that declares an option named `positions`, `words`, `item_cap` or `depth`, the names of the build options every entry takes at a call; the help asks for another name ([ADR-grammar-variants-v1](adr/adr-grammar-variants-v1.md) D5). |
| `NK1411` | `positions:` at a call of an entry that is not `@stream`, whose whole-input parse cannot choose it yet ([ADR-grammar-variants-v1](adr/adr-grammar-variants-v1.md) D4), or `item_cap:` there, which bounds the items of a stream ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D15). |
| `NK1412` | *(decided, not built yet)* an enum read by its shape (`variant_by_shape`) two of whose variants can begin with the same byte; the message names both and the byte ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D13). |
| `NK1413` | *(decided, not built yet)* a type written where a rule stands that does not implement the trait whose rule names it; the help writes the `impl` ([ADR-grammar-typed-read-v2](adr/adr-grammar-typed-read-v2.md) D16). |
| `NK1414` | *(decided, not built yet)* a rule that comes back to itself at its start through another rule, `a` beginning with `b` and `b` with `a`, or a rule each of whose alternatives begins with the rule itself; the message names the path, the help says to write the operators of one precedence as alternatives of one rule (Part II 10.8). |
| `NK1420` | a `hint::here(value)` whose value one register of the target does not hold: a text, a list, a struct, a tuple, or a `simd::Fixed` wider than the target's vector register; the help names the bytes that register holds and asks for one value of it ([ADR-hint-here-v1](adr/adr-hint-here-v1.md) D3, Chapter 16). |
| `NK1430` | is a **warning**: a parameter of `main`, an option or a subject, that nothing in its body reads; `let _ = name` reads it. The help asks to read it, to ignore it with `let _ = name`, or to remove it (Part I 5.5). |
| `NK1431` | a parameter of `main` whose name starts with `_`: the command line and the help show the name, and an option's flag would be `---name` (Part I 5.5). |
| `NK1432` | the left side of `=` or of a compound assignment is no place: `3 = a`, `two() = 5`, and the `3` in `(a, 3) = two()`. A place is a name, a field or an element, and in a tuple a position may be `_` (Part I 2.1, [ADR-tuple-assignment-v1](adr/adr-tuple-assignment-v1.md) D4). |
| `NK1433` | a range in a pattern that holds no value, `9..=5`, whose arm could never be taken, or one whose ends are not two numbers or two characters; the help turns the ends round ([ADR-patterns-v1](adr/adr-patterns-v1.md) D28). |
| `NK1434` | (**warning**) a range that does not say whether it includes its end, `a..b`, in a `for`, a cut, a value or a pattern: it includes it, and `nikaia fix --only NK1434` writes `a..=b`; the help names `a..<b` for a range that stops before it ([ADR-patterns-v1](adr/adr-patterns-v1.md) D29). |
| `NK1435` | an `impl` of a trait that requires another one the type does not have (Part I 4.7). One message lists all missing traits, with the way from the written trait to each, the declaration that requires it, and the `impl` to add with its methods' signatures. |
| `NK1436` | a trait that requires itself, directly or through others, with the circle written out, or one that requires `Struct`, `Enum` or `Fn`, which say what a type is and not what it does (Part I 4.7). |
| `NK1437` | a method name declared twice in a trait and the traits it requires; both declarations are shown (Part I 4.7). |
| `NK1442` | a `[dependencies]` key and a directory package under `src/` have one name, so a `use` of it could mean either. The message names the entry in `nikaia.toml` and the directory; the help renames one of them. An official package nobody declares yields to the directory instead ([ADR-286](adr/adr-286.md) D37). |
| `NK1443` | a row of `[directories]` whose kind is none of `ignore`, `resources`, `tests` and `crate`, or whose key names no directory of the project; `tests` and `crate` need one under `src/`. The message shows the row in `nikaia.toml` and the help lists the four kinds ([ADR-286](adr/adr-286.md) D40). |
| `NK1444` | a cycle through a directory that `[directories]` calls `crate`: crates can't depend on one another in a cycle. Two such directories use one another, or one uses the project it is in or a directory in the project's crate. The message names the packages of the cycle; the help moves what they share into a directory that is a `crate` too, or takes the row out ([ADR-286](adr/adr-286.md) D39, D40). |

**`NK21xx`: Running at once, and capture.**

| Code | Meaning |
| :--- | :--- |
| `NK2101` | a task takes ownership of a variable still used afterwards (Part I, 8.3). Raised only where the type is known and a move takes it away: a number, a `bool`, a `scalar` and a view are copied, so the name keeps working; a handle on a `Shared[T]` is duplicated, the exemption Part I 8.3 states; nothing is claimed about a type nothing describes (C.4). An assignment between the task and the later use clears it. |
| `NK2102` | is **retired** and not reused: a task may pause at every setting (Part I, 8.1.2), a `par_iter()` lambda of `map`, `filter` or `for_each` too (Part II, 12.6). |
| `NK2103` | a lambda after `async` names an argument, and a task is handed nothing (Part I, 8.1.2): `async` starts a body, it does not call it. |
| `NK2104` | a task and what runs beside it meet on a resource, and the message names it: an `async` task and a statement of its window, the tasks of one call's arguments or one operation's operands and what the main line computes beside them, or two runs of a `par_iter()` lambda (Part I, 8.1.2; Part II, 12.6); the touch sets decide whether they are independent. The same code refuses a binding the window changes while a task names it, naming the binding. A lock, a channel's end, a task handle and a child process are named by the binding that holds them, so two sends on two senders meet on nothing and two on one sender meet; standard input is a write, the clock and the environment are reads ([ADR-touch-kinds-v2](adr/adr-touch-kinds-v2.md) D1-D5). Tasks of a `limit: 1` form are not checked against each other. A pause touches nothing, so a task that waits is checked like any other: whether a call pauses is its missing `sync` line, never its touch set ([ADR-async-v7](adr/adr-async-v7.md) D46). A task this compiler cannot account for is not refused (C.4), and draws `NK2127`. Where the order cannot change the meaning, the pair is accepted ([ADR-races-v1](adr/adr-races-v1.md) D1-D4): whole lines from `println` or `eprintln` on one stream; a file both sides write only with `line` on a handle opened with `append: true`; `update` calls on one `SharedMut` whose bodies are each `v += k` or `v -= k` with `k` not reading the value, each the same of `v = max(v, k)` and `v = min(v, k)`, or each `v.insert(x)`; and `update` and `set` on a value made with `SharedMut::any_order(v)`. `print`, `eprint`, any other write, and a `get` or `access` beside an update still meet. The manifest's `[races]` table (13.3) sets per kind - `stdout`, `stderr`, `files`, `shared` - whether those pairs are accepted (`allow`, the default), warned (`warn`, `NK2128`) or refused again here (`deny`, the marker included); `nikaia build --races` lists every pair and what was decided. |
| `NK2105` | data used after it was handed to something that keeps it: an argument the callee keeps, the receiver of a method that takes `self` (a task handle after its `join()` or `cancel()`, [ADR-async-v7](adr/adr-async-v7.md) D12), a key or a value written into a container, a field or an element of a literal, a `let` that renames it, an assignment. Inside a loop or a lambda the hand-over itself counts; a second use in the same statement, and a use of the part handed over or of the whole it was part of, count too. So does a later use of a name that keeps a lambda, a lazy step's or one bound by a `let`, which reads what the lambda borrows: reported at the hand-over, with a label at the name's `let` and one at its use (Part I, 6.5). |
| `NK2106` | a part of a value that is only lent here — a lent parameter, a `for` binding over a list, a `let` over a place — handed to something that keeps it: the owner still has it. |
| `NK2107` | a lambda handed to a `par_iter()` walk changes a name bound outside it — an assignment, or a method that changes what it is called on: every core would write it at once (Part II, 12.6). An `async` task that changes a name bound outside it is the same refusal, whatever runs beside it: it runs at once with everything after its start ([ADR-async-v7](adr/adr-async-v7.md) D7). Asked at every number of workers; the way out is a `map` and a `collect`, a task that produces a value (`let n = async count()`), or a `SharedMut` changed through `update`. |
| `NK2108` | a part of a `mut` parameter or of `mut self` taken out and not given back on a way out of the function - its end, a `return`, a `throw` - or by the end of a loop's turn, where the place is declared outside the loop; or a `throw` or a call that can fail standing between the taking and the giving back (Part I, 6.5): the value is the caller's and is whole whenever the caller can see it. The way out is to assign the part or the whole first, or to build the value by value, `fn f(e: E) -> E`. |
| `NK2109` | a bound `TaskHandle` - an `async(detached)`'s, or one a call hands back - leaves its scope on some path without being taken by `join`, `join(within:)`, `detach` or `cancel`, or handed on (Part I, 8.2). A `join(within:)` without `on_timeout: task::OnTimeout::Cancel` takes it only where it does not time out: in the handler of its `task::TimedOut` the handle is still live and is asked for on every path; the message names `join()` and `detach()` as the ways out. A child handle (`async(handle)`) is not asked: its group waits for it. |
| `NK2110` | a task with nothing beside it: nothing runs between its start and its wait point or its group's end - `f(async g())` with no other argument computed beside it, `let x = async g()` named in the very next statement, an `async` statement that ends its group (Part I, 8.1.2); the help removes the word. |
| `NK2111` | an `async { … }` that starts no task: its statements run in order and it waits for nothing; the help names `async fn { … }` for a task of several steps. |
| `NK2112` | `limit:` on a form that starts one task, `async e` or a handle form. |
| `NK2113` | and `NK2114` are **retired** and not reused: `task::cancel` is removed, and a task is cancelled only through its handle ([ADR-async-v7](adr/adr-async-v7.md) D14). |
| `NK2115` | `async` before a function's declaration, a `let` or a loop: whether a function pauses is inferred (Part I, 8.1), and `async` is a prefix of an expression. |
| `NK2116` | and `NK2117` are **retired** and not reused: the `async` loop is removed ([ADR-async-v7](adr/adr-async-v7.md) D30). |
| `NK2118` | is **retired** and not reused: a value form's failure arrives at no `catch` inside the binding's block, since it is waited for before the whole statement that names it ([ADR-async-v7](adr/adr-async-v7.md) D6, D22). |
| `NK2119` | (**warning**) a `par_iter()` chain the committed ledger recorded as running in pieces has a lambda that can now pause, so it runs one task per element; at the call that made it pause, with the calls that lead there (Part II, 12.6); committing the ledger acknowledges it. |
| `NK2120` | an `async` form inside a loop's body: `async` starts only tasks whose number stands in the source (Part I, 8.1.2); the help writes `xs.par_iter().for_each fn(x) { … }`. `async(detached)` is not refused there: a free task belongs to no group of the function ([ADR-async-v7](adr/adr-async-v7.md) D42). |
| `NK2121` | a deferred handle (`async(deferred)`) that is neither started nor cancelled on some path, or started twice, and `start()` on a handle that is not deferred (Part I, 8.1.2; [ADR-async-v7](adr/adr-async-v7.md) D12). |
| `NK2122` | a child handle (`async(handle)`) that leaves its group: returned past it, or stored in a value that outlives it (Part I, 8.1.2); the help writes `async(detached)`. `NK2123`, `NK2124` and `NK2125` are **retired** and not reused: the forms they warned on, `spawn fn { … }` with `std::task::spawn`, `overlap { … }` and `task::scope`, are removed ([ADR-async-v7](adr/adr-async-v7.md) D33, D39). |
| `NK2126` | (**warning**) a `select` block, which `async(race) { … }` replaces (Part II, 12.4; [ADR-async-v7](adr/adr-async-v7.md) D44): with the edit to `async(race) { … }`, each arm's call a statement of its own line, where every arm is a call whose value the block gives or drops, none where an arm binds its value for a body of its own; `nikaia fix --only NK2126` makes the edits. |
| `NK2127` | (**warning**) a task `NK2104` does not check because a call in it, or in a statement of its window, has touches nothing describes - in `std`, the functions [ADR-touch-kinds-v2](adr/adr-touch-kinds-v2.md) D6 leaves without a line, such as `process::run` and `mem::usage`; at the task, naming the call ([ADR-async-v7](adr/adr-async-v7.md) D46). |
| `NK2128` | (**warning**) a pair `NK2104` accepts because its order cannot change the meaning, on a kind the manifest's `[races]` table sets to `warn`: at the task, naming the resource and both places ([ADR-races-v1](adr/adr-races-v1.md) D7). |
| `NK2129` | is reserved. |
| `NK2130` | a step other than `map` or `for_each` on a walk made with `race:`, or `map` or `for_each` after another step there: a race keeps one end, so nothing is left to combine (Part II, 12.6; [ADR-async-v7](adr/adr-async-v7.md) D48); the help names `map` for the winner's value. |

**`NK22xx`: Locks & suspension.**

| Code | Meaning |
| :--- | :--- |
| `NK2201` | I/O while holding locked data (Part II, 12.2). Reading a `fs::Mapped` is a **page fault**, a disk read that neither suspends nor takes a lock, so `NK2202` and `NK2203` say nothing about it; inside a door it is a disk read with the lock held. Both read shapes are asked — a method on it and an index of it — and the claim is the **type's own** `touches` column, so a second such type is a line in a ledger. A type whose column says nothing is not refused (C.4). The way out is reading what the block needs before the door. |
| `NK2202` | a `sync` function called something that can pause (Part II, 12.1), answered from the ledger (13.5); and a call that can pause, or a `for` over a sequence whose step does, inside a door's block, which would hold the lock across the wait (Part II, 12.2). A **free** call is resolved by name, and a **method** call by the type checker. A call that pauses only on some targets (`pauses-on`, 13.5) is refused only in a build for one of them, and the message names the target and the level where it does not pause (17.2). |
| `NK2203` | a lock taken while a lock is held: written one inside the other, reached through a chain of calls, or an `async` form inside the block, because its children run while the lock is held. The `locks` column propagates *touches a lock* over the call graph `sync` uses, with a `spawn`'s body excluded and a trailing lambda's counted. A `println` takes standard output's own lock and counts. Asked on `Holds` and never on the column's third answer, where the runtime check applies (C.4). `get` and `set` hold nothing open, so neither is asked. The way out is asking for both at once: `access_all(a, b) fn(x, y) { … }` (Part II, 12.3). |
| `NK2204` | an assignment to a `SharedMut` directly; the message names the door, `kasse.set(42)` for `kasse = 42`. |
| `NK2205` | a `set` given a value that was **seen** in a lock, or standing under a condition that was: what a lock hands out is a `Seen[T]`, the stamp travels with the value, and the message names `update` and `set(…; after:)`. The `get` written inside the `set` is the smallest case. `set(…; after: seen)` is not asked: if the lock still holds what was seen, every decision taken on it still holds. |
| `NK2206` | a lambda that **pauses**, handed to a parameter whose function type says `sync`: `NK2202`'s shape one level over. A lambda that does less fits a type that allows more, never the other way round. Asked of what the body's calls say in the ledger; a callee nothing describes leaves it unasked (C.4). |
| `NK2207` | an `update` or `update_all` block that assigns to its `mut v` without reading it: a `set` through the back door, refused as one. |
| `NK2208` | `set_after` written by hand on a lock: it is how `set(…; after: …)` is lowered, and writing it directly would drop a failure nothing in the contracts describes (C.1). Worked through in C.6. |
| `NK2209` | a call that can **pause**, inside a grammar's action, or inside a fold's `init`, `step` or `merge`, which is action code too. The same demand holds for a lambda of `Par::fold`, `par_fold` and `par_pieces` (Part II 12.6), and on a `fold` lambda the help names the chain `map` (pausing) followed by `fold`; a `map`, `filter` or `for_each` lambda of `par_iter` and a task may pause (Part II 12.6, Part I 8.1.2). Asked where the free call and the method call meet, and only where the ledger answered; a callee nothing describes is not refused (C.4). The message names the rule. |
| `NK2210` | `sync(f)` names what is not code the call runs: a name that is no parameter, a parameter that is not a function, or one the function keeps (Part II 12.1, [ADR-288](adr/adr-288.md) D31). |
| `NK2211` | (**warning**) a `pub` function the committed ledger says could not pause (`"inferred"`) can now, at the statement that made it and with the calls that lead there ([ADR-288](adr/adr-288.md) D32); committing the ledger acknowledges it. |

**`NK23xx`: Aliasing.**

| Code | Meaning |
| :--- | :--- |
| `NK2301` | cannot change a collection while looping over it (Part I, 6.8). |
| `NK2302` | a body keeps a parameter not marked `keep` (Part I, 6.5): it stores the parameter, or a part of it, into something that outlives the call, gives it to a task, or hands it to a callee whose parameter keeps it. Keeping is inferred over the call graph and fails closed: a use the inference cannot resolve counts as keeping. The help adds `keep` ([ADR-views-v5](adr/adr-views-v5.md) D2). The same code refuses an `impl` method that marks a parameter, or `self`, otherwise than its trait's method: the trait's signature fixes the mark. *Transition rule*, removed by the migration (#1213): until `keep` is written everywhere, an unmarked kept parameter is refused only in a file that writes `keep` at least once. A result that points into several parameters is not refused (Part I, 6.6). |
| `NK2303` | is **not a refusal**: a view of a buffer a body made, or of anything it owns, may be handed out of it, and the buffer lives in the anchor of whatever holds its views; a local that is no text or bytes (a list, a struct) handed back as a view, bare or in a `ref` field of the struct returned, moves whole into the caller's keep ([ADR-tether-v1](adr/adr-tether-v1.md) D23); so does an argument made in a call whose result is a view of it. |
| `NK2304` | what the tether cannot lower: one buffer handed both to a task and out of the function, which has no one owner; and a container of **structs** holding views that drops entries inside a loop, where the container is not a list or a view in the struct is not text (a list of structs of text views is held, one handle per buffer). In that last case a call on the subject is treated as keeping what it is given, which narrows the signature rather than refusing. The same code refuses an element of a list the function made handed back as text, bare, through a `let` or in a field, where the list is not declared with its type, not a list literal of text made there and not a list a call of a function or of a method its name alone finds handed back (`let xs = m.words(a)` where two types declare `words`, then `return xs[0]`): out of those the list moves into the caller's keep and the element is a view of it ([ADR-tether-v1](adr/adr-tether-v1.md) D23); the help names a copy with `.clone()` and declaring the list's type. |
| `NK2305` | data changed in place while a view that may point into it is still used (Part I, 6.6): a method that changes the value, or an assignment to a part of it, between the call that made the view and a later use of the view. Reported at the change. A name that keeps a lambda, a lazy step's or one bound by a `let`, is a view of what the lambda borrows, and reading what it changes is refused as well. The list a `for` walks, itself or through a walk of it (`v.iter()`), is lent to its body (Part I 3.3): any change of it inside the loop (a method that changes it, an assignment to a part of it or to the whole) is this code, its label on the `for` head saying *`v` is lent to this loop*; reading it stays allowed. A view is also a name bound to an element or a field read off a place, or to a `??` whose answer is a view of its left side (`m[k] ?? return`, `f.result ?? return` with `f` a view), and it may point into the variable the place starts from and into whatever that variable views. A change to a field the view does not read, one that neither holds the place read nor lies inside it, is not reported, unless an element is on the way to either. The same code refuses handing that data to a callee that takes it as its own (a parameter not lowered as a view, because the body keeps or changes it; `push` on a list too), reported at the call; its label says *`take` keeps `y` and may change or discard it*, and its help adds handing over a copy, `take(y.clone())` ([ADR-views-v5](adr/adr-views-v5.md) D9). The same code refuses a call of a method that changes a value and is handed, by reference, a place read off that value or a view into it (`self.use_it(self.f)`, or `f` bound by `match self.funs.get(k) { f => self.use_it(f) }`), reported at the call: the value is lent `mut` for the whole call ([ADR-views-v5](adr/adr-views-v5.md) D11), and the help hands a copy, `self.f.clone()`; so is a call of a function that lends one argument `mut` and is handed another read off it (`rename(c.name, c)`), a branch that ends in such a place, or a lambda that reads it. **An element is reached through its whole list**, so a field of it counts as the list: `ps[i].a.take(ps[j].b)` is this code, as is a change of `ps[0].a` while a view of `ps[0].b` bound before it is still used. Two different fields of one element, reached in one call by the same literal or the same name that nothing in the call changes, are apart and are not: `ps[i].a.take(ps[i].b)` borrows `ps[i]` once; a computed index (`ps[i + 1]`) does not show one element and is bound to a name first. A value that copies by itself (`use_rule(c.rules[0], c)` with a `Rule` of numbers; [ADR-294](adr/adr-294.md) D9.1), or a value the call makes (`self.bump(self.f.xs.len())`), is read before the call and is not this code; written after the `mut` argument, `use_rule(c, c.rules[0])`, a place is read under the loan and is, read through a view of `c` (`let r = c.rules`, then `use_rule(c, r[0])`) as well. A walk is read step by step by whoever it is handed to, so one that reads the value is this code however it is handed over (`w[0].extend(w[1].iter())`), as is a change while a walk bound to a name is still to be used; the help names a copy, `w[1].clone()`, or ending the walk with `.cloned().collect()`. So is a cut handed to `extend`, which copies its items while the list grows (`w.extend(w[0..<1])`, `w[0].extend(w[1][0..<1])`); the help names its copy, `w[0..<1].clone()`. The same code refuses moving that data into a field, an element or a variant's value that must hold text of its own, because the program changes it in place or hands it to a callee that keeps it, in any function, reported at the move ([ADR-views-v5](adr/adr-views-v5.md) D9): a label says *`Cursor.input` must hold text of its own* and a second marks the place that makes it so (*`c.input.push_str(..)` in `advance` changes it in place*), and the help names handing over a copy (`Cursor { input: text.clone(), .. }`) and building the value first and taking the view from its field. Where no view of the moved text is still used, the move is not this code (`NK1106`, `NK2105` keep their cases). The message speaks of data, never of how long anything lives: the headline names the variable and the view, a label marks the call that made the view and the later use, a note names the callee's way out that may hand back that argument, and the help names the two ways out, using the view before the change and taking a copy of it with `.clone()` before the change. Assigning the variable a new value, leaving its scope, moving it into another variable or into a struct, variant's value, tuple or list the function builds, or passing it to a parameter lowered as a view is not a change in place and is not reported: the old buffer moves into the anchor of what holds the view, and a variable or place it moved into is held to the same rule. A new value for a `mut` parameter is a change, since the parameter is the caller's variable, and is reported. A write through a `raw::PointerMut[T]` into a place is such a change in place (15.1). |
| `NK2306` | a raw pointer into a place used after the place was moved or changed other than through it, or after the place ended (15.1, [ADR-pointers-v1](adr/adr-pointers-v1.md) D4): a move the program wrote or one the compiler inserted, a buffer moved into the anchor of what holds its views; the headline names the place and the pointer, a label marks the line that took the pointer, a second the line that moved or changed the place, and for an inserted move a note names the view that made it necessary; the help names taking the pointer again after the move. |
| `NK2307` | a raw pointer into a place that would outlive the place's scope: returned, kept, given to a task, handed to an `extern` declaration's `raw::Pointer` parameter or converted to an integer (15.1, [ADR-pointers-v1](adr/adr-pointers-v1.md) D6); the message names the place and where the pointer would outlive it, and the help names `raw::alloc` for memory that must outlive it. |
| `NK2308` | a view of a stream buffer kept in a place that grows across turns of the loop that reads the stream: a list or a map of views (`push`, `insert` and the other methods that keep what they are given), an element of one, a `mut` parameter of the caller, a task, a channel whose receiver is the task that sends on it or waits for the stream it is fed from ([ADR-stream-buffers-v1](adr/adr-stream-buffers-v1.md) D2); a name or a field of one declared outside the loop is counted instead, and `--tethers` names, per loop, the places counted and the pool's size, their number and two more (D3); the message names the place that grows, and the help names the three ways out: copy what is kept (`.clone()`), keep only what is needed and process the rest in the body, or hand the items to a task over a bounded channel. |
| `NK2309` | a label that views the input (text, or a value that holds a view of it), bound before the repeated rule of a `@stream` entry and handed to it, where the entry is walked over input read in blocks (an `io::Stream`, a `net::Stream`): the label is kept from one block to the next, after the block it views is gone (#3321); over text whole in memory it is handed on as it is; the message names the label, the repeated rule and the entry, and the help names the way out: copy the text the label keeps with `.clone()` where its rule builds it, or declare an owned type for it. |
| `NK2310` | (**warning**) a copy of a run that no program could tell from the original: `t[a..<b].clone()`, a loop that pushes `t[i]` for each `i` of a range into a list that starts empty, or a call of a function whose result is such a copy of a parameter, where neither the copy nor the original changes while both live and the copy does not outlive the original; the compiler reads the original in place, and the help names the view `t[a..<b]` and a parameter declared `Array[T]` ([ADR-views-v5](adr/adr-views-v5.md) D35). The same `NK2305` refuses a view of memory a handle owns (`of h`) used after a call that takes `h` `mut`, or after `h`'s release; the message names that call (15.1, [ADR-c-boundary-v2](adr/adr-c-boundary-v2.md) D19). |

**`NK24xx`: Contract changes.**

| Code | Meaning |
| :--- | :--- |
| `NK2401` | a borrow contract change broke a caller, narrated from the ledger diff (13.5). |
| `NK2402` | (**warning**) an error that **newly reaches a `catch`** with `else`, or one that does not match on `error`, narrated from the same diff: such a handler takes everything that reaches it, so nothing is refused (a `match` that named every type is `NK1151`). The warning is at the call rather than at the `catch`, once, and the committed ledger diff is the acknowledgement. Reserved: the same over a boolean. |
| `NK2403` | (**warning**) a parameter whose `keeps` changed since the committed ledger, on a type whose teardown does something (`Drop` or `Cleanup`, on it or on a field): the call that hands it a name is told where that name's cleanup runs now, once. **A backend error at a boundary** — *is not a future*, a `?` on a value that is not a `Result`, a `Result` where none was expected — is reported as *the ledger of `X` does not match its sources*, or *the description of `X` does not match the crate*, with the backend's words as a note (ADR-100 D6). |
| `NK2404` | (**warning**) a `pub` function whose `throws` set gained a type since the committed ledger, at the statement that brings it in, with the calls that lead there: callers whose `catch` names every type stop building; committing the ledger acknowledges it ([ADR-357](adr/adr-357.md) D4). |

**`NK25xx`: Portability.**

The `Send` rules that parallel code needs, decided the same way at every number of workers, and asked of a value **and a destination**, so the two codes below may answer differently: a lock goes into a task of the program's own and not into code nothing describes.

| Code | Meaning |
| :--- | :--- |
| `NK2501` | a value that may not cross a thread is used by a task (Part II, 11.2): an **error**. |
| `NK2502` | a value that may not cross a thread is handed to a call this compiler cannot see the end of: an error. Worked through in C.5. |
| `NK2503` | a call into foreign code from which a **lock** is reachable through its arguments, transitively and through the fields of a struct. A call that can reach no lock is allowed without a word, and the way out of one that can is keeping the lock out of its reach (15.2). Worked through in C.6. |
| `NK2504` | a call, or a written type, reaching into a **Rust crate no ledger describes**. Once per crate, and only where the manifest declared the crate with `type = "rust"` (C.4). |
| `NK2505` | a described crate whose **sources have moved** since the description was reviewed: the description is reviewed again, not derived again. Once per crate, and only where a recorded hash disagrees; a crate declared by version, and a description that recorded no hash, answer *nothing moved*. |
| `NK2506` | a list or text handed to a Rust function that **owns** it (`Vec<T>`, `String`), which the compiler cannot follow back to where it was built in the package: a `pub` function's parameter, a value read out of a shared value. The help names the `.clone()` to write; a copy is never inserted (15.2, [ADR-327](adr/adr-327.md) D8). |
| `NK2507` | a **Rust module and a Nikaia module of the same package with the same name**: a `use` whose prefix is a module the package's `[rust-library] root` declares. The help names both, and renaming either ends it (15.2, [ADR-rust-boundary-1](adr/adr-rust-boundary-1.md) D28). |
| `NK2508` | an entry of `contracts/crate.contracts` saying **`pub = true`**: the package's own Rust stays the package's. Once per entry, at its line in `contracts/crate.contracts`, whether anything calls it or not (15.2, ADR-rust-boundary-1 D26). |
| `NK2509` | a list in a C library's place (`released by`) that reaches where the compiler cannot follow it: a parameter a `pub` function keeps, a value read out of a shared value, a container whose elements come from several places. The help names the `.clone()` to write; a copy is never inserted (15.1, [ADR-c-boundary-v2](adr/adr-c-boundary-v2.md) D17). |
| `NK2510` | a growing operation (`push`, `insert`, `reserve`, `extend`) on a list in a C library's place whose declaration says no `grown by`; the help names the `.clone()` to write (15.1, D18). |

**`NK26xx`: Failure declaration, resource cleanup & crash path.**

| Code | Meaning |
| :--- | :--- |
| `NK2601` | an `impl Cleanup` that is not the one method `fn cleanup(mut self)`: another method, another shape, or a `drop`, which the message points at its own `impl Drop` (Part I, 6.4). |
| `NK2602` | is retired: a value with a pausable cleanup dying where nothing may pause is the pause rules' own case — `NK2202` in a door, `NK2209` in a `fold` lambda, `NK2206` in a lambda handed to a `sync` function type — named as *the cleanup of `f`* ([ADR-297](adr/adr-297.md) D3). |
| `NK2603` | is **retired** and not reused: an expired `cleanup-deadline` is exit status 70 with the message on the panic path (Appendix A, [ADR-297](adr/adr-297.md) D7-D8). |
| `NK2604` | only the application may set the panic hook, and the hook must be `sync` (Part I, 7.2). |
| `NK2605` | a **written** call that can fail, in a function that does not declare `throws` (Part I, 7.1): answered from the ledger (13.5), so it says which contract it read. The cleanup the compiler writes where a value dies is a call too, and a failing one is `NK2605`'s, named as *the cleanup of `f`* (Part I, 6.4). The same rule as `NK2701`. The same code refuses a `comptime`, or a computed default, whose value can fail: it runs while the program is built, so its failure is handled in the value (Part II, 10.2). |
| `NK2606` | a lambda that can **fail**, handed to a parameter whose function type does not say `throws`: `NK2605`'s shape one level over, reported alone, without `NK2605` beside it. Where the type does say `throws`, the failure travels to the caller and `NK2605` applies. |
| `NK2607` | is **retired** and not reused: `process::exit` throws a fatal error, which ends a task like any error ([ADR-345](adr/adr-345.md) D5). |

**`NK27xx`: Implicit calls and sequences.**

| Code | Meaning |
| :--- | :--- |
| `NK2701` | a loop whose step can fail, in a function that does not declare `throws`. The same rule as a cleanup's `NK2605`: where the language performs a call nobody wrote, a failure of it fails the enclosing function. |
| `NK2702` | a sequence used after something took it — a walk, a `let`, an argument, or a loop or lambda that takes it again on its next turn. |
| `NK2703` | a sequence asked for what it is not: walked from the back where it has no back end, or its length asked where it is not known. |
| `NK2704` | a `Some(…)` pattern over a `T?`, and `NK2705` a `None` pattern over a `T?`: a `T?` has no constructors, its value is the `T` itself and its nothing is `null` (`Some(x) =>` is `x =>`, `None =>` is `null =>`, [ADR-patterns-v1](adr/adr-patterns-v1.md) D41); a type of the program's own with a variant of that name keeps it. |
| `NK2706` | a `continue` in an arm of a loop's `catch` for an error after which the sequence has ended, one the `impl` does not name in `resumes`: no next element is there to read ([ADR-loop-failure-v2](adr/adr-loop-failure-v2.md) D8). |
| `NK2707` | a loop's `catch` without arms over a step that can throw an error that resumes and one that does not: whether the loop goes on is unsaid, so each kind gets an arm (D8). |
| `NK2710` | a function with a precondition that a caller outside Nikaia reaches, a `pub extern fn`: that caller cannot be shown the precondition, so the function checks the condition and hands the failure back in its result. |
| `NK2711` | a function with a precondition taken as a value: a call through the value is not one the compiler sees; a lambda that calls it is ([ADR-contracts-v1](adr/adr-contracts-v1.md) D16, #3254). |
| `NK2720` | tasks that can wait on each other in a circle: at each wait point (`recv`, `for` over a receiver, `send`, `join`, the end of a group, `answer.wait()`, the use of an `async e` value) the ends the task still holds owe data, room, a reply or a task's end, and the edges from what is owed to what is waited on close a cycle (Part II 12.5, [ADR-wait-order-v1](adr/adr-wait-order-v1.md) D1, D2); the message names each wait and the end held across it, a label marks each wait, and the help names the ways out that apply (D8). |
| `NK2721` | a channel whose value type holds a `Sender`, a `Receiver` or a join handle, itself or in a part, refused at the `bounded` call: an end reaches a task at its start, as a capture, an argument or a field, and one that came through a channel would leave the task that received it owing a wait point it cannot know; the filling end `channel::Reply` may travel ([ADR-wait-order-v1](adr/adr-wait-order-v1.md) D7). |
| `NK2722` | an `async(race)` none of whose arms keeps the waits free of a cycle; a label marks each arm's wait (D6). |
| `NK2730` | a stream of a `process::Command` sent into itself, `.stdout(process::Stream::IntoStdout)` or `.stderr(process::Stream::IntoStderr)`: it would go nowhere ([ADR-process-command-v1](adr/adr-process-command-v1.md) D2). |
| `NK2731` | a `spawn` of a command whose chain sets a deadline with `within`: a spawned child is ended with `kill` (D3). |
| `NK2732` | a call of `process::run` or `process::spawn`, the two functions `process::command` replaced; the help writes the edit to the chain (D6). A command the program computes is refused by its ending when it runs. |
| `NK2735` | a grammar's **output** out of place ([ADR-grammar-syntax-v1](adr/adr-grammar-syntax-v1.md) D23): an `append` that an entry, or the rule of a `par_fold`, reaches without an `output(p)` around it, said at the `append` with the rules on the way; `append` or `output(p)` with a wrong number of arguments; `output(p)` in a grammar without the line `output Row`. Until the parsers keep an output, also the line itself. |
| `NK2736` | an **entry in a description of Rust** (`contracts/*.contracts`, `[package] described`) whose result can look into what the call was given, and that does not say into what; `returns = "from NAME"` says it, and `returns = []` says that it looks into nothing. Once per entry, at its line, in the package the build is of ([ADR-body-steps-v1](adr/adr-body-steps-v1.md) D4). |
| `NK2737` | a `match` arm over `error` that names a type with parameters without its arguments, `Mode::Back(_)`, where the set is open because code handed in decides what arrives: nothing says which `Mode` it takes. The help writes the pattern with its brackets, with the function's own parameter where only one fits, `Mode[E]::Back(_)` ([ADR-generic-enums-v1](adr/adr-generic-enums-v1.md) D9; Part I, 7.1). |
| `NK2738` | an impl of a trait method that says `once` before a code parameter, whose body runs that parameter more than once, in a loop, or keeps it: the parameter, and the second call, the loop or the keeping ([ADR-lambdas-v2](adr/adr-lambdas-v2.md) D6; Part I, 5.4 D). |
| `NK2739` | `once` where it says nothing: before a parameter of a function with a body or of foreign code, before a parameter that takes no function, or beside `keep` ([ADR-lambdas-v2](adr/adr-lambdas-v2.md) D6; Part I, 5.4 D). |
| `NK2740` | a **bug in the compiler**, not in the program: the checker of who owns what refuses what the compiler worked out for a function, before Rust is called. The message names the function and the row of its table, and asks for a report ([ADR-body-steps-v1](adr/adr-body-steps-v1.md) D8). |
| `NK2741` | a **bug in the compiler**, not in the program: a row of a function's table has no form in Rust for its cells, so no Rust is written for that function. The message names the function and the row, and asks for a report ([ADR-body-steps-v1](adr/adr-body-steps-v1.md) D4, D9). |

Every NK code the compiler emits has a reproduction test and a worked example in the relevant chapter.

A code specified ahead of its check has no reproduction test.

`NK2605` is reported for a call whose callee a ledger describes: a function in this program, one in another module of it, or one of `std`'s, by name or as a method on a receiver whose type is known. A call nothing describes is silence rather than approval, which is C.4's property for every check here.

### C.4. What a Type Error Looks Like

Two of the `NK1xxx` family, on a file that says `io::read_to_string("input.txt")` and pushes a parameter declared `ref String` into a list of text of its own ([ADR-text-representation-v2](adr/adr-text-representation-v2.md) D25; a published field or result both kinds flow into is no longer refused, D22):

```text
error[NK1102]: `Vec::push` expects `value` to be a `String` of its own here, but you're passing a view of a `String`.
  --> app.nika:6:18
   |
 6 |     s.names.push(city)
   |                  ^^^^
   |
   = note: `city` is declared `ref String`, so the text belongs to the caller, who still has it.
   = note: `Vec::push` keeps its `value` after the call returns, so it needs text of its own.
   = note: Nikaia never copies text behind your back: a copy costs as much as the text is long, so it's written where it happens.
   = help: Declare `city: String` so the caller hands its text over, or write `city.clone()` to copy it here.
error[NK1101]: `io::read_to_string` takes 0 arguments, but you passed 1.
   --> app.nika:10:5
    |
 10 |     let text = io::read_to_string("input.txt")
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: It's declared as `io::read_to_string() -> String`.
    = help: Call it without arguments: `io::read_to_string()`.
```

**The note is the contract**, quoted from the ledger: the compiler shows the caller what the callee promised. **The underline is on the statement**, not the expression: this checker and `NK2202` report at statement granularity, and a message that knows the word it is about underlines that word. **Where the compiler could have written the fix and did not, it says why**: the text refusal names whose text it is, what keeps it, and what a copy made on its own would cost, and leads with the answer that copies nothing. **The help is paste-ready**, as C.2 requires: `.clone()` for text, `as i64` between numbers, and the nearest existing field when a name is close to one that exists.

**A type is known, or the expression is refused.** An expression whose type the compiler cannot tell is `NK1245`. Not asked of what its uses type later: a number literal, a number nothing typed (Part I 2.4), an integer `comptime` without a type. Not asked of an operator, a branch, a block or a jump, which are unknown only because a part of them is, and not again where a part inside was refused: one cause, one refusal. An `if` or a `match` whose arms all have a type and disagree is asked, and the message names the arms' types; where the value goes into a position with a type, each arm is a value written there instead (`NK1102`, `NK1103`, `NK1104`, `NK1106`). Where the file holds another error, `NK1245` is not said: a value another refusal left without a type is that refusal's. A value whose type differs per unrolling, `field.of(value)` over `T::fields`, is asked where it is unrolled. A name is asked where it is bound (its `let`, its loop, the place its lambda stands), not where it is read, and neither is a member of one bound without a type. What a number nothing typed passes through is as open as the number: a generic call or a member that hands it back (`hand(7)`, `Holder { value: 21 }.value`, a task's `join()`, an element of a list nothing typed), and `x ?? 0` or `x ?? return` over a `T?` whose `T` nothing typed. `asset("…")` is what its `comptime` declares. What a DSL driver hands back (`...args: Self::dsl`) and its members are a type of each call site's own, asked where it is lowered. A call through a package whose ledger the build does not read (a dependency's own dependency, or a crate nothing describes) is asked by the build that reads it, and a `dsl` block for a language no grammar is, or an entry a grammar does not have, is refused where it is lowered, in words that name what is missing.

**What is not known is not written** ([ADR-005](adr/adr-005.md) D7, #1322). Where a value whose type the compiler does not know goes into a place whose form depends on that type, the compiler refuses it with `NK1342` and does not write a form that leaves the choice to the language below. Into a `T?`: a number nothing typed goes into a number's `T?` as that number (Part I 2.4); any other value is `NK1342`, *the compiler can't tell what type `x` is, so it can't put it into a `String?`*. As the left side of a `??` whose `T` nothing typed: a fallback that is a number or a jump is asked as above; any other is `NK1342`. As the key of a map whose key type nothing pinned: a key written is handed over, a view goes in as it is, a number is lent; text of its own, or a value of any other type, is `NK1342`, and the help writes the map's type down where it is made. A `null` a `let` binds that no use gives a type is `NK1342` at the `let` ([ADR-278](adr/adr-278.md) D4). A value that leaves no value at any end (every arm jumps) is not asked. Where the file holds another error, or an `NK1245`, `NK1342` is not said.

**A member is written down, or it does not exist.** Where the type of a receiver or the head of a path is known, what can be called on it is what the program declares, what `std`'s ledger lists, what a crate's description holds and what an `extern` block declares. A method, an associated function, a module's function or a field none of them holds is refused with `NK1171`, also where the backend has one by that name:

```text
error[NK1171]: `String` has no function `from`.
  --> app.nika:2:13
   |
 2 |     let t = String::from("x")
   |             ^^^^^^^^^^^^
   |
   = help: A text literal is already a `String`: write `"x"`, or `"x".clone()` for text of its own.
```

**A hole is code, and is checked like code.** The expression inside `f"total is {stock::total(items)}"`,
and inside a `dsl html` template's `{…}`, goes through the same path as a statement, so
`NK1101` and the rest say the same thing about it that they would say about the same expression
written on a line of its own. The `sync` analysis reads holes too, in both directions: a pausing
call inside one costs an inferred `sync` and contradicts an asserted one. A hole whose text does
not parse is a parse error in an `f"…"` ([ADR-309](adr/adr-309.md) D8) and is reported by the emitter in a template, and the checker raises no second error for it.

### C.5. What a Crossing Refused Looks Like

The `NK25xx` codes cover the places a value the program wrote reaches another thread. One question decides them, **may a value of this type go to this destination?**, asked of the value's type and of where it is going. Each destination's answer does not depend on which build this is.

The codes do not share one verdict. Into a task of the program's own a lock may go. Into code nothing written down describes it may not. `NK2501` therefore refuses nothing a Nikaia program can write, and `NK2502` refuses the shared value — a `Shared[T]`, whose count is chosen per value and so has no one shape a foreign signature could name, and a described type that says `crosses = false`. **A lock is the third, and it has a code of its own**: the refusal there is about the call and not the value, so it is `NK2503` and C.6 (15.2). One walk answers all three, and the reason it returns picks the code: a `Shared[T]` handed to an undescribed call gets `NK2502`, and a `SharedMut[T]` or a `Locked[T]` gets `NK2503`. No type a program can write reaches `NK2501`'s shape: the `Held` below is a type nothing describes.

A task runs somewhere else, so everything it uses goes with it:

```text
error[NK2501]: This task uses `counts`, which can't be passed to a task.
  --> app.nika:7:5
   |
 7 |     async(detached) fn { total(counts) }
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: A task runs on its own thread, so everything it uses has to be able to move between threads.
   = note: `Held[i64]` is described as a value that can't move to another thread.
   = note: This is checked even when the program runs on one thread, so code stays correct when `user-pool` is raised.
   = help: Keep it here, and pass the call only what it needs from it.
```

A lock goes into a task of the program's own, and everything else a program can write goes with it. The shape above is what a type that answers *may not* gets.

A call whose body the compiler cannot see may start a thread of its own (15.2):

```text
error[NK2502]: `counter` can't move to another thread, and `hyper_shim::across_a_thread` might move it.
   --> app.nika:14:5
    |
 14 |     let crossed = hyper_shim::across_a_thread(counter)
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: The compiler knows nothing about `hyper_shim::across_a_thread`, so it has to assume it might start a thread of its own.
    = note: `Shared[i64]` is shared, and how a shared value is counted is decided per value, so code outside Nikaia can't be written to handle it.
    = note: This is checked even when the program runs on one thread, so code stays correct when `user-pool` is raised.
    = help: Pass what the shared value holds, a view or a copy, instead of the shared value itself.
```

**The way out is one line.** The caller passes what is inside — a view of it or a copy — so the foreign function sees an ordinary value (Part I 6.2). The same shape is the way out of `NK2503` (C.6). The message states that the refusal is deliberate.

The pair follows four rules.

**The rule is structural and transitive.** A `struct` with one field that may not cross may not cross, and the note names the field that decided it rather than the struct. The fields come from the ledger (13.5), so the rule reaches a type declared in another file.

**Three answers.** A type may cross, may not, or **nothing written down says**. The third is not permission and not a refusal (C.4). An undecided crossing is handed on: `rustc` still type-checks the emitted crate, and the trait-bound error it raises is reported against the `.nika` line by the translation C.1 requires. A library may settle one of its own types with a line in its ledger. The same third answer governs whether a call into foreign code can reach a lock (15.2): an undecided type is not a type with no lock in it, and a call is allowed silently only when its arguments reach nothing.

**One verdict per destination, one severity.** Both codes are errors at every number of workers: a program built once may run at any `user-pool`, and a foreign runtime's threads run whatever it says. *Note (2026-12-01): `NK2501` was a lint under the build option `user_parallelism = no`, which [ADR-threads-v3](adr/adr-threads-v3.md) removes.*

**The crossing the compiler chooses for itself gets no diagnostic.** A child task that never pauses runs on the pool, so what it hands back crosses a thread. Where that cannot be shown, the task runs on its group's thread instead, and `--overlaps` lists it. That task is the program's own code, the same destination a free task is: a result that holds a lock still runs beside its window.

### C.6. What a Refused Lock Looks Like

Five refusals come with the rule that a lock may not be taken while a lock is
held, with the doors shared mutable state is reached through, and with a foreign
call that could reach a lock. Each names a way out, as C.2 requires, and each
way out is one line of code. The shapes below are what the codes print (C.3).

A lock taken inside a lock, which is what `access_all` exists for (Part II, 12.3):

```text
error[NK2203]: `update` takes a lock, but you're already holding one here.
  --> main.nika:9:19
   |
 9 |         account_b.update fn(mut to) { to.balance += 100 }
   |                   ^^^^^^ takes a second lock
   |
   = note: This block runs while a lock is held, so taking a second lock inside it can deadlock.
   = help: Take both locks at once with `access_all(a, b) fn(x, y) { … }`, or compute the value before the block and pass it in.
```

A chain reads the same, with one note more: it names the call, and the function
inside it that takes the lock. An `async` form opened inside the block is the
same refusal: the block waits for its tasks, so a task waiting for the held lock
waits for the block that is waiting for it.

The two that come with the doors:

```text
error[NK2204]: You can't assign to `kasse` directly: it holds shared mutable state.
  --> main.nika:4:5
   |
 4 |     kasse = 42
   |     ^^^^^^^^^^
   |
   = note: Changing shared state goes through a method that takes the lock.
   = help: Write `kasse.set(42)`.
```

```text
error[NK2205]: This `set` into `kasse` stores a value that was read from a lock earlier.
  --> main.nika:6:5
   |
 6 |     kasse.set(kasse.get() + 100)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: A value read from a lock is out of date as soon as the lock is released: anything can change between the read and the store.
   = note: This is found wherever the value was read: on the line above, in another function, or in another request.
   = help: Write `kasse.update fn(mut v) { … }`, which reads and changes the value while holding the lock; a value from another lock goes in with `update_all(other, kasse) fn(mut x, mut v) { … }`, which holds both.
```

The second one reads the stamp a value carries out of a lock: the inline `get`
is its smallest case, and the same pair spread over two lines, two functions or
two requests is the same refusal, with the note naming where the value was seen.

The lowering of a door, written as a door. `set_after` is a function in the
language below; written directly it would take the program's two arguments,
drop the failure nobody declared, and leave the backend to report against a
generated file (C.1):

```text
error[NK2208]: `kasse` has no `set_after`. Write `set(…; after: …)` instead.
  --> main.nika:5:5
   |
 5 |     kasse.set_after(stand + 1, stand)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `set` with `after:` compares and stores while holding the lock once.
   = note: Written like this, a failure would be silently dropped.
   = help: Write `kasse.set(neu; after: seen)`, where `seen` is the value you read from the lock.
```

The foreign call, judged by what its arguments can reach (15.2):

```text
error[NK2503]: `hyper_shim::render` could reach a lock through `state`.
   --> main.nika:12:5
    |
 12 |     hyper_shim::render(state)
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: The compiler knows nothing about `hyper_shim::render`, so it can't see what it does with what you pass it.
    = note: `state.counts` is a `SharedMut[i64]`, and code that might keep a lock could deadlock.
    = note: This is checked even when the program runs on one thread, so code stays correct when `user-pool` is raised.
    = help: Pass it a copy of what it needs instead of the container:
           hyper_shim::render(state.counts.get())
```

The note names the **field** that decided it rather than the struct, as
`NK2501`'s does: the fields come from the ledger (13.5), so the rule reaches a
type declared in another file. A call whose arguments can reach no lock gets no
diagnostic and no note. It is allowed silently, which is not the same as a call
whose contents nobody wrote down (C.5).

The walk is `NK2502`'s, asked once per argument. The way out prints the path it
found — the argument's own name with the field that decided it behind it — where
the argument is a name or a chain of fields, and states the general form
otherwise.
