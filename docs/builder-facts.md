# Builder facts

Fixed facts a builder would otherwise look up itself. `scripts/agent.nika`
puts *Core* into every builder's prompt, and after it the sections the brief
names (`Facts: Probes, Grammar`; a `##` heading brings its `###` sections
along), taken from `docs/builder-facts-lookup.md`; a brief without that line
gets the sections whose `Paths:` line matches its text, at most three (#2002).
*Core* holds only what every run needs, at most 120 lines: a trap of one topic
goes into its section of the lookup. That file is not read
whole: `nikaia run scripts/syntax.nika -- KEYWORD` prints its lines on a topic
together with the specification section and an example test.

## Core

### Where things live

| What | Where |
| :--- | :--- |
| Checker | `crates/nikaia-compiler/src/check_*.nika`; the host's part in `crates/nikaia/src/check.nika` |
| Emitter | `crates/nikaia-compiler/src/emit_*.nika`; the Rust left in `crates/nikaia/src/emit/mod.rs`, `emit/host.rs` |
| `std` methods by receiver | `std_receivers` in `crates/nikaia-compiler/src/check_core_method.nika` |
| Compiler's Nikaia (its own crate, #3660) | `crates/nikaia-compiler/src/*.nika`, reached from Rust as `nikaia_compiler::<file>::…` |
| Generated Rust of a compiler file | `crates/nikaia-compiler/src/lowered/<file>.rs`, index `crates/nikaia-compiler/src/lowered.rs` (never edit, `lower-std` writes them) |
| Program tests (new tests) | `tests/compiler/tests/NAME.nika` + `.stdout` / `.stderr` |
| Rust tests by NK code | `grep -rln NK1234 crates/nikaia/tests/it/` |
| Specification | `docs/specification/10-nikaia-light.md`, `20-nikaia-advance.md`, `30-nikaia-tooling.md` (code table) |
| A name, Rust or Nikaia | `nikaia run scripts/where.nika -- NAME...`: definitions with file:line and the files that call them; for an `NKnnnn` the tests and the spec row (a field is not found: grep it); `-- --outline FILE` lists each item of a file with its line range |
| A snippet through the built compiler | `nikaia run scripts/probe.nika -- 'let x = 1\nprintln(x)'` (`--check`, `--file F.nika`): runs it with `target/fast/nikaia`, prints at most 60 lines and `exit N`; a probe for a report is the snippet and these lines. A first `note: target/fast/nikaia is older than ...` line means the binary may predate HEAD: build it before reading a refusal as a defect (#1866) |
| How a form is written | `nikaia run scripts/syntax.nika -- KEYWORD`: the specification section, an example test and the facts lines on it (e.g. `slice`, `view`, `throws`) |

### Every run

* **Check the binary against HEAD before the first `nikaia test` or probe**: `git log --oneline --since=@$(stat -c %Y target/fast/nikaia) -- crates/` lists the compiler commits `target/fast/nikaia` predates; any line means build it first (`cargo build --profile fast -p nikaia`). A stale binary shows as a refusal in code you did not touch, often the `tests/compiler` library refusing a test before it runs. (#1893)
* **`$NIKAIA_OLD` is HEAD's before binary** (the driver's `target/bins/<sha>/nikaia`, named `nikaia` for the script tests, #1868): the binary for the fails-before run and long test runs, since another agent may rebuild `target/fast/nikaia` mid-run; never copy it, nor give probes and tests a `NIKAIA_CACHE_DIR` under `$S` (the shared cache is `target/nikaia-project-tests`). (issue-1483, #2459)
* **A touched test that fails on `$NIKAIA_OLD` too is red on `develop`, not yours**: one run there settles it; `git fetch origin develop && git log --oneline HEAD..origin/develop -- tests/compiler/tests/NAME.*` shows whether a re-record landed. Say so at the end and go on. (#1902)
* **Long runs go in the background** (`run_in_background`, `timeout: 3600000`), and you wait for the wake-up, never a `sleep` or `pgrep` loop; `&` on one command, never on a chain. **One `lower-std` or build at a time**: two `lower-std` runs write the same lowered files and one silently undoes the other. A cycle costs 10-15 minutes: find every change it needs with probes on the old binary first. (issue-1711)
* **Probes live in the scratchpad**, outside any project: `nikaia check FILE` inside `tests/compiler/tests/` reads the sibling files. A probe or test whose `main` prints needs `fn main() throws` (ADR-392), or it stops at NK2605.
* **The checkout is shared.** A file another agent has modified: stage only your hunks (`git diff FILE > $S/p.diff`, delete theirs, `git apply --cached`, check `git diff --cached FILE`; `git add -p` is refused) and name it to `commit.nika` as `--partial FILE` (#1704). Never touch others' `UU` files. An edit of yours gone mid-cycle is in the driver's merge (`.git/MERGE_HEAD` exists): never type it again, wait for the merge to end (section *Shared checkout* of the lookup). Never `git reset` (unstage your own file with `git restore --staged FILE`), `git stash`, `git checkout .`.
* **`commit.nika` commits only the files you name, through a private index**: another agent's staged file stays staged and is named `left staged, not committed:`; a `git mv` is committed by listing both paths. A defect fix and a step in one file are two commits (the lookup's *Shared checkout*). (#1792)
* **A new Nikaia warning is red** (owner, 2026-12-20): `scripts/warnings.nika` counts the warnings of the trees your `.nika` files belong to against `docs/warnings.baseline`, in pre-push (`warnings`) and the driver's short checks, and names each warning above its file and code. Fix it; never add it to the census. Fewer is green: `nikaia run scripts/warnings.nika -- --update PATHS` lowers the census, commit it with the change. (#4361)
* **`pre-push.nika` checks only what is staged**: run it with your files staged. A stale badge prints `badges stale (the driver's)` and fails nothing, and `version` checks the version lines without the badges (`bump.py check --no-badges`): the badges are the driver's, never regenerate or commit them. (issue-1290, issue-1352, #2414)
* **A change that removes, suppresses, reroutes or rewords compiler output runs `pre-push.nika`'s `expectations` step** (with the compiler built from it; `nikaia run scripts/pre-push.nika -- --only expectations` alone): staged compiler sources run every `tests/compiler` test with a `.stderr` or `.stops`, and each expectation it turns red is fixed in the same commit. The diff need not name the output: 1ac00d832 only guarded `host.eprint(notes)`, and four expectations went red on CI. (#3590)
* Some `crates/nikaia-compiler/src/*.nika` are not in `nikaia fmt` form at HEAD, so formatting one you touch adds hunks of indentation only: review with `git diff -w`. (issue-4711)
* Run `nikaia run scripts/warnings.nika -- PATHS` on the `.nika` files you changed before the first `lower-std`: a new warning found by pre-push costs a second build cycle. (issue-4711)
* `cargo fmt -- FILE` fails here; run `cargo fmt --all` at the repository root (plain `cargo fmt` skips `crates/unsafe/*`, which pre-push checks) or `rustfmt --edition 2024 FILE`. **`nikaia fmt` every `crates/nikaia-compiler/src/*.nika` you change** before committing it: since 2026-12-04 they are in `fmt`'s style (one tab per level, lines broken at 100 columns), except that 116 files still hold the pre-#2976 shape of a broken `if`/`while` head (its body two levels in); until the reformat issue for them (#4100) lands, commit only your own hunks (as under *The checkout is shared*) and leave the rest of fmt's diff out; `lower-std` afterwards changes at most the numbers of generated names (`__keep_N`). A diff of a whole file means it was not formatted before: commit that format alone, apart from your change.
* **Another agent's uncommitted `crates/nikaia-std/src/*.rs` that rustc refuses breaks every `nikaia run`** (NK1343 *Rustc output* on a file you did not touch): `git archive HEAD | tar -x -C $S/head` once, then `NIKAIA_SYSROOT=$S/head/crates target/fast/nikaia run scripts/commit.nika -- "MESSAGE" FILE...` from the checkout; never touch their file. (#1979)
* **A defect in existing Rust moves into Nikaia with its fix** where that code can be converted directly; it is fixed in Rust only where it cannot.
* **Rust a run adds is listed in its report**, for #557 / #125: a platform primitive names ADR-platform-layer-v1 in its commit.
* **Before planning**: `git log -400 --grep='#N'` (unbounded it passes the 120 s tool timeout) shows earlier `Part of #N` commits and the commit messages of earlier runs, which hold causes and paths already dropped; a debrief or report an issue cites may be missing from `docs/briefs/`. Check whether the issue is closed or a duplicate and run its probe on `develop`. (issue-1224, issue-1356, issue-1458)
* **Builders have no GitHub tools, only `gh api` through Bash**: the prompt holds the issues the brief names; one that is missing is read with `gh api repos/Nikaia-Foundation/Nikaia/issues/N --jq .body`, and you say at the end which one it was. `gh issue view`, `gh pr` and every other command that needs GraphQL are refused (403). Name a commit by subject (`git log --grep`), never by hash. `docs/briefs/` is untracked: `Fixes #N` goes on the last code commit. (p9, issue-1453)
* **No new index in the compiler's `.nika` that the prover does not prove**: the short checks' `unproved` step is red on one more unproved site, and that costs the lane a round of two hours. Read with `.get(i)`, `.last()` or `.first()` and `??`, never `xs[xs.len() - 1]`; when your change adds an index, a slice or a division, run `nikaia run scripts/unproved.nika -- --check` in the background before the commit. (issue-4576, issue-4236, issue-4125, issue-4949)
* A brief that needs a new NK code without naming a reserved one is blocked at once; search `docs/lanes.md` and the brief for an NK block before planning. (issue-1318)
* **ADRs live in `docs/specification/adr/`** (there is no `docs/adr/`); search them with the Grep tool, since a `grep -r` from the root runs into `target/`. (issue-1397, issue-1280)
* A report or edit script written through a heredoc runs every backticked word as a command; quote the delimiter (`<<'EOF'`) and expand the paths separately. (issue-1458, issue-1485)
* **Never `cp`, `mv`, `rm` or `install` onto `/dev/null`**: `cp X /dev/null` with the device gone (or as root after an `rm`) leaves a regular file there, which every later `2>/dev/null` appends to and every probe reads as stdin; from 2026-12-12 it fed one rustc's E0554 output to another's probe and turned the outside-data tests red at random. Discard output with a redirect (`>/dev/null`, `2>/dev/null`), empty a file with `: > FILE`. (#3704)
* `/usr/bin/time` does not exist here; time a command with the bash `time` keyword or `date +%s.%N` before and after. (issue-1470)
