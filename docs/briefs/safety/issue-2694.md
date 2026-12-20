---
agent: builder
model: opus
max_turns: 300
budget_usd: 30
effort: medium
---

# Issue #2694

Your work order is issue #2694, inlined below with its comments. There is no
brief written around it: plan your own steps from its *To build* list, build
them in order, commit after each finished step, and end when its *Done when*
holds (or at the limits of `builder.md`, reporting what is left). The
facts in your prompt are *Core* of `docs/builder-facts.md`; more on a topic:
`nikaia run scripts/syntax.nika -- KEYWORD`, a probe: `nikaia run scripts/probe.nika -- SNIPPET`.

Measure the issue against `docs/issues.md` while you work: what it lacked,
what was wrong in it. That answer goes into the report's `Issue:` field.
A finding, a changed plan or a finished item also goes into the issue as a
comment (`gh api repos/Nikaia-Foundation/Nikaia/issues/2694/comments -F body=@file`,
ending with the Claude Code footer), rule I13.

## Rules (CLAUDE.md; shared checkout)
* Read the facts in your prompt first. `develop` in the main checkout; other agents' uncommitted files are not yours: never touch or stage them.
* Commit locally after each step with `target/fast/nikaia run scripts/commit.nika -- REPORT` (it adds exactly the report's `Files:`); the driver pushes.
* Before committing, cheap checks only: `cargo build --profile fast -p nikaia`, `lower-std` and its fixpoint when a `tools/*.nika` changed, `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `nikaia run scripts/pre-push.nika`, the tests the issue names and the ones your change touches.
* Version lines, `CHANGELOG.md`, badges and NK codes are the supervisor's. New tests in Nikaia only: a Rust test file an older issue names is built as a `tests/compiler/tests/` program, no `Deviation:` and no `Issue:` point (I9, #1671).
* A defect you meet on the way to the issue's goal (a compiler or lowering bug in the path) you fix, with a test, as its own commit; so is one off the path but inside the issue's area that fits this run (owner, 2026-11-06), named in `Body:`. `Found:` is only for what lies outside the area, cannot be fixed this run or needs a decision; the driver files it as an issue.
* A form Nikaia, `std` or the toolchain lacks stops the work, unless an ADR or Part I-III refuses it (name it): `Result: blocked`, `Found:` the gap with a probe, `Needs: supervisor decision`.
* Disk: `NIKAIA_CACHE_LIMIT=2G`; at the end delete your own clone's `target/` and `target/release/nikaia-scratch`.
* A cause the issue marks `suspected`, or does not mark (`docs/issues.md` I7), is a hypothesis: run the check that settles it (`nikaia run scripts/where.nika -- NAME`, the probe with a trace, callgrind for a cost) before you build on it (owner, 2026-11-16). Shown false: say so in `Issue:` as `wrong I7: <what the check showed>` (the driver comments it on the issue) and follow the real cause.
* No cause after about 40 turns: stop, `Result: partial` with what you ruled out, the probe, and the suspected file and function.

## Report (at most 15 lines, to exactly `/home/user/Nikaia/docs/briefs/safety/issue-2694.md.report.md`)
Fields: Result, Files, Commit, Body (optional), Fixes, Pushed, Tests, Gate, Deviation, Found, Needs, Changelog, Issue, Owner (a question for the owner), Comment (`#N <text>`, what to say on another issue; the driver posts it, one line each), Friction, Disk freed, and last `Attribution:` with your commit trailer lines below it.
* `Result:`, `Gate:` (`green` or `red <check>`), `Deviation:`, `Found:` and the other fields with nothing to say hold the bare word: `done`, `none`. Anything after it reads as content.
* `Result: done` only when the issue's *Done when* holds; `partial` with the items left otherwise.
* `Deviation:` only for an item of the issue built otherwise than written, or not built. `Found:` only for a defect outside your area, or one this run cannot fix: one defect per `Found:` line, with its probe and the output it gives, only the shapes that fail today, and the suspected file and function or `cause unknown` (#1695); a by-design behaviour is none (#1677). A correct program your own change refuses (a fail-closed check's false refusal) is no `Deviation:` but one `Found:` line per shape, with its probe (#1680). Everything else goes into `Body:`; how you verified goes into `Tests:`.
* `Issue:` by `docs/issues.md`, *How a run judges its issue*: `complete`, or `broke I<n>: ...`, `rules-gap: ...`, `wrong I<n>: ...`, joined with `;`; a point your own commit built gets `(built)` after its kind (`rules-gap (built): ...`), and the driver does not file it. `complete` is the bare word: prose after it (`complete; the earlier runs ...`) is filed as an improvement issue (#1931); history or a note for your own issue goes into `Body:` or `Comment: #N <text>`.
* Final answer, one line: `done <sha>, report <path>` (or `BLOCKED: ...` / `PUSH REJECTED ...`).

## Second run (supervisor, 2026-11-22)

The first run (report `issue-2694.md.run1.report.md`, commits up to 4225dbeec) built items 1-3 and was accepted as partial. This run builds what is left: item 4 (the check under `raw-sinks = "warn"`), the hand-back proof, and item 5 (the 191 sites proved with a literal `"--"` or a `process::is_operand` guard). No `[allow]` and no `trusted:` where a proof is possible (owner: proved safety, not trusted options). Read the run1 report first.

## Supervisor note after run 2 (2026-11-22, 23:50 UTC)

Run 2 stopped at an API 401 with nothing committed. Its uncommitted edits
(12 files, +257/-66) are saved in `docs/briefs/safety/issue-2694.cutoff.patch`
and were removed from the tree: with them in place `scripts/drive.nika` no
longer compiled (NK1343, rustc: `Root: From<String>` not satisfied at
drive.nika:423 `fn drive_escalate(why: String) throws`, `&str` vs `&Root` at
:428, and :510). The raw-sink check the patch emits (`Into::into` around the
argument) converts a value whose type is not the sink's parameter type. Start
from the patch (`git apply`), fix that in the emitter with a test that covers a
`String` passed to a `Root`/`&str` parameter, and check that
`scripts/drive.nika` still compiles (it is built at the driver's start) before committing.

## Supervisor note after run 3 (2026-11-23)

Run 3 built the hand-back proof (`operand_result`, `OutsideProof.operands`) and
the run time check under `raw-sinks = "warn"` (`raw_check_option`, emitted in
`emit_expr.nika`), with the new test
`an_argument_of_process_run_is_checked_where_it_runs`. Reviewed and correct.
Not committed: with it, our own tools stop. `nikaia run scripts/pre-push.nika`
throws "an argument of process::run that the program may read as an option"
at `page_examples` (`["test", "--project", dir]`, `dir` an absolute slot path
from `--in`; D18 item 6 refuses a leading `/`). `nikaia check` counts the
unproved sites in `scripts/`: drive 103, commit 11, agent 10, ledgers 8,
java_binding 6, release 4, cycle 2, slot 2, tokenspeed 2, one each in
analysis_cost, batch, check-spec-blocks, fixed-issues, gate, native_build,
pre-push, status. The whole tree is saved in
`docs/briefs/safety/issue-2694.run3.patch`, the two new test files in
`docs/briefs/safety/issue-2694.run3.new/`; the tree was reverted.

This run, in this order:

1. **Prove our own sites first (item 5), one commit per script or a few
   scripts**, before the run time check is committed. By proof only: a literal
   `"--"` before the element where the program follows POSIX (it proves only
   the `-` part), a `process::is_operand` guard, a path under a `fs::Root::Dir`
   (`Root::path`/`Root::join`, D18 item 4; an absolute path from outside, like
   pre-push's `--in` slot, goes through a root, D14), or the option and value
   in one literal-led element (`f"--project={dir}"`). No `[allow]`, no
   `untrusted-*`, no `trusted:` (owner: proved safety, not trusted options).
   After each script: it still compiles (`nikaia check scripts/X.nika`), and
   `scripts/drive.nika`, `scripts/pre-push.nika`, `scripts/slot.nika` run.
   Count again with `nikaia check` over `scripts/*.nika` and `tools/*.nika`
   until no NK1308 `process::run` site is left.
2. **Then apply `issue-2694.run3.patch`** (and copy the two test files back),
   rebuild, `lower-std`, and check that `nikaia run scripts/pre-push.nika`
   is green and `scripts/drive.nika` compiles with it. Commit it then.
3. **Close the gap the run 3 test shows**: a list the prover cannot see into
   (a `Vec[String]` variable or parameter handed to `process::run`'s `args`)
   gets only a warning, and `each` prints `-rf`. Under `warn` such a list is
   checked element by element at run time, as D7 says for every unproved
   site; under `error` it is refused unless proved. Test it in
   `an_argument_of_process_run_is_checked_where_it_runs`.

`Fixes #2694` only when item 5 and the check are both in.
