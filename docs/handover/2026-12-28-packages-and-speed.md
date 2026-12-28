# Handover, 2026-12-28: landing packages and the speed lane

For the session that goes on in another account. It cannot read this
session's transcript, so what is only known here is written down.
This branch is for reading, not for merging.

## State

* **0.0.1860** (`b0f66d9b7f`) is on `develop`, its suite green. `Stage` was
  still queued when this was written. Look at it first: green moves `main` and
  the website by itself; red leaves `main` on 0.0.1859 (`d90fd7a8a4`).
* **0.0.1861** is not finished and must not land as it is. Saved as
  `queue/28.12-6` (`7d76c3cfcb`, on `b0f66d9b7f`), nine lanes: sat-search,
  recursion-depth, ranges, selfhosting, meta, prover, bugs-3, bugs,
  performance. No check has run on it and the `lower-std` fixed point is not
  shown. **Its commit message is the full handover**: steps left, the 27 issues
  that need a `Fixes` line, merge decisions, findings, scripts
  (`git log -1 7d76c3cfcb`).
* **Fallback for 0.0.1861**: its ancestor `cd3938992`, without bugs, bugs-3 and
  performance; its checks are reported green, except cold lock check, pre-push
  and version, which were not run.
* **sat-search is not cleared, and it is in both.** What was merged is the old
  mark `5214bbe52b`, which its session said not to merge; `queue/sat-search` is
  at `13a9272b73`, unmarked. Clear this first; without clearance build the
  package again without that lane.
* In the script `ver61.sh` of that commit message the pattern reads `Fixes_#`,
  which finds no line; it has to read `Fixes #`. Count 27 lines before the push.
* **copies** is not in 0.0.1861: it solves one thing in `view_changes.nika`
  differently from 0.0.1860 (`fd2948ca3a` against `998eb7b607`). It merges
  `develop` and gets a new mark first.
* Never merge `checked/27.12.priority.namesake`. The old lane `priority`, its
  refs and issues belong to another session.

## What the owner decided

* Packages stay **large**. Red with a clear cause: fix it or take the lane out.
  Red with an unclear cause: halve the package and build again.
* One session collects, builds and checks packages and pushes only
  `queue/<day.month>[-N]`. **One other session alone** pushes `ci/integrator`:
  every push there cancels the run in progress.
* That session stood in for the integrator by the owner's order. A new session
  asks the owner whether the order holds for it.
* No forged check marks. The one of `25.12.priority.test-speed` was a single
  order. Baselines (warnings census, unproved ledger) are raised by the owner only.
* No sleep over 10 seconds. Reports to the owner: German, short, plain, results.

## Open questions to the owner

1. A ticket for `nikaia fix` asking which way is meant where there are several?
2. A ticket for a driver message when an agent runs while the machine is idle
   for minutes?
