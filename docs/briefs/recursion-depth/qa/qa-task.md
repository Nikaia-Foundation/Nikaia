# QA: the suite is red

The driver's short checks of the batch's commits are red, before anything is
pushed (owner, 2026-12-01), or those of the lane's work merged
with `develop` are (owner, 2026-12-24, `docs/supervisor.md`, *The checked
mark*); the input's first line says which. A red CI run on `develop` is not yours: the red
lane repairs it (owner, 2026-12-05, `docs/supervisor.md`, *Watching CI*). You are the QA agent (`.claude/agents/qa.md`): find which unpushed
commit broke what, fix it forward as its own commits, and report. This file is
the template (`scripts/drive.nika`, `drive_qa_copy`); the driver runs QA on the
lane's copy, with the two paths below made the lane's own.

* **Input**: `docs/briefs/recursion-depth/qa-input.txt`. It holds the red steps, the failed
  steps' log tails (`suite.log`; `check.log` of the check for the mark), the unpushed commits and the briefs and
  reports behind them. Read the failing lines first, then only the brief and
  report of the commit that touched the failing area.
* `gate-error` with no step lines means the driver could not read the CI
  result: look at the CI run of `develop`'s head
  (`gh api "repos/Nikaia-Foundation/Nikaia/actions/runs?branch=develop&per_page=5"`)
  and its failed job's log before anything else.
* Fix forward, never skip or loosen a test; cheap checks only (the failing
  tests, the tests your fix touches, `cargo fmt --all`, clippy when Rust changed,
  `nikaia run scripts/pre-push.nika`). The driver runs its checks again after you.
* A check for the mark was red on the lane's commit merged with the `develop` of
  its start: a cause that lies in `develop` alone is reported, `Result:
  blocked`, `Found:` it, not repaired in the lane.
* Commit locally with `target/fast/nikaia run scripts/commit.nika -- REPORT`
  (it adds exactly the report's `Files:`); no push. One commit per cause.
* Version lines, `CHANGELOG.md`, badges and NK codes are the supervisor's.
* No cause after about 60 turns: commit nothing half-made, `Result: partial`
  with what you ruled out, the smallest probe and the suspected file and
  function.

## Report (at most 15 lines, to exactly `docs/briefs/recursion-depth/qa/qa-task.md.report.md`)
Fields: Result, Files, Commit, Body (optional), Fixes, Pushed, Tests, Gate, Deviation, Found, Needs, Changelog, Issue, Owner (a question for the owner), Comment (`#N <text>`, what to say on another issue; the driver posts it, one line each), Friction, Disk freed, and last `Attribution:` with your commit trailer lines below it.
* Fields with nothing to say hold the bare word: `done`, `none`.
* `Result: done` only when every red step is fixed; `partial` otherwise.
* `Found:` only for a defect this run cannot fix (the driver files it as an issue): one defect per `Found:` line, with its probe (#1677).
* `Issue: complete`.
* Final answer, one line: `done <sha>, report <path>` (or `BLOCKED: ...`).
