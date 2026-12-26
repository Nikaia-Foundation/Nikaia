---
agent: builder
model: opus
max_turns: 200
budget_usd: 30
effort: medium
---

# Issue #4432

Your work order is issue #4432, inlined below with its comments. There is no
brief written around it: plan your own steps from its *To build* list, build
them in order, commit after each finished step, and end when its *Done when*
holds (or at the limits of `builder.md`, reporting what is left). The
facts in your prompt are *Core* of `docs/builder-facts.md`; more on a topic:
`nikaia run scripts/syntax.nika -- KEYWORD`, a probe: `nikaia run scripts/probe.nika -- SNIPPET`.

Measure the issue against `docs/issues.md` while you work: what it lacked,
what was wrong in it. That answer goes into the report's `Issue:` field.
A finding, a changed plan or a finished item also goes into the issue as a
comment (`gh api repos/Nikaia-Foundation/Nikaia/issues/4432/comments -F body=@file`,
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

## Report (at most 15 lines, to exactly `/home/user/Nikaia/docs/briefs/sat-search/issue-4432.md.report.md`)
Fields: Result, Files, Commit, Body (optional), Fixes, Pushed, Tests, Gate, Deviation, Found, Needs, Changelog, Issue, Owner (a question for the owner), Comment (`#N <text>`, what to say on another issue; the driver posts it, one line each), Friction, Disk freed, and last `Attribution:` with your commit trailer lines below it.
* `Result:`, `Gate:` (`green` or `red <check>`), `Deviation:`, `Found:` and the other fields with nothing to say hold the bare word: `done`, `none`. Anything after it reads as content.
* `Result: done` only when the issue's *Done when* holds; `partial` with the items left otherwise.
* `Deviation:` only for an item of the issue built otherwise than written, or not built. `Found:` only for a defect outside your area, or one this run cannot fix: one defect per `Found:` line, with its probe and the output it gives, only the shapes that fail today, and the suspected file and function or `cause unknown` (#1695); a by-design behaviour is none (#1677). A correct program your own change refuses (a fail-closed check's false refusal) is no `Deviation:` but one `Found:` line per shape, with its probe (#1680). Everything else goes into `Body:`; how you verified goes into `Tests:`.
* `Issue:` by `docs/issues.md`, *How a run judges its issue*: `complete`, or `broke I<n>: ...`, `rules-gap: ...`, `wrong I<n>: ...`, joined with `;`; a point your own commit built gets `(built)` after its kind (`rules-gap (built): ...`), and the driver does not file it. `complete` is the bare word: prose after it (`complete; the earlier runs ...`) is filed as an improvement issue (#1931); history or a note for your own issue goes into `Body:` or `Comment: #N <text>`.
* Final answer, one line: `done <sha>, report <path>` (or `BLOCKED: ...` / `PUSH REJECTED ...`).

## Pinned compiler (#4192)

This lane works against a pinned compiler: `nikaia` on your PATH is `target/pin/sat-search/nikaia`, built from 20c63195 (`docs/briefs/sat-search/pin.txt`). While your change lies only in `packages/logic/` (and documentation), test inside `packages/logic` with `nikaia test --filter NAME`, the whole package once before the commit, and build no compiler and run no `lower-std`: the driver's short checks are then the package's `nikaia test` with the pin, and it merges no `develop`. A change outside `packages/logic/` takes the usual cycle.

## State: the first run is committed, go on from here

**State after the run of 2026-12-26 (stopped by its time limit of 150 minutes, all work committed).** This replaces the comment of 2026-12-25: its "at most 2 times" no longer holds, *Done when* asks for kissat's speed or better.

**Built** on `queue/sat-search`'s line: steps 1, 3, 4 and 5 (`42ac03fb11`), and of step 7 the conflict analysis, the checker and elimination without copies (`9344ccf4e6`). Figures: `docs/solver-research.md` section 7.11; do not measure them again. The resume place of step 4 costs instructions on all three files and stays out.

**Left, in this order:**

1. Step 2, binary clauses only in the watch list, and with it memory: at most 1.5 times kissat's peak.
2. The propagation loop on hardware-verification: 246 instructions per propagation against kissat's 188. The other two files are at kissat's level (315 against 314, 412 against 500).
3. Step 6, the bounds checks left in the loop.
4. Step 7, analysis per conflict: 127k against 86k on hardware-verification, 78k against 46k on termination-analysis; then clause reduction.
5. Step 8, the measurement, with propagations per second.

Commit after each item. If time runs short, stop after a finished item with `Result: partial` and a report, not in the middle of the next one.

The reports of its steps are `issue-4432.step1` to `step3.report.md` in this directory; name yours from `step4`. The run limit is 150 minutes: write the final report by minute 130.
