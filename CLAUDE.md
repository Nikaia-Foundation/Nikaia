# Working in this repository

The rules every session and agent needs. Only a session that runs a driver
(`scripts/drive.nika`) also reads `docs/supervisor.md`.

## Commits and pushes

* **Start from `develop`**:
  `git fetch origin develop && git checkout -B develop origin/develop`.
* **Nobody pushes `main`, `stage` or `develop`.** An agent commits locally
  and pushes nothing. A session pushes its queue branch `queue/<name>`, also
  where its start instructions name another branch. No force-push.
* **Before each commit**: build, `cargo fmt --all`, the tests the change
  touches, `cargo clippy --all-targets -- -D warnings` and
  `nikaia run scripts/pre-push.nika`. Never the full suite. Small commits,
  often.
* **Not an agent's**: the version lines, `CHANGELOG.md`, the badges, a new
  `NK` code outside the block reserved for it.
* **`Fixes #N` closes the issue**, so only the commit that finishes it says
  so. Otherwise `Part of #N` or `(#N)`; never `fix #N`, `fixed #N` or
  `closes #N`, in prose either.
* **Every open issue has exactly one status label**: `ready`, `decision`,
  `blocked`, `wip` or `note`.
* **winnow-grammar**: work there goes through a pull request the owner
  merges; Nikaia pins it only at a commit on its `main`.

## Written in Nikaia

* **No new Rust.** A feature, a helper tool and a test are `.nika`: a file
  in `crates/nikaia-compiler/src/`, a package, a `tools/*.nika`; a test is a
  program with its `.stdout` / `.stderr` in `tests/compiler/tests/` or a
  package's tests. The `.rs` under `lowered/` is output. No new `#[test]`,
  no Python, no shell.
* **Rust only as a platform primitive** (ADR-platform-layer-v1): one
  platform call with its error mapping, declared in `std.contracts`, with
  no decision in it.
* **Exception**: views-3, async-v6 and grammar rules in traits are built in
  Rust where the code they change is Rust.
* **Something is missing in Nikaia, `std` or the toolchain: stop, do not
  write around it.**
  * An ADR or the specification refuses it: build it the way that record
    says.
  * It is specified and does not work: fix it in the compiler, with a test,
    as its own commit. What does not fit the round is filed as an issue
    (`ready`) with a probe, and the work waits.
  * Anything else: commit nothing, report `Result: blocked`, `Found:` the
    gap with a probe, `Needs: supervisor decision`.
* **An error in another agent's file is escalated**, not touched.
* **The disk is small**: delete a `target/` you no longer use, keep
  `target/nikaia-project-tests`.

## Talking to the owner

* **Only for a decision or an answer**: no unasked status.
* **A question is written out as a decision paper**: where it comes from,
  the alternatives with doing nothing, for and against, a recommendation.
* **An issue is named by its title, then its number**: "Hash for declared
  types (#591)".

## Read when it applies

* A session told to work without a driver: `docs/without-driver.md`.
* Builders: `.claude/agents/builder.md`. The builder facts are not read as
  files: the prompt holds what the run needs, and
  `nikaia run scripts/syntax.nika -- KEYWORD` prints the rest by topic.
* Filing or rewriting an issue: `docs/issues.md`.
* Measuring or quoting a figure: `docs/measuring.md`.
* Writing for the website, `README.md`, `guide/` or the specification:
  `docs/writing-guide.md`.
