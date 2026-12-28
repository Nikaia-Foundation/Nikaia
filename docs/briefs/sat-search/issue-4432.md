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

## State: two runs are committed, go on from here

Built: steps 1 to 5, and of step 7 the analysis, the checker and the elimination without copies (`42ac03fb11`, `9344ccf4e6`, `487366256f`, `89e7c76e09`; `docs/solver-research.md` section 7.11). The stored search position of step 4 gains on no file and stays out.

| at 30,000 conflicts, ours / kissat | bitvector | hardware-verification | termination-analysis |
| :--- | ---: | ---: | ---: |
| instructions per propagation in the loop | 283 / 314 | 239 / 188 | 389 / 500 |
| instructions of the whole run (thousand million) | 10.8 / 13.8 | 14.8 / 20.6 | 5.3 / 6.6 |
| analysis per conflict (thousand instructions) | 172 / 182 | 127 / 86 | 78 / 46 |
| peak memory (MiB) | 17.9 / 12.5 | 46.1 / 27.3 | 9.8 / 7.7 |

Left, in this order: the propagation loop on hardware-verification, with what the bounds prover now knows (#5681, #5682); then hardware-verification's memory, 5 MiB above the goal (the checker reads the input clauses as read instead of a copy). Step 7's clause reduction moved to "The SAT search keeps the learned clauses it is using, so it needs fewer conflicts" (#5683) and is not built here. Conflict analysis and step 8 are done.

Commit after each item. The figures above need not be measured again, except what your change moves. For step 8 the propagations per second of the three files and one `compare --sat` run on the sample of #4071 (128 files, 60 s); the rows of kissat (39) and CaDiCaL (40) are recorded already and are not run again. Run nothing else beside it. Name the families kissat solves and ours does not, for they decide what comes next. If the goals of *Done when* are then not all met, report `Result: partial` and do not write `Fixes`.

The reports of the earlier steps are `issue-4432.step1` to `step5.report.md` in this directory; name yours from `step6`. The run limit is 150 minutes: write the final report by minute 130.