3. The ownership cases handed back in "Handover of the lane memory-gaps"
   (#6048): one by one, or first a design for one ownership computation per
   function? Advice given: the design first, tried on the open cases; not urgent.

## Lessons from landing 0.0.1845 to 0.0.1860

* **A test round with kept results can hide a red program.** 0.0.1860 was
  reported green and was red on CI in `project_fresh_roots` and
  `an_unchanged_build_starts_no_cargo`; both failed here at once with a fresh
  cache. Why the round missed them was not found out. Run these two in every
  package check with a fresh, absolute `NIKAIA_CACHE_DIR`.
* **Everything `std` includes from outside `crates/` must be a root of the
  build record** (`project_drive.nika`), spelled as Cargo's `.d` file spells
  it. Otherwise no record is written and every unchanged build starts Cargo,
  silently.
* Also run for a package: `cargo test -p nikaia --test it range_spelling`, the
  filters `deny_warnings_contract`, `ran_vars`, `corpus_`, `drive_`, `trmc_`,
  `pre_push`, `check_tree`, and `nikaia check` and `nikaia lower` over all test
  programs. `accepted_sweep` needs the dump of the whole suite, so only CI
  shows it.
* Before the push: `develop` is an ancestor, the `Fixes` lines, the diff of
  `.github` and the baselines, no conflict markers (`<<<<<<<` is legitimate in
  `scripts/drive.nika`, `drive_pull.stdout`, `spec_rows.stdout`), no moved
  winnow-grammar pin.
* The warnings census is not in CI, but every lane's short check that touches a
  `.nika` file reads it. A `develop` above the census blocks all lanes: fix
  the cause in the package.
* After any change to a compiler `.nika`: `lower-std` until nothing changes,
  build, `lower-std` again. A lowered file patched by hand keeps the old digest.
* `nikaia test` rewrites `nikaia.lock` files; put them back before a commit.
* A fix on top of a package that has not landed needs no new version.
* **Flake**: NK2202 "`fs::exists` can pause on `wasm32-unknown`" in an `it`
  shard is "A Rust test that resolves settings for wasm32 turns the tests
  beside it red" (#6087); its fix is meant to land with 0.0.1861.

## Speed work

* "The package check takes 20 minutes to run `nikaia check` on every test
  program" (#5435): open are the ARM counts of the two new perf rows. Remove
  `on callgrind-x86_64`, take the counts from CI's perf job, add
  `count perf-aarch64 …`.
* "A cold lower-std walks a function body again in every round" (#4906): the
  work begun is `4906-wip.patch` beside this file, on `4ba91b2b3b`
  (branch `speed-4906`). Not finished.
* "A cache key that misses an input is found by a check" (#5454): step 2 waits
  until the integration jam is gone.
* #5143 only by agreement with the self-hosting session.
* Ready when last read: #5492, #4957, #4973. Marked `wip`, so look for a holder
  first: #4980, #4956, #5373, #5497. Blocked: #4958, #4959, #5311.

## Findings not filed

Not rechecked on 0.0.1860, and no search for duplicates was made. Probe each on
`develop` first, then file it by `docs/issues.md`.

Language and compiler:

* `if y { s.t } else { Shared(em()) }` is NK1343.
* `(by.get(name) ?? params) != params`, `by: ref BTreeMap[String, Vec[bool]]`: NK1343/NK1103.
* `let t = if a.at < 0 { made } else { shared.types }`, `shared: Shared[Inner]`: NK1343.
* `s.t.clone()` in a `let` arm typed `Vec[i64]` is NK1245, though the help of NK1131 recommends it.
* `Vec[ref String]` with `all.extend(held.notes.iter())` is NK1343 (seen on 0.0.1857).
* In a file that writes `keep`, `return if short { [n] } else { ["c", n] }` is NK2302, while `return [n]` is clean.
* Possibly `let t = v.get(at)` followed by `if t != null` does not narrow.
* `struct Grown[T] { one: T, next: Vec[Grown[Vec[T]]] }` hangs the compiler.
* A path proof returned by a function counts only within its own file.
* The lowering keeps `mut` where `drain()` becomes `into_iter()`.
* The raw-sinks note is printed twice in one warning.

Tools and tests:

* A relative `NIKAIA_CACHE_DIR` fails every program of `nikaia test`; one with `..` or a doubled slash misses the kept runs.
* The harness says "the program does not compile (rustc failed…)" when the compiler itself overflows its stack.
* The drift test passes with a warm cache though it fails cold.
* A shortened `nikaia.proofs` is not filled again.
* Now and then `packages/logic: ledger stale` without a known cause.
* `drive_check_branch` has a race at process start under load.
* Possibly a CI compiler shard can run 50 minutes and more without a time limit.
* Each further program in one project check costs about 157 M instructions.
* Two programs are still headed "Known defect:" though fixed: `a_list_of_elements_read_past_a_jump…` (#4990) and `a_handle_handed_on_while_a_kept_lambda_reads_it_is_duplicated` (#5724).
