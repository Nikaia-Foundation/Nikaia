---
agent: builder
model: opus
max_turns: 200
budget_usd: 30
effort: medium
---

# Issue #3748

Your work order is issue #3748, inlined below with its comments. There is no
brief written around it: plan your own steps from its *To build* list, build
them in order, commit after each finished step, and end when its *Done when*
holds (or at the limits of `builder.md`, reporting what is left). The
facts in your prompt are *Core* of `docs/builder-facts.md`; more on a topic:
`nikaia run scripts/syntax.nika -- KEYWORD`, a probe: `nikaia run scripts/probe.nika -- SNIPPET`.

Measure the issue against `docs/issues.md` while you work: what it lacked,
what was wrong in it. That answer goes into the report's `Issue:` field.
A finding, a changed plan or a finished item also goes into the issue as a
comment (`gh api repos/Nikaia-Foundation/Nikaia/issues/3748/comments -F body=@file`,
ending with the Claude Code footer), rule I13.

## Continue the first run (2026-12-13, it ran out of turns)
The first builder left its whole work uncommitted in this checkout; it is yours to finish, not to redo. Read `docs/briefs/async/issue-3748.debrief.md` first. Its files: `crates/nikaia-std/src/task_view.rs`, `task/group.rs` (`viewed()`), `task/moved.rs`, `crates/unsafe/quit-signal`, the `[build] task-view` path (`manifest` -> `project_settings` (words, cache key, env) -> `project_drive` (PROJECT_DRIVE_RAN_VARS and its array size, else NK1157) -> `emit_host`/`EmitWalk` -> `project.rs` `std_features`/`runtime_dependencies`), `emit_async_pause` in `emit_core_args.nika`, `emit_async_task`, `entry_point` in `emit_entry.nika`, the three new tests, `tasks_view.nika`, `runtime/task_view.nika`. Other changed files in `git status` may be another agent's: stage only what this work changed.
Left to do, in this order:
1. A task started through `nikaia_std::task::moved` (no borrowed arguments) is polled on a pool thread where the thread-local `CURRENT` is not set: carry the task record in `Polled` (`task/moved.rs`) so the dump names it and shows its pause, not unnamed and "running".
2. Windows: Ctrl+Break is the Windows platform primitive (ADR-platform-layer-v1) in `crates/unsafe/quit-signal`, `SetConsoleCtrlHandler` on `CTRL_BREAK_EVENT` under `cfg(windows)`, no decision in it. If the Windows target cannot be checked here, say so in `Tests:`.
3. The tests' `.stdout`; `nikaia fmt` on the hash-comparison test; the runtime test in `task_view.nika`; clippy; `pre-push`. Then commit in steps.
Text fields filled from nikaia-std Rust need `.into()` (else NK1343 in the generated build). Probe: build with `task-view = "yes"`, `kill -QUIT` after 0.7 s, read `/tmp/nikaia-tasks-PID.txt`.
Stop about 15 turns before `max_turns`: commit what is finished and report `partial`.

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

## Report (at most 15 lines, to exactly `/home/user/Nikaia/docs/briefs/async/issue-3748.md.report.md`)
Fields: Result, Files, Commit, Body (optional), Fixes, Pushed, Tests, Gate, Deviation, Found, Needs, Changelog, Issue, Owner (a question for the owner), Comment (`#N <text>`, what to say on another issue; the driver posts it, one line each), Friction, Disk freed, and last `Attribution:` with your commit trailer lines below it.
* `Result:`, `Gate:` (`green` or `red <check>`), `Deviation:`, `Found:` and the other fields with nothing to say hold the bare word: `done`, `none`. Anything after it reads as content.
* `Result: done` only when the issue's *Done when* holds; `partial` with the items left otherwise.
* `Deviation:` only for an item of the issue built otherwise than written, or not built. `Found:` only for a defect outside your area, or one this run cannot fix: one defect per `Found:` line, with its probe and the output it gives, only the shapes that fail today, and the suspected file and function or `cause unknown` (#1695); a by-design behaviour is none (#1677). A correct program your own change refuses (a fail-closed check's false refusal) is no `Deviation:` but one `Found:` line per shape, with its probe (#1680). Everything else goes into `Body:`; how you verified goes into `Tests:`.
* `Issue:` by `docs/issues.md`, *How a run judges its issue*: `complete`, or `broke I<n>: ...`, `rules-gap: ...`, `wrong I<n>: ...`, joined with `;`; a point your own commit built gets `(built)` after its kind (`rules-gap (built): ...`), and the driver does not file it. `complete` is the bare word: prose after it (`complete; the earlier runs ...`) is filed as an improvement issue (#1931); history or a note for your own issue goes into `Body:` or `Comment: #N <text>`.
* Final answer, one line: `done <sha>, report <path>` (or `BLOCKED: ...` / `PUSH REJECTED ...`).
