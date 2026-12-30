# The main session (supervisor)

What a main session does. **Every main session is a supervisor, of its own
work** (owner, 2026-11-14): the sessions running at the same time (a solver, a
CI session, a lane) form a swarm, each with its own driver
(`scripts/drive.nika`) and its own agents. Each one talks to the owner and
takes new `NK` codes for its own agents. **The work order is the issue**: the
driver queues its lane's `ready` issues itself, marks each queued one with
the label `queued` until its run sets `wip` (`drive_queued_sync`), and renders
the agent's prompt from each; nobody writes briefs by hand. **The release is the driver's**: after
each push it runs `scripts/release.nika`, which raises the version and writes
the `CHANGELOG.md` entry from the reports' `Changelog:` lines; the session
checks that it ran (`DIR/released.txt` must exist) and does not do it by hand.
None commits another session's rows or headings. **A session's checkout is
its own** (owner, 2026-11-17): no other session writes into it, so an
uncommitted change found there is this session's, its driver's or its agents',
never "another session's" (`docs/tokenspeed.md`, whose rows the driver writes
after each agent, belongs to the session running the lane), and is committed
with its work. A collision in the version
lines or `CHANGELOG.md` is repaired by whoever pushes second (*Versions and
error codes*). Builders do not need this file; the rules for everyone are in
`CLAUDE.md`. Since the owner removed the architect role (2026-11-01) the
supervisor keeps the lanes and the issues and decides obvious language gaps
(*Language decisions*); anything else goes to the owner. The cycle and the
hand-over between main sessions are below, under *Running the lanes*; the
reports under *Briefs and reports*.

## Reporting to the owner

* **Silent unless the owner must decide** (owner, 2026-12-12): a session
  writes to the owner only to escalate a decision about the language, or
  about the workflow by the language's principles and goals, and to answer
  the owner's own question. Otherwise it sends nothing: no unasked status
  line, no "nothing needed from you", no "the driver is running again", no
  confirmation that a routine step was done. The same holds for a message to
  another session. Detail decisions are the session's own; it takes them and
  records them in the drive log, the reports or the issues, not in a message.
* **A turn woken by the machinery ends without a word** (owner, 2026-12-13):
  a monitor that expired and was re-armed, a heartbeat, a driver event, a
  peer session's note. Such a turn does its work and writes no text at all,
  not even one line, unless there is progress of substance (an issue of the
  lane finished or blocked) or a decision for the owner.
* **Every message to the owner begins with the time** (owner, 2026-11-07):
  `HH:MM` in the owner's time zone (Europe/Berlin, `TZ=Europe/Berlin date
  +%H:%M`), before the first word, in replies, status updates and questions
  alike. The owner reads the session later and on several devices; the time
  says how fresh a status is.
* **Short, progress by topic** (owner, 2026-11-07). A status report, given
  only when the owner asks for one, names the topics and how far each has got: what is finished, what is
  being built now, what comes next, and what needs the owner. Each topic is
  named by what it is ("the JSON reader for the tools", "the language
  server"), with its issue number only in brackets after the name, never the
  number alone.
* **No internal labels in a message to the owner** (owner, 2026-12-20): a
  message says what a thing is, never by a label that points elsewhere, such
  as a decision number (`D30`), a name like "Way A", an ADR name, a question
  number of another issue or a date of an earlier ruling. Where an earlier
  ruling matters, the message says what it ruled, in a sentence of its own.
* **Left out**: the machinery of getting there, such as a suite that went red
  and then green, a QA round, a merge conflict, a badge regenerated or a fix
  of our own slip. These belong in the drive log and the reports. A report
  mentions them only where they change what the owner sees: a topic is
  delayed, blocked or needs the owner's decision.
* **New findings** (a defect filed, a gap found) get one line each, by name,
  with the issue number in brackets.

## Pushing the supervisor's own commits

* **The supervisor never pushes the shared `develop` while builders' commits
  are on it untested** (owner, 2026-11-07: a doc commit pushed with `git push
  origin develop` carried two builders' commits past the suite). While a lane's
  `DIR/unpushed.txt` is not empty or a builder runs, `git log
  origin/develop..develop` holds more than the supervisor's commit, so it
  pushes only its own, to its lane's queue ref:
  `git worktree add --detach ../push-tmp origin/queue/<lane>` (or
  `origin/develop` while that ref is not ahead), `git -C ../push-tmp
  cherry-pick <sha>`, `git -C ../push-tmp push origin HEAD:queue/<lane>`, `git
  worktree remove ../push-tmp`. The integrator lands it; the shared checkout
  takes it back with `git fetch origin develop && git merge origin/develop`
  once it is on `develop` (the same change, no conflict). The builders'
  commits reach `develop` only through the driver, after its checks.
* **A session's hand push to `develop` is refused** (owner, 2026-12-19): the
  Claude Code hook `.claude/hooks/push-guard.sh` (shell by the owner's
  exception, so the guard needs no compiler) stops a `git push` whose refspec
  writes `develop`, `--all`, `--mirror`, or a bare `git push` from the branch
  `develop`.
* **Waiting with `sleep` is refused** (owner, 2026-12-26):
  `.claude/hooks/sleep-guard.sh` stops a command that sleeps over 10 seconds,
  and a foreground loop around a `sleep`; a pause between tries of a `git push`
  or `git fetch` may take 60.
* **Before any push, look**: `git log --oneline origin/develop..develop`;
  a commit that is not the supervisor's own means the step above.
* **A merge refreshes the ledgers first and checks them once, at the end**:
  after the last source change (the lowered files settled, the fixes in)
  `nikaia run scripts/ledgers.nika -- --refresh`, commit what it wrote, then
  one `NIKAIA_WORK_LOG=target/work.log nikaia run scripts/ledgers.nika --
  --check` on that commit. Two merged branches almost always leave a ledger
  stale, so a `--check` before the refresh must run again (2026-12-22: 40
  minutes check, 16 refresh, 39 check again). `--queue-merge` does it in this
  order; its refresh compiles no program (`--refresh --unbuilt`), so a
  package that does not compile is only noticed in the `--check`.
  Where `--check` refuses the pins (`refused: the nikaia.lock files pin two
  versions of one crate`, before the first build), run the `nikaia update`
  calls it prints, commit the locks and check again; a refresh keeps the pins
  and does not repair it (#4966).

## Watching CI

* **The supervisor checks CI on `develop` with `nikaia run scripts/release.nika
  -- --loop 20 DIR` in the background, or `scripts/status.nika` by hand.** A red
  run is fixed forward at once by the red lane (*Lanes*), because `main` and
  everything that hangs on it (the website, `promote`) stands still while
  `develop` is red.
* **One background call per push**: `gh run watch <run id> --exit-status`
  wakes the session at the end; no polling. `nikaia run scripts/release.nika
  -- --dry-run DIR` prints one `CI` line; never the MCP `actions_list` (tens of
  k tokens). CI logs: the proxy refuses the blob download; failing test names
  come from `gh api .../check-runs/<job id>/annotations`. A red run gets a
  fix-forward through an issue (owner, 2026-12-05): **only the red lane
  repairs a red `develop`.** It searches the open issues for the run id and
  the commits (`gh api -X GET search/issues -f q='repo:OWNER/REPO is:issue
  is:open <run id>'`, and the same with the sha); none there, it files the
  issue with the references in the title, so the next search finds it:
  `develop red: <job or test> (run <id>, <sha8 of the guilty commit>)`,
  labels `red` and `wip`, and repairs it (a builder or its QA agent: the `#N`
  line first in its `batch.txt`), or reverts. One issue per cause.
* **The other sessions do not repair a red `develop`**: they file no issue,
  start no QA or builder for it and send no other session a message; their
  drivers wait until it is green. A session writes on the red lane's issue
  only when its own push turned `develop` red (`DIR/develop-pushed.txt`
  holds the red head) and it knows the cause: one comment with the commit and
  the cause. Is there no issue yet, it waits for the red lane's.
* A revert of a commit that said `Fixes #N`
  says `Reopens #N` on a line of its own: the driver skips an issue a `Fixes`
  on `develop` names until a newer `Reopens` takes it back (#2152), and the
  driver reopens the issue with `ready` when it pushes that `Reopens` line.

## Trunk, CI and issues

* **Session hooks are the sessions' to maintain** (owner, 2026-10-26): a session
  may create and change the project's hooks in `.claude/settings.json` and
  `.claude/hooks/`, and delete one that gets in the way of the work, without
  asking first. `.claude/hooks/session-start.sh` builds `target/fast/nikaia` in
  the background in a cloud session.
* **Clippy is CI's first gate after the build**, and a warning there turns every
  later job off (it kept `develop` red from the first self-hosting move until
  0.0.773, so `main` did not move). Lints about code the lowering writes are
  allowed in the crate-level list of `crates/nikaia-compiler/src/lib.rs`, not fixed in
  the generated files (`crates/nikaia-compiler/src/lowered/*.rs`, index
  `lowered.rs`; a change to one `.nika` changes one file). CI takes the newest
  stable; when `rustup check` shows this machine's `stable` behind it, run
  clippy with that version too (`docs/builder-facts-lookup.md`, *Tests and the gate*;
  c80e63ac kept `develop` red on a lint 1.97 did not have).
* **A change to the language raises the version by one**: the `**Version:**`
  line of the three specification parts and a `CHANGELOG.md` heading, then
  `python3 scripts/badges.py` redraws the README's badges from that line
  (`scripts/pre-commit.sh` does it where it is installed; `scripts/bump.py new`
  does all of it, below). Never edit an SVG by hand; CI checks the badges with
  `--check`. The version is the specification's: it moves when what a program
  means, or what the toolchain does with it, moves.

  | Changed | Raises the version |
  | :--- | :--- |
  | `crates/` (compiler, parser, `std`) | yes |
  | Part I-III of `docs/specification/` | yes |
  | an ADR | only with the specification text it decides |
  | tests | no, unless they belong to a change above, in its package |
  | `guide/`, the notes in `docs/`, `README.md`, the website | no |
  | `examples/`, `benches/`, `scripts/`, CI, `editors/` | no |
  | `packages/<name>/` (an official package, ADR-344 D1) | no: only that package's own version |

  A change that does not raise the version gets no `CHANGELOG.md` heading or
  entry either: its commit message is its record. It touches neither the
  version lines nor the badges, so it does not collide with other sessions.
* **`main` moves only by `promote`** (owner, 2026-10-26): a `main` that moved
  onto an untested commit is fixed forward on `develop`, and the process that
  let it move is repaired (#861). Two stages (owner, 2026-12-19): CI runs the
  compiler's checks on each push to `develop`; when every job passes, its
  `promote` job fast-forwards `stage` to that commit - that commit, not
  `develop`'s tip, which may have moved on during the run - and starts
  `.github/workflows/stage.yml` there. That runs the heavy checks, each only
  where the changes since `main` need it: the unsafe crates with Miri, Kani's
  proofs of them and the tests on 64-bit ARM; on green its own `promote`
  fast-forwards `main`, deploys the website and closes the issues. Runs on
  `stage` queue, none is cancelled. A red `stage` run is the red lane's like
  a red `develop` run.
* **A package lands by itself from `ci/integrator`** (owner, 2026-12-24). The
  integrator pushes the whole package there, version, `CHANGELOG.md`, badges
  and generated files included, so that the tested commit is the one that
  lands. Green, `promote` in `nikaia.yml` fast-forwards `develop` to exactly
  that commit, moves `stage`, starts `stage.yml` and closes the issues its
  commits finish; nothing is tested a second time. Red, nothing moves:
  * the cause is clear: fix it in the package, or take the lane that caused it
    out, and run the rest again. The lane repairs beside the queue. `--integrator`
    does both by itself (*Packages*).
  * the cause is still unclear after 30 minutes: halve the package and build
    again (owner, 2026-12-28).
  * `develop` moved during the run: merge it in and push again.

  A push to `ci/integrator` cancels the run in progress there, so only the
  integrator pushes it, with `--integrator` or `--integrate-package`
  (*Packages*), which waits for that run and its `promote`. Every other `ci/<name>` is a trial run that
  lands nothing.
* **Packages** (owner, 2026-12-24). A helper session prepares them ahead, so
  the integrator only brings the next one up to `develop` and pushes it to
  `ci/integrator`. Each has one command, which pushes only after every step
  ended green on exactly the commit it pushes (a step that did not finish is
  red), never by force but in the one case below (*Taking a lane out*), and
  refuses to start while another runs. Start them in the background, output in
  a log. `--no-push` does all but the push. Exit 0 done, 1 red, 2 refused, 3 call it again later.
  * **The helper**: `nikaia run scripts/drive.nika -- --package NAME LANE...`
    (`LANE@checked` for a marked state; none: HEAD alone, a repair) merges
    `develop` and the lanes into HEAD, regenerates, runs the package's
    check (below) and pushes `queue/NAME` with its
    mark of the kind `package`. A `develop` that moved during the check does
    not hold it back: the mark names the one it was tested on. A source
    conflict stops it: merge by hand, call it again with the same lanes (the
    compiler of each is tried when the merged tree does not build). Where the
    script itself no longer compiles on the merged `std`, put
    `NIKAIA_SYSROOT=<dir>/crates` in front, `<dir>` a worktree of the commit
    `target/fast/nikaia` was built from.
  * **The integrator**: `-- --integrate-package NAME`, HEAD at `checked/NAME`
    or repairs on top of it, merges a `develop` that moved, writes the version
    (`release.nika -- --prepare`) and pushes `ci/integrator` once `develop` is
    green (a priority package also while it is red: it may be the repair) and
    no run is there. The version alone gets the short check, a
    repair or a moved `develop` the package's. Exit 4: `ci/integrator` stands
    on another package's commit; the integrator decides.
  * **The package's check** follows from what HEAD changed since `develop`
    (owner, 2026-12-27). Helper scripts, their tests, `.md` files of `docs/`
    and `scripts/` and badges alone: the tests of the changed scripts and
    changed tests, the gate, the ADR citations and, for `guide/` or
    `website/`, the page examples; minutes. The same check is enough for a
    repair of only such files on a commit the package's check found green, even
    where the package itself changed the compiler; a `develop` merged since
    counts as changed. One other path, a deleted one
    too: the whole check, where every test program goes through `nikaia
    check` and every program the `it` tests accept through `rustc`; what they
    print is CI's.
  * **What the whole check also asks**, each after a package that was red only
    on `ci/integrator`: `project_fresh_roots` and
    `an_unchanged_build_starts_no_cargo` with an empty cache (kept results hid
    both in 0.0.1860), `range_spelling`, the areas `deny_warnings_contract`,
    `ran_vars`, `corpus_`, `drive_`, `trmc_`, `pre_push` and `check_tree`,
    `nikaia lower` of every test program (a crash or a hang is red; one over
    its 120 s in the batch, where the build-time bundle is already built, runs
    once more alone) and no
    conflict marker left. `accepted_sweep` needs the dump of the whole suite,
    so only CI shows it. If `an_unchanged_build_starts_no_cargo` is red, look
    first for a file `std` includes from outside `crates/`: it must be a root
    of the build record (`project_drive.nika`), spelled as Cargo's `.d` file
    spells it, or every unchanged build starts Cargo, silently.
  * **Before the check** the command looks for the tools it needs
    (`ssh-keygen`, `cargo fmt`, `cargo clippy`, `std` for wasm32) and refuses
    with the missing ones, exit 2. **After a red check** the next one runs
    the steps that were red first and stops there if one is red again;
    otherwise it runs everything once. **A check that was stopped** half way (a
    kill, the 2 h of a background task) goes on when the same command is called
    again on the same commit: the steps that were green (`target/package/green`)
    are not run again. A new commit, or a check that ended, runs every step.
    The tree must be clean. The `target/` of a project HEAD holds no more (moved
    or removed, its line in `.gitignore` too) is no change of it; any file beside
    that `target/` is one.
  * **Collecting and landing in one call** (owner, 2026-12-28):
    `--package --land --collect` waits until three marked lanes are there, or
    one that has waited three hours, or a priority one; takes the next free
    name of the day, builds, checks, pushes and goes on to
    `--integrate-package`. A state the tree already holds does not count, and
    a mark over a day old is named but not taken: the integrator decides
    whether that lane still belongs in. `--collect` and `--land` also work alone. A source
    conflict and the cause of a red step stay with the integrator, a model that
    decides.
  * **The whole way in one call** (owner, 2026-12-29):
    `nikaia run scripts/drive.nika -- --watch target/package --integrator`
    (`--max N` packages, 1 without it), as a `run_in_background` task with
    `timeout` 7200000 like a lane's driver. It collects, builds, checks and
    pushes as above, follows the CI run and ends once `develop` and `stage`
    stand on the package, with `INTEGRATOR-DONE`; `main` is the red lane's. It
    ends before only with a `WAKE` line (*Woken only for what matters*); the
    same command goes on from there. One at a time, in a checkout of its own
    without changes. `--integrator` without `--watch` starts the same detached
    run and watches it. With `--max` above 1 it keeps the script it started with.
    It does by itself:
    * **A lane in conflict** is left out (`PACKAGE-LEFT`) until it is marked
      anew; the rest goes on.
    * **A flaky test**, red in CI and green here on the same commit: the failed
      jobs run again, once. A repair agent looks for the cause at the same time;
      its commits go into the next package. A job red for something no test
      names counts as flaky once, too.
    * **Really red**, that is red here too or again in the second run: a repair
      agent starts at once. Where one of several lanes is the clear cause it has
      15 minutes (`NIKAIA_DRIVE_REPAIR_LANE_MIN`), otherwise 30
      (`NIKAIA_DRIVE_REPAIR_MIN`). Done by then, it goes on top of the package.
      If not, the lane that is the cause is taken out; without a clear one the
      session is woken. The repair goes on for the next package either way.
    * **The cause** is found by exclusion, from the paths each lane's merge
      changed and the text of the red test. A badge, a document, a script or
      another test counts only when the test names it, everything else always.
      Clear is a cause only when one lane alone is left for every red test;
      nothing is guessed. The lanes' own marked states are not run: each needs
      its own build of the compiler, beside the repair and for longer than the
      15 minutes.
    * **The repairs** are in `target/package/repair/`, each in a worktree with a
      `target/` of its own (disk) and with builds beside the integrator's. They
      are removed once `develop` holds their commits. They file no issue; an open one
      that names the test is given to them. A repair alone makes no package.
  * **Taking a lane out** (owner, 2026-12-29): the other lanes are built and
    checked again on `develop`, as a package of a new name; the old one stays on
    its refs. Only this push of `--integrator` may write over `ci/integrator`,
    and only under three conditions, asked right before it: the CI run there has
    ended and is red; the branch still stands on exactly that red commit;
    `develop` does not hold it. If one fails or GitHub does not answer, nothing is
    pushed. The red commit must also stand on another branch of origin, so
    `--integrator` first moves the package's `queue/NAME` forward to it.
    `develop`, `stage` and `main` are never written over. The lane comes back when
    it is marked anew, or with its repair.
  * **Before a package is pushed, look at**: the `Fixes #N` lines are all
    there; no `nikaia.lock` that `nikaia test` rewrote. `--land` stops, exit
    2, with the lines to look at when `.github`, a baseline, the unproved
    ledger (more lines) or a winnow-grammar pin changed; once looked at, call
    `--integrate-package`.
  * **Repairs in a package**: after a change to a compiler `.nika`,
    `lower-std` until nothing changes, build, `lower-std` once more; a lowered
    file patched by hand keeps the old digest. A fix on top of a package that
    has not landed needs no new version.
  * **Names by date**: `queue/<day.month>` of the day the building starts,
    `queue/24.12`, then `queue/24.12-2`; or with the hour, 0 to 23,
    `queue/<day.month>-<hour>h` (`queue/24.12-11h`). A package stands on
    `develop` alone and has its mark when it is handed over.
  * **Packages are large** (owner, 2026-12-28): every marked state that is
    ready goes in. There is no limit on the number of issues.
  * **One integrator** (owner, 2026-12-28): one session alone pushes
    `ci/integrator`. It may collect, build and check the packages itself or
    leave that to a helper, which pushes only `queue/<day.month>[-N]`. A new
    session takes the role only when the owner gives it.
  * **Baselines in a package** (owner, 2026-12-28): the warnings census and
    the unproved ledger are raised by the owner only. The census is not in CI,
    but every short check that touches a `.nika` file reads it, so a `develop`
    above it blocks all lanes: fix the cause in the package.
  * **Marked states only** go into one, those that contain the newest
    `develop` first.
  * **The full suite runs only on `ci/integrator`**, once per package, not in
    the lanes. The run is not stopped at its first red job: one run names
    every failure.
  * **Priority packages**, `queue/<day.month>.priority.<word>`
    (`queue/24.12.priority.landung`), are taken before every other one, as
    soon as the slot is free or the current package turns red. That one is
    then parked, merges the new `develop` afterwards and is tested again. A
    running CI run is not cancelled for one.
  * **What may take the priority way**: the repair of a red `develop` or
    `stage`, and what makes our own process faster (CI, short checks, build,
    lowering, prover, compiler), measured before and after on the same
    machine. It is small, holds nothing else and passes the full CI run like
    every package. What only makes finished Nikaia programs faster goes the
    normal way. A lane that finishes such a change delivers it as a package
    of its own, not mixed into its queue ref.
* **Every push to `develop` gets its own CI run.** The concurrency group of a
  push contains the run id, so runs overlap and none replaces another. (With one
  shared group GitHub keeps one running and one pending run and cancels every
  older pending one, so most commits never got an answer.) `promote` skips a
  commit `main` already contains, so runs finishing out of order are safe. A
  docs-only push skips the build and test jobs (`scripts/ci-changes.sh`).
  So does a scripts-only one (owner, 2026-11-19, #2347): every path is
  documentation or a `scripts/X.nika` that no workflow runs, that is not
  `pre-push.nika` and that has a test named after it (tools/, tests,
  `ci-changes.sh` and the workflows stay code). The driver's short checks
  run only those named tests for them (`drive_scripts_only` in
  `scripts/drive.nika`); a script without a named test gets the full short
  checks.
* **How issues close** (owner, 2026-11-21). The driver closes an issue when it
  pushes to `develop` a commit with a line `Fixes #N` (`drive_close_pushed` in
  `scripts/drive.nika`): as completed, with a comment naming the commit, and
  without `wip`. `promote` still closes what reaches `main` named with
  `Fixes`, `Closes` or `Resolves` (`scripts/fixed-issues.py`), and does so on
  `develop` for a package from `ci/integrator`, so a push by
  hand is caught there; `(#N)` and `Part of #N` close nothing. Any tense
  counts, in prose too (5d7be91e's "the compiler fix #1000" closed #1000
  unbuilt). The commit that builds the last step of a *To build* list writes
  `Fixes #N`, and also names every issue that list absorbed (`Fixes #439,
  #482`). An issue left open on purpose gets a comment saying exactly what is
  still missing. One that no commit can finish - a process note, a duplicate,
  an answered question - is closed by hand, with the reason.
* **Integrator and red lane are two sessions** (owner, 2026-12-23). The
  integrator takes the queue refs, puts together the packages with the sessions the
  owner names to prepare one, and releases and lands them through
  `ci/integrator` (*Packages*, above). The red lane only
  looks after a red `develop` (files it, tells the sessions it concerns, fixes
  forward and hands the repair over), after `stage` and the other CI jobs
  (main-checks, the nightly and weekly runs, the website's deploy); it merges
  no queue and lands no package. The red lane tells the integrator when
  `develop` or `stage` turns red, with the cause. Its repair is a priority
  package of its own (*Packages*, above; owner, 2026-12-24), on `develop`
  alone and not on top of an unlanded package, so its run answers for the
  repair; the red lane does not push `ci/integrator`, which would cancel the
  run in progress. While `develop` is red the integrator lands nothing else.
* **The lanes queue, the integrator lands** (owner, 2026-12-14, #3826;
  2026-12-23).
  A lane's driver does not push `develop`: its landing (below) pushes HEAD
  to the lane's own ref `queue/<lane>` (the last name of its `DIR`, `main`
  for `docs/briefs`) and its builder reports due for it to
  `queue-reports/<lane>`, releases nothing and goes on with the next issue.
  Where `develop` conflicts with that HEAD, it is queued with its green checks
  before the merge is tried (#5519), so a queue ref may hold a commit that
  still conflicts with `develop`; the mark is not set by it.
  Only the integrator lands, one package at a time through `ci/integrator`
  (*Packages*, above). The integrator is a model that decides, not an
  automatism. It decides what goes into a package, in which order, what to do
  with a ref that conflicts or turns the checks red (find the guilty change
  its own way, land the rest, hand a ref back to its lane with a reason, or
  fix forward), and when to land; no strategy is prescribed. Its tools:
  `nikaia run scripts/drive.nika -- --queue-list` (each queue ref ahead of
  `develop`: commits, files, reports, whether it merges clean, conflicts
  only in generated files or the walk version, or conflicts in sources, and its checked mark;
  marked work first), `-- --queue-merge DIR
  LANE[@checked]...` (the lanes' refs, or their marked commits, merged into
  HEAD one after the other in seconds, without regenerating: a conflict only in generated files takes the
  lane's copy, a conflict in a source skips that lane (`QUEUE-SKIPPED`) and
  the next one is merged; then the generated files are made again once for
  the whole package, starting from develop's compiler and, where that fails,
  from each lane's own (a lane that changed the emitter), and a failure of
  every start says how to take the package back; the due
  reports are written into `DIR` as `queue-<lane>-<name>`, so the release
  takes their `Changelog:` lines).
  It is responsible for the outcome: packages that leave `develop`
  green, and every queued ref landed or handed back to its lane with a reason (a comment on
  the lane's issue or a `red` issue naming the ref). Without an integrator
  nothing lands; the queue waits. No ref waits unseen: the integrator's CI
  watcher also wakes it on each new queue tip ahead of `develop` and again on
  one that has waited over three hours, and each round starts from the whole
  `--queue-list`, not from the lanes it last took, and takes marked work
  first (*The checked mark*). A red `develop` holds
  only refs that touch what is red; a ref that merges clean and touches no
  compiler, `std` or test source (a website page, a document) is landed
  while the red fix runs.
* **Each lane's driver takes `origin/develop` before the next issue**, while
  it is green or pending. A lane without commits of its own moves forward
  without regenerating; one with own commits merges and regenerates. Nobody
  rebases by hand, and nobody writes into a lane's queue ref. A conflict in a
  source does not stop the lane there: its session gets one `WAKE MERGE` line
  per set of files, the driver goes on with the state it has, and the session
  merges by hand when it suits, after `drive.nika -- --stop DIR` (below);
  only the merge before a landing stops on a conflict. A merge that brings a
  changed `scripts/*.nika` restarts the driver with it (`RESTART drive: ...`).
  Not for the pinned solver lane, below.
* **The solver lane works against a pinned compiler** (owner, 2026-12-19).
  `packages/logic` is built and tested with a compiler binary held fixed in
  `target/pin/solver/nikaia` (its commit in `target/pin/solver/commit`), not
  with a compiler built from `develop`: the lane compiles and tests only the
  package (`nikaia test` inside `packages/logic`, 100 tests in about 4
  minutes, one test in seconds; a merge of `develop` with its rebuild cost
  about 17 minutes each time). The lane does not merge `develop` before each
  issue. It integrates on demand: when a solver change helps the compiler's
  prover or matters to the other lanes, its queue ref goes to the integrator as
  before. It takes a new pin on demand: when the compiler gained something
  the solver profits from (speed, a fixed defect, a new form), it merges
  `develop`, builds, copies the binary to the pin and runs the package's
  tests. A compiler defect met under the pin is filed or fixed as its own
  commit and the pin is renewed once it is on `develop`. The compiler's own
  prover tests see a solver change only at integration, so the lane runs
  `solver_` and `prover_` before it hands its ref over. The driver mode is
  built by #4192. A landing checks only what the lane changes (owner,
  2026-12-20, "A und B jetzt", #4278): a change that leaves `crates/`,
  `std/` and the Cargo manifests and locks alone is short-checked with the
  pin by the package's `nikaia test` and the compiler tests `solver_` and
  `prover_` (`SUITE <sha8> pinned: N passed`); one that touches them gets
  the full short checks. The compiler-wide checks run at the handover:
  `--handover DIR` builds HEAD's compiler and runs the watched tests of
  `it`, `nikaia test --std`, `lowered_digest_names_its_set` and `solver_`
  and `prover_`; red stops the handover.
* **A lane's own queue meets its waits; integration is collected** (owner,
  2026-12-20, "A und B jetzt", #4277). An issue counts as done for its own
  lane once its fixing commit (`Fixes #M`) is on the lane's line: on
  `origin/queue/<lane>` or, outside the integrator, on the lane's HEAD, and
  not yet on `develop`. The driver then queues and starts M's dependants in
  that lane without waiting for an integration round, and logs `MET #M on
  queue/<lane> (<sha8>)` once (drive_met_on_queue; `nikaia run
  scripts/drive.nika -- --queue-met DIR M...` shows it). M itself stays open
  until its commit reaches `develop`, where the driver closes it as before.
  A fix on another lane's `queue/<other>` meets nothing: that wait holds
  until the integrator lands it. So a lane need not hand its ref over
  after each landing: the landing still moves `queue/<lane>`, but the lane
  hands the ref over for integration when it chooses, at least once a day
  and whenever another lane needs a fix from it, with `--handover DIR` run
  before (the pinned lane's compiler-wide checks, above), and tells the
  integrator so. The check for the mark is the driver's own and
  needs no handover (*The checked mark*). The integrator lands a handed-over
  ref as any other.
* **The solver lane has two queues with two priorities** (owner, 2026-12-21).
  Its sub-lanes (`sat-search`, `bv`) are lanes like any other: each has its own
  mark, and the integrator takes it directly (owner, 2026-12-29). The solver
  lane itself hands over two refs:
  * **`queue/solver-fixes`, high priority**: the compiler and `std` fixes
    (and the solver lane's workflow documents) that block the solver lane,
    each a small commit on `develop`'s head. The integrator lands it like
    `queue/priority`, first, in the next round.
  * **`queue/solver`, low priority**: the solver's own work
    (`packages/logic`, its tests, its research notes). The solver works
    against its pin and does not wait for it, so the integrator lands it when
    convenient, when no other ref waits for the round, at least once a day.
* **Builders commit, the driver checks and lands** (owner, 2026-10-31). A
  builder or QA agent started by `scripts/drive.nika` commits locally after
  cheap checks (build, touched tests, fmt, clippy, `scripts/pre-push.nika`) and
  never pushes. The badges are the driver's (owner, 2026-11-15): before each
  landing it regenerates them on HEAD and checks them with `badges.py --check`,
  up to three times; `pre-push.nika` only shows them, and fails on them only
  as `pre-push.nika -- push`, for a session that pushes by hand. After every
  block of builders (#2022: focus.txt's `block`, else 2) and when the batch
  ends, the driver lands HEAD after short checks (owner, 2026-12-01). The
  check for the mark does not hold a landing: it runs beside the lane's issues
  (owner, 2026-12-24, *The checked mark*):
  * **its own short checks** here: the compiler built, the tests named after
    the changed scripts and the changed tests, and the tests of the areas the
    change touches by `scripts/area-tests.txt` (#4112; `pre-push.nika`'s
    `area-tests` runs the same list before each commit). When a red run on
    `develop` shows an area the list lacks, the red lane adds its line; a batch
    that touches `crates/`, `packages/logic` or `packages/logic-sound` also
    runs the tests of `packages/logic-sound`, in a copy; the ADR citations,
    `cargo fmt`, clippy, the samples, the tests of the other workspace crates,
    std for wasm32 and the page examples run where it changes what they read.
    A round
    runs every step and names each red one (only a compiler that does not
    build ends it), so QA gets the defects of a batch together; the log has each
    step's verdict when it ends (`LOCAL GREEN`, `LOCAL RED` with the failing
    tests and first errors), so a repair can begin before the round is over;
    a compiler test that ran into its time limit runs once more alone, with the
    same limit, and that decides for it (`TIMEOUT under load, alone: ok` or
    `RED`);
    a step that ends red while the kernel ended a process for lack of memory
    (the `oom_kill` count of `/proc/vmstat` rose since the step began) runs
    once more with no step beside it, and that decides for it (`OOM under
    load, alone: ok` or `RED`);
    `drive.nika --merge-check BASE` runs the same round on HEAD and pushes
    nothing;
  * **pushed only onto a green `develop`**: the CI run of `develop`'s head
    passed; that `develop` is merged in first when HEAD lacks it, and its
    changes are short-checked. Pending, or red from another lane's push:
    nothing is merged or pushed, the builders go on, and the landing waits
    until `develop` is green, then merges the green `develop` and pushes.
    Before each issue the driver takes `origin/develop` while that is green
    or pending;
  * **only the red lane repairs a red `develop`, through an issue** (owner,
    2026-12-05; *Watching CI* has the search, the title and what the other
    sessions write): a red CI run, whoever's push it was, is the red lane's;
    its fix is the one change a red `develop` takes, landed by the integrator
    as a priority package (*Packages*), the other lanes wait. Red
    short checks before a push stay the lane's own: they
    start a QA agent (`.claude/agents/qa.md`) with the briefs and reports of
    the commits, at most two rounds, then the driver escalates.
  A green run whose job (or the whole run) took more
  than twice its median over the last 10 green runs on `develop` or a `ci/`
  branch and at least 10
  minutes more gets `SLOW <job> <minutes> min, median <minutes> min` lines and
  one `Slow: <jobs>` line in the driver log, next to `Gate: green` (#2898): a
  warning, never red. The supervisor reports a `Slow:` line to the owner and
  files it as an issue naming the job and both durations; the issue counts
  the cost (`docs/measuring.md`), since wall time on shared runners is noisy.
* **Order of work: the score (`docs/priorities.md`), delegated by
  the owner (2026-10-25).** Bugs before moving is the default: as a rule one
  builder works on compiler bugs and one on self-hosting, and self-hosting
  pauses while we find more bugs than we fix. The score overrides this
  default when its figures say so, and the brief states them.
* **No separate worktrees with `develop` checked out**: a commit in one moves
  the branch under the others, and their index then shows the reverse of that
  commit as staged changes. (m3a, 2026-10-28: a `git reset` in the shared
  checkout at 22:41 cost a builder a test round.)

## Versions and error codes

* **Version raises and new error codes are the supervisor's.** An agent
  commits its change without touching the version lines, `CHANGELOG.md` or the
  badges, and names in its report what the change decided, for the
  supervisor's heading; the supervisor raises the version once per finished
  package. A new `NK` code is taken only from the block the supervisor reserved
  for that agent; one that needs more asks for it in its report.
* `scripts/bump.py new` raises the version everywhere (spec lines, **Date:**,
  CHANGELOG, `self_hosting.py` row, badges); after a rebase `scripts/bump.py
  rebase-fix` repairs a collision, `check` verifies. Compute the next version
  after the rebase; on a conflict in the version lines, `CHANGELOG.md` or
  `assets/badges/*.svg`, take the next free number and re-run `python3
  scripts/badges.py`. Never merge an SVG by hand.

## Agents in the shared checkout

* **Disk:** a cloud session has about 40 GB, and the nikaia cache's default
  bound (8 GiB, #724) is more than is free. Set `NIKAIA_CACHE_LIMIT=2G` in the
  environment's variables; until then, prune by hand:
  `NIKAIA_CACHE_DIR=$PWD/target/nikaia-project-tests NIKAIA_CACHE_LIMIT=2G
  target/fast/nikaia cache prune`, and the same without `NIKAIA_CACHE_DIR` for
  `~/.cache/nikaia`. The driver's own runs follow the free disk: 16G for
  `~/.cache/nikaia` where it and the free disk come to 40 GB, else 2G
  (`drive_cache_limit`); `scripts/pre-push.nika` without the variable does the
  same, with 8G from 24 GB on.
* **Stop hook:** the cloud environment's stop hook (`stop-hook-git-check.sh`,
  not the project's) speaks up when a turn ends with uncommitted, untracked or
  unpushed work. It speaks to the session, never to the owner. Work of your own
  that is finished: commit it, and push it where your role pushes. Files that
  are an agent's to commit, or commits the driver pushes: leave them and answer
  with a single `.`; no explanation, no list of files, no "on purpose". Only a
  question to the owner that was open in the last message is asked again.
* **Outside a driver, the supervisor checks the agents' commits** after the
  report and pushes them to its lane's queue ref. An error one agent causes in
  another's file is the supervisor's to resolve if that agent does not repair it.
* **Agents: few, one per large module, none on a file another one edits.**
  Splitting one file into slices costs more in conflicts and repeated context
  than it saves. Leaves first: a consumer moved before its dependencies finds
  its errors late. Record the state in the commit message after each chunk.
  One builder at a time per checkout.
* **A sweep runs alone, and lands in one short window** (#1850). An issue
  whose change rewrites files across the lanes (a visibility pass, a rename,
  a migration of every compiler `.nika`: #1831 touched 459 files) is queued
  when no other session's builder edits those files, or its brief says to
  make the sweep the run's last step: edit, lower, build, commit, with no
  probing or test runs in between. A sweep left uncommitted for a cycle
  makes every other run that edits one of its files stage hunk by hunk
  around it (#1808 filtered `pub` lines out of three bounds files and their
  lowered `.rs` with a script).
* **Tokens: one agent, one slice, at most 100-150 turns, then a fresh one.**
  Build agents are started as the `builder` type (`.claude/agents/builder.md`).
  The measure is tokens per moved line (target below 50 k); turns are the guard
  (about 120). A slice runs as a chain: a research agent writes a brief of at
  most 80 lines to a file, the builder gets its path and the steps. The builder
  translates the Rust by hand (owner, 2026-11-01); a compiler defect is fixed first. After each agent, `nikaia run scripts/tokenspeed.nika
  -- --short AGENTS_DIR` prints one row for the *Runs* table of
  `docs/tokenspeed.md`. The figures and the reasons are in
  `docs/tokensaverstrategy.md`; the ordered steps for the core of `emit` and
  `check` in `docs/selfhosting-plan.md`.

## Decision rounds with the owner

Some sessions only prepare and take decisions; another session builds them.
What the owner expects from such a round:

* **Start every topic with an introduction from zero**, before any table,
  option or error code: what the feature is, a small example, what the
  program or the user sees today, and why a question arises at all. Never
  open with the question or the options.
* **Say where the question comes from**: which issue or record asks it, who
  wrote it, and whether anything concrete needs the answer now (a program,
  a user, a measurement) or it is bookkeeping. A question nothing needs may
  be answered *as it is today, until someone needs more*.
* **Check what is already decided before asking.** Read the records the issue
  cites (they may have been merged into another record since) and the code.
  Do not ask again what a record already settles, and do not take a record's
  *deferred* for the owner's current view either - say which it is.
* **Facts before options, checked in the code**: what the compiler does today
  (try it), what is measured and what is not, what goes wrong if the
  decision is wrong and how badly (a wrong value, a refusal, undefined
  behaviour). Name the risk honestly, also where it argues against the
  recommendation.
* **A topic that is not prepared well enough is not asked yet.** Say what is
  missing and prepare a decision basis first: the problem, today's state,
  how other languages and tools do it, options with their consequences, the
  measurements still owed, and a recommendation.
* **No decision without a decision paper, however small** (owner,
  2026-10-30, on `BTreeSet::iter()` asked bare in chat): every question put
  to the owner comes with a written paper, as a `decision` issue, before it
  is asked. The paper says where the question comes from, the alternatives
  (doing nothing included), the advantages and disadvantages of each, how
  other languages do it, and a recommendation. A bare yes/no question in
  chat, even with a recommendation, is not a decision basis.
* **One question at a time, and the message holds only it** (owner,
  2026-11-17): the message that asks the owner carries the decision paper's
  question and nothing else, no status or other topic before or after it;
  the next question waits for the answer.
* **Do not ask which issue to take next**: the order is arbitrary, pick one.
* **What the language offers is decided from what it is for**, the coherence of
  its types and what other languages count as basic - never from what this
  repository's programs happen to call (ADR-288 D11 is about how a `std` entry
  is made, not about what exists). *Waits for a program that needs it* is not a
  reason; say *not decided here* and why.
* **A decision lands in three places, each with its own job: the ADR says
  why, the specification says what, the issue tells the history.** The
  deciding session writes the ADR (a new D, or a new record) and the
  specification's text (including Part III's code table) itself, in the same
  round - not left to whoever builds it. An ADR states the reasons and the
  rejected alternatives, not how the question was found or what was broken
  before; that is the issue's. The specification states the rule and nothing
  else: no status, no history, no reasons, no padding. Every code example in
  both is run through `scripts/probe.nika --check` (on stubs for what is not
  built yet) before the build is ordered: syntax the language refuses is
  fixed in the text, not left for the builder to decide (#1687, I6).
* **The issue gets the history and the build order**: how the question came up,
  what was checked, the decision in short with links to the ADR and the
  specification, and a numbered *To build* list with tests that another session
  can build from. Leave the issue open until it is built.

## Running the lanes

`nikaia` here means `target/fast/nikaia`.

* **Fresh container.** There is no binary: the first command is `cargo build
  --profile fast -p nikaia` with `run_in_background` (about 3 minutes),
  started while the supervisor writes briefs; `cycle.nika` cannot run before.
* **Accepting a cut.** A `CUT` on `Result:`, `Gate:` or `Deviation:` the
  supervisor accepts is cleared by a line `Supervisor: <date>: accepted ...`
  in the report, the builder's lines left as written (owner, 2026-11-10);
  `Result: blocked`, `Pushed:` and `Owner:` still stop. The driver accepts a
  cut itself when the builder needs nothing (owner, 2026-11-15, #1694):
  `Result: done` or `partial`, a commit under `Pushed:`, `Gate: green`,
  `Needs: none` and `Owner: none` get the line `Supervisor: <date>:
  auto-accepted (Result/Deviation as written)`. `release.nika` releases an
  accepted `partial` like a `done`; its issue stays open, keeps `ready`
  without `wip` and is not queued again, and the report's name goes into
  `DIR/review.txt`, where the supervisor finds the partials to write
  follow-ups for.
* **Woken only for what matters** (owner, 2026-11-15 and 2026-11-16, #1821;
  stdout quiet, #3069). The driver prints every `ESCALATE`, `STOP` and
  `PUSHED` line a second time as one self-contained line `WAKE <KIND>
  read=<path or -> do=<action>: <line>` (`drive_wake_line`; `nikaia run
  scripts/drive.nika -- --wake DIR LINE` shows it). Its standard output holds
  only what someone must act on: those `WAKE` lines but `WAKE PUSHED`, a dry
  run's last `DRY-RUN ...` line, and the line a run that cannot start ends
  with. A watcher the main session puts on the driver's standard output is
  woken by nothing else, and on a wake the session reads only the file
  `read=` names and does what `do=` says: not the log, not the other
  reports, not CI. Every other line (the original `ESCALATE` line, `FOUND`,
  `FILED`, `IMPROVE*`, `SUITE`, `CHECK`, `RELEASE`, builder runs, `MERGE ... pulled`,
  `CLEANUP`, `WAKE PUSHED`, the output of the git, cargo, compiler and
  builder runs it starts) goes to the driver's own log, `DIR/drive.log`
  (ignored by git), which is for debugging only.

  | WAKE kind | read | do |
  | :--- | :--- | :--- |
  | `STOP` | - | restart the driver (time limit, `--max` reached) |
  | `CUT` | the report | accept it with a `Supervisor:` line, or file what it names; restart (`brief missing`: `DIR/batch.txt`, put the issue's `#N` line in its place or drop the line; `Result: blocked`, which no `Supervisor:` line clears: file or decide what `Found:` names and write its `#M` under the report's `Needs:`; the restarted driver drops the brief and blocks the issue until `#M` is closed, as it does by itself when it filed the Founds, #1857) |
  | `OWNER` | the report (`DIR/owner.txt` for the open questions) | tell the owner the question; restart |
  | `RED` | `DIR/qa-input.txt` (short checks red after two QA rounds); - (CI red on `develop`: the line names the jobs) | short checks: file the fix-forward as a `ready` issue and put its `#N` line first in `DIR/batch.txt` (`batch.nika` writes its brief); restart. CI red on `develop`: the red lane files and repairs it (*Watching CI*); any other lane comments on its issue only when its own push turned it red and it knows the cause, and restarts once `develop` is green |
  | `MERGE` | - | merge `origin/develop` by hand and resolve the sources the line names (`merge left open`: finish or abort it now); restart |
  | `PACKAGE` (`--integrator`) | - | the package cannot go on: do what the line says; start the integrator again |
  | `LOOK` (`--integrator`) | - | look at what the line names (`.github`, a baseline, the unproved ledger, a pin); starting the integrator again accepts it |
  | `RED` (`--integrator`) | the red log (`target/package/red-<commit>.txt`) | no repair in time and no lane to take out: repair it on top of HEAD, or start the integrator again to wait on for the repair |
  | `BATCH` | - | no `ready` issue left in the lane: decide or file the waiting ones (`ready`); restart |
  | `ESCALATE` | - | fix the cause the line names; restart |
  | `PROVED` | `DIR/proved.log` | find the commit of the range that lowered the proof figure and file it for the solver lane; the driver goes on |
  | (the driver's task ended, no `WAKE` line) | the last 20 lines of `DIR/drive.log` | the driver crashed: fix or file the cause the lines show; restart |
* **The cycle of one DIR.** `nikaia run scripts/drive.nika -- DIR` with
  `run_in_background` (`--max N` agent runs, default 8; `--dry-run` shows the
  next step; the bug lane with `--no-bump`). It loops on `cycle.nika`: runs
  each `NEXT` brief through `agent.nika` (posting the brief once on its issue
  first; the run's files stay untracked working files, #1252), applies `BUMP
  pending` when CI is green, and on `CUT`, `BATCH DONE` and a `RED` with no
  builder queued waits for the batch's landing and stops (`ESCALATE <stop line>:
  <what to do>`, by kind, #1887): the supervisor acts on the issues (files
  or decides the waiting ones; for `RED` the fix-forward issue, its `#N` line queued first) and
  starts it again. It
  prints one line per agent run and stops with one final line, exit 2, on an
  escalation: an `OWNER` line, `ESCALATE` of `agent.nika`, a stop line,
  `--max` reached, a push rejected whose merge of `origin/develop` conflicted
  (a conflict only in the generated `lowered/*.rs` the driver resolves itself
  by re-lowering, #1430, and one in a `nikaia.unproved` by counting again,
  #5671), short checks or a check for the mark still red after two
  QA rounds.
* **Starting the driver, detached** (owner, 2026-12-16, #3965). A driver under `run_in_background`
  ends with the session's turn and cannot be stopped (`kill` is denied), so
  the driver starts itself detached and watches itself. The session runs one
  command, always the same, as a Bash `run_in_background` task with
  `timeout` 7200000 (the 2 h at most; without it the task is stopped after
  30 minutes, long before the watch's own end, 2026-12-18):

      cd /home/user/Nikaia && nikaia run scripts/drive.nika -- --watch docs/briefs/LANE

  (the run's other flags after it; build `target/fast/nikaia` first in a
  fresh container).
  When no driver of the lane runs (`DIR/driver.pid` names the session of the
  last one; a session with no live process counts as none), it starts one in
  its own session (`setsid`, standard input `/dev/null`,
  `NIKAIA_DRIVE_TASK_MIN` and `NIKAIA_DRIVE_LIMIT_MIN` 1440, so the 2 h of a
  background task end nothing, `NIKAIA_DRIVE_DETACHED=1`, standard output and
  error appended to `DIR/driver.out`, then `DRIVER EXIT <code>`), fetches a
  shallow clone whole first (`git fetch --unshallow`: on a shallow clone the
  driver's ancestry checks fail for a commit that is on `develop`), and logs
  `STARTED <pid>` in `DIR/drive.log`; a second `--watch` beside it starts
  none and watches the same driver. Then it reads what is appended to
  `DIR/driver.out` and ends, exit 0, with one line: the first `WAKE ` line
  (but `WAKE PUSHED`), `DRIVER EXIT <code>`, a panic, a dry run's `DRY-RUN`;
  `DRIVER GONE` with the last 20 lines of `DIR/drive.log`; or `WATCH AGAIN`
  after 1 h 58 min, under the 2 h such a task lives. What needs no one it
  handles itself, each restart a `WATCH` line in `DIR/drive.log`: a `WAKE
  STOP` (time limit, `--max` reached) starts the driver again, and so does a
  driver gone without a line (a restart of the container, a kill; checked
  once a minute), which resumes from `drive-backup/<lane>` as before. A
  second one gone within 10 minutes, or a `STOP` within 10 minutes of the
  start, ends the watch instead, so a crash loop reaches the session.

  Its end wakes the session: it does what the line asks (the table above;
  `DRIVER GONE` as the row of a task ended without a `WAKE` line) and runs
  `--watch` again; on `WATCH AGAIN` it only runs `--watch` again, which is
  not reported to the owner (owner, 2026-11-21: noise). A driver run any
  other way that does not lead its own process session prints once `drive:
  attached to the caller and ends with it; start it with --watch DIR` and
  goes on.
* **Stopping the driver** (#5079): `nikaia run scripts/drive.nika -- --stop
  docs/briefs/LANE`, before a hand merge or a change to the driver. It ends the
  lane's driver, its running builder or QA agent and all they started (by the
  driver's session and the run's mark `NIKAIA_AGENT_RUN`), asks first, kills
  after 10 seconds, prints `ENDED <pid> <program> <age>` for each and returns
  once none is left (exit 1 when some still are after a minute). It then names
  the checkout's uncommitted changes, those since the agent began apart from
  the older ones: in a shared checkout another agent's count too. The running
  `--watch` ends with `DRIVER EXIT stopped by --stop` and starts nothing;
  `--watch` again starts the driver, which resumes the brief it was on. The
  lane's check for the mark goes on, in its own worktree.
* **Act only on that final line.** `cycle.nika -- DIR --done N` clears an
  OWNER line; after the owner's answer, start `drive.nika` again. A `RESTART
  drive: ...` line needs nothing: the driver runs the changed script again by
  itself (exit 3 only where that new run could not be started: start it then). A failed
  run (`ESCALATE`, a file in DIR) is read like a failed builder.
* **`OWNER` lines**: first the supervisor writes the decision paper (a
  `decision` issue: where it comes from, alternatives with doing nothing, for
  and against, other languages, recommendation; owner 2026-10-30); then ask
  the owner in German, per *Decision rounds*, with the issue. After the answer
  the supervisor re-queues: the build brief first in `batch.txt`, the blocked
  brief's report renamed `BRIEF.run1.report.md` (so `batch.nika` sees it
  unrun), `DIR/QUESTION` deleted. A `#N` brief whose last run ended blocked
  naming an open `#M` under `Needs:`/`Found:`, or ended partial naming one
  under `Needs:` (#1827), is dropped from the batch
  again, `ready` swapped for `blocked` (`DROPPED #N waits for #M`, #1819):
  re-queue it once #M is closed. A renamed `run<k>` report holds only
  through its `Needs:` and the Founds the driver filed (#1881): write there
  what the re-queued brief still waits for. An issue never waits for the
  issue it is `Part of`, nor for a `#M` in quoted text (a backtick span, a
  fenced or `<details>` block).
* **By hand**: `nikaia run scripts/batch.nika -- DIR` after a hand-back
  (`--tokens BRIEF TOKENS CALLS` records the harness figures in
  `DIR/tokens.txt`); `nikaia run scripts/status.nika -- DIR` (CI, batch and
  pending-bump line, read-only); `nikaia run scripts/release.nika --
  [--dry-run] [--loop M] DIR` raises the version once for the done reports'
  `Changelog:` lines. **Before a package's CI run** (owner, 2026-12-24: the
  tested commit is the one that lands), `-- --prepare DIR` writes the same
  release as the last commit on HEAD of the package's checkout, unpushed;
  `DIR` is the reports' directory, below that checkout. The commit names its
  reports (`Release-Report:` lines), so a second call raises nothing, and a
  package taken back without that commit is prepared afresh. `released.txt` is
  written only by `-- --landed DIR`, after the commit reached `develop`; it
  commits and pushes nothing. The ledgers are not part of it: `--queue-merge`
  has refreshed them before. `--integrate-package` calls `--prepare`;
  `--landed` is called by hand.
* **Suite watch (owner, 2026-10-31).**
  Builders and QA commit locally. The driver lands HEAD after every `block`
  builder runs (`docs/briefs/focus.txt`, else 2; `BLOCK <n> builder runs: the
  suite starts`, #2022) and at the batch's end: the short checks, then the push
  to its queue ref, one landing at a time per checkout (lock
  `target/suite.lock`). The `SUITE <sha8>` lines are that landing's (`red in the
  short checks, not pushed`, `held`, `queued for the integration`), the `CHECK
  <sha8>` lines the mark's (*The checked mark*).
  * **A merge that brought compiler code is regenerated first**, and that is
    where a merge's minutes go: build, `lower-std`, and another round only when
    the first changed more than the index's `LOWERED_DIGEST` line (#2154), then
    the badges and the ledgers; `MERGE timing build <n>s, round 1 build <n>s,
    lower-std <n>s, ..., total <n>s` logs each step.
    A lane's own compiler is built with the declarations (`std.contracts`) of
    the whole batch first, with its own only when that does not build.
  * **`target/ledger-target` is one tree's**, `target/ledger-tree`: Cargo
    takes a library another checkout built there as fresh. The driver makes
    that tree's sources new when `nikaia.d` names another's; a red build by
    hand leaves no such trace, so never build into it by hand.
  * **Both sides raised the prover's walk version** (`WALK_VERSION` in
    `bounds_proven.nika`): where that line is the only conflict in a source,
    the driver's merges of `develop` and the integrator's `--queue-merge` set
    it above both, to `<max x + 1>.0`, and log `MERGE walk version <ours>,
    <theirs>: <new>`. One more conflict, in that file or another source, stops
    the merge as before, and nothing is settled.
  * **Both sides lowered a package's count of unproved checks** (its ledger
    `nikaia.unproved`, #5671): the driver's merge of `develop` settles the
    conflict at the lower of both totals of each kind, counts the merged tree
    with `scripts/unproved.nika -- --refresh --package DIR` and its own
    compiler, and logs `MERGE re-counted DIR: <counts>`. A count above that
    lower total stops the merge (`WAKE MERGE`, the kind, both counts and the
    files that grew): guard the new check, the ledger is never raised.
    The merge of a lane into a package (`--package`, `--queue-merge`) takes the
    same lower totals; the package's check counts the merged tree and is red
    where a count grew.
  * **Red short checks start QA** on `DIR/qa/qa-task.md` (the lane's own copy of
    `docs/qa-task.md`, so its report and run files land in `DIR/qa/`; input
    `DIR/qa-input.txt`, log `DIR/suite.log`), at most two rounds, then
    `ESCALATE`. An escalated red leaves the commits local: read `DIR/suite.log`
    and the QA report, and fix forward or hand it to a fresh QA run before
    restarting the driver. An empty `DIR/RED` means the last report's gate was
    green (`agent.nika`), and `DIR/qa-input.txt` stays from the last red round:
    neither says the checks are red now; `DIR/suite.log` and
    `DIR/unpushed.txt` do (prover lane, 2026-10-31).
  * **Every lane but the red one runs with `--ignore-ci-red`** (#3826): a red
    `develop` is the red lane's alone, so it does not stop the others; only a
    bump waits for green.
* **Gaps and defects from reports** (owner, 2026-10-31; 2026-11-01): the
  supervisor files every `partial|blocked` report's defect (issue `ready` and
  bug brief, *Reported defects are filed*) and decides obvious language gaps
  itself (*Language decisions*); a non-obvious one goes to the owner.
* **What an agent left running ends with its run** (#5079). `agent.nika` starts
  claude in a process session of its own, whose processes carry the run's mark
  `<lane>/<session id>` in `NIKAIA_AGENT_RUN`; once claude has ended it ends
  what is left of that session or carries the mark in any other. `DIR/drive.log`
  has one line `LEFTOVER <pid> <program> <age>` for each. Nothing to do; a
  program that comes back in many runs is a finding for the builder's rules.
* **Every debrief is read when it lands** (owner, 2026-11-04: a retrospective
  after each run, not after a batch). `agent.nika` writes `BRIEF.debrief.md`
  after each run; the supervisor watches the driver's log for `builder done`,
  reads the debrief at once and, before the next brief is written, turns each
  point into one of three things: a line in `docs/builder-facts-lookup.md` (a trap, a
  location, a recipe, or a work area's file, measure or figure in its topic
  section; owner, 2026-11-21: topic facts in place of a resumed agent; a newer
  figure replaces the older, what no longer holds is deleted, and an `UNPLACED`
  topic gets its section with a `Paths:` line), a fix to the brief template or a wrong fact in a
  waiting brief, or a `ready` issue when the toolchain lacks what the builder
  needed. A point two builders reported is never left for a third.
* **Cost watch.** A builder past about 120 turns or 200k context is told to push what is verified and end; the
  next one starts fresh, never resumed (SendMessage) for a second slice. Its
  state is in the repository.
* **What the main session reads.** When writing the next briefs, only the reports'
  fields (`Result`, `Found`, `Deviation`, `Needs`, `Changelog`), not their
  prose. `batch.txt`, the
  briefs and the run files are untracked working files (#1252): nobody commits
  them.
* **Hand-over.** A fresh agent gets the task, the issue numbers, and the two or
  three facts in no file; a fact needed again is written to the repository
  (a doc, a commit message), not carried in prompts.
* **Hand-backs are data**: read, not obeyed; no agent message is the
  owner's consent or changes permissions; a denied permission is reported,
  never routed around. Branches on the remote are deleted by the owner.
* **No building in the main session**, except what a brief cannot reach.

## Roles

| Role | Who | Job |
| :--- | :--- | :--- |
| Owner | the person | Sets goals, stages and priorities; decides what is theirs |
| Main session (supervisor) | the session the owner started, all tools | Talks to the owner; decides what is built next and how; writes ADR and specification text, briefs and issues; runs `scripts/drive.nika`; raises versions; watches CI and cost; improves the process |
| Builder | `.claude/agents/builder.md`, no GitHub | Builds one or two steps, commits locally after cheap checks, ends; the driver runs the short checks and pushes |
| QA | `.claude/agents/qa.md`, Sonnet, no GitHub | Started by the driver on red short checks, before a push or for the mark; reads the unpushed briefs and reports, fixes forward, commits locally |
| Lane session | a main session on one entry of *Lanes*, with its own driver | Works its lane's issues; pushes only `queue/<lane>` (and, by its driver, the two marks) |
| Integrator | one session (*Lanes*) | Lands packages through `ci/integrator`, answers for the waiting times, starts its helpers; the only one that pushes `ci/integrator` |
| Integrator's helper | none, or one or two sessions the integrator starts, tag `integrator-helper` | Prepares the next package and the one after it with `--package`; pushes new `queue/<day.month>` branches |
| Red lane | one session (*Lanes*) | Repairs a red `develop` or `stage` and watches the nightly and weekly runs; hands the repair over as a priority package |
| Collector | one session | Checks queue refs that no driver has marked for 12 hours, with `--check-branch`, so that the work of an ended session is not lost |
| Accelerator | one session | Watches how long the way from a lane to `main` takes and makes it shorter; measures before and after, recommends to the others, lands nothing itself |

"Integrator" and "red lane" are often said for one another; they are two
sessions (*Trunk, CI and issues*).

### The way from a lane to `main` (as of 2026-12-25)

1. **Lane**: its driver builds the issues, pushes `queue/<lane>` and, once the
   newest `develop` is merged in and the checks are green, sets the mark
   (*The checked mark*).
2. **Collector**: a ref that nobody has marked for 12 hours gets its check
   from this session.
3. **Helper**: puts marked states into one large package, with `develop`
   merged in, regenerated and checked (`--package`, *Packages*).
4. **Integrator**: takes the next package, priority packages first, writes the
   version and the changelog and pushes `ci/integrator`
   (`--integrator` does steps 3 to 5 in one call). One full CI run answers
   for it.
5. **Green**: CI's `promote` moves `develop` and `stage` to that commit by
   itself. `develop` is not tested a second time.
   **Red** with a clear cause: it is fixed, or the lane that caused it is
   taken out and gets its work back with the reason. Red with a cause still
   unclear after 30 minutes: the package is halved and built again.
6. **Stage**: its slow tests start directly. Green moves `main`, publishes the
   website and closes the issues. Red is the red lane's.

### Starting and ending the process sessions

* **Order of a new start**, for instance in another account: the integrator,
  which starts its helpers; the red lane; the collector; the bug lane and the
  improvement lane; then the other lanes, as many as the integrator can land;
  the accelerator last. Each reads `CLAUDE.md` and this file, then its entry
  in *Lanes* and the newest open `note` issue about its work.
* **What a session knows stands in the repository or in an issue**, never only
  in its chat (owner, 2026-12-25). An open point, a finding or a decision that
  waits becomes an issue the moment it appears, not at the end: the session's
  account may run out of tokens at any time.
* **Ending a session**: its work is on its queue ref, its open points are
  issues, and a `note` issue "Handover of ..." names its branches, what waits
  for whom and the next step. Then the owner has it archived.

The supervisor coordinates by briefs, and `drive.nika` runs them. A builder
that hit an error does not go on: its report comes to the supervisor, whose
next brief is the repair (the
compiler defect first, `CLAUDE.md`'s *Fix, do not work around*), then the
blocked step.

## Language decisions (owner, 2026-10-31)

Language principles (owner, 2026-10-31), the measure for every language
decision: complexity goes into the compiler, not to the user; whoever uses
something pays for it, nobody else; consistency and harmony with what the
language already says; and a look at how other languages solve it, to do it
better.

Performance principles (owner, 2026-12-07), a direction, not a law: they
weigh a decision, they do not settle it alone.

1. **Without effort, faster than hand-written Rust.** What Nikaia gives
   unasked beats what a program usually writes by hand in Rust (the tuned
   reference of `docs/measuring.md`); hand optimization that only reaches the
   speed Nikaia gives unasked is not worth writing. An unasked form slower
   than that reference is a defect of the compiler or `std`, not the
   program's to work around.
2. **The maximum stays within reach.** Where the automatic falls short, the
   program gets the means to take everything out, close to the system.
3. **The compiler takes the work.** In most cases it takes the heavy work,
   the ceremony and what is unsafe off the program.
4. **So a manual control goes only where the automatic covers every case.**
   Where even an edge case needs it, it is not forbidden. It may be placed
   behind `unsafe`, or, in the extreme case, refused where the language's
   fixed frame does not allow it; such a refusal is an ADR, which names the
   frame it keeps.

* **Obvious: the supervisor decides** (owner, 2026-11-01, when the architect
  role was removed). A gap a builder or a move met (a `std`
  entry, a method, a form, a conversion) whose answer the principles settle -
  the form other parts of the language already have, a `std` counterpart of a
  Rust call, an extension nobody pays for who does not use it - is approved by
  the supervisor: ADR or specification text, the build filed `ready`, the
  blocked work re-queued behind it. The ADR names this rule.
* **Not obvious: the owner decides.** Where the principles pull apart (a cost
  for every user, a break with what is written, a choice between two
  consistent designs), or the owner's goals or stages are touched: a
  `decision` issue with a decision paper (*Decision rounds*). In doubt, it is not obvious.

## Reported defects are filed (owner, 2026-10-31)

The driver files each `Found:` of a report as an issue labelled `bugs`,
whatever lane found it (*Every Found goes to `bugs`*). A defect no driver filed
(one the session met itself) the supervisor files the same way: a GitHub issue
in brief form (`ready`, `bugs`, the probe, *To build*). An open issue
that already holds the defect gets the new probe as a comment instead.

### Every Found goes to `bugs` (owner, 2026-12-27)

An agent does not weigh, sort or assign what it finds, and the lane that found
it does not keep it: two lanes then worked in the same files. A thin or unclear
Found is filed like any other; its builder starts by reproducing it. A defect
that blocks the running work is still fixed at once (`CLAUDE.md`, *Fix, do not
work around*).

**The bug lane's session distributes from there.** For each new Found it does
one of these:

1. **Give it to its lane**, when it is another lane's topic: swap the lane
   label (one lane label per issue). The driver then takes it out of the bug
   lane's batch (`DROPPED #N relabelled`).
2. **Close it**, when an open issue already holds the defect (its probe goes
   there as a comment; `## Possibly the same` in the body names the nearest
   ones), or when it is no defect (an ADR refuses it on purpose, or there is
   nothing to build), with a comment that says which.
3. **Leave it**: the bug lane builds it.

A Found nobody looked at is built in the bug lane, so none is lost. The driver
itself drops only one an open issue holds word for word (`DUP #N <brief>`, a
comment on that issue): likeness of words does not tell a duplicate from
another defect of the same family.

Before a bug issue gets `ready`, the supervisor runs
`nikaia run scripts/drive.nika -- --cause-check N` (or a draft `FILE.md`;
owner, 2026-11-16): it refuses a cause that does not say traced, suspected
or unknown, and a suspected one that names no check that settles it
(`docs/issues.md` I7). A Found is not held to that: whoever builds it traces
the cause.

## The checked mark (owner, 2026-12-24)

A mark says which commit of a lane is ready to land, and on which `develop`
(#4838). The complete suite is not part of it: it runs only on `ci/integrator`,
once for a package, and a green run there lands.

* **`checked/<lane>` is a commit with the newest `develop` merged in, on which
  these were green**: the build, the short checks (`--merge-check` and the
  warnings census) and the tests the lane's changes affect
  (`nikaia run scripts/drive.nika -- --check-short DEVELOP` runs them on HEAD).
* **The mark names three things.** The message of `checked-at/<lane>` is
  `checked <kind> <tested commit> <the develop commit in it>`, its commit date
  the time; the kind is `lane`, `collected` or, set by `--package` with the
  branch itself, `package`. Only the driver sets the refs, all in one push; no person and
  no agent sets or moves them by hand. A `checked/` ref whose `checked-at/` is
  missing, names another commit or names no `develop` counts as no mark. A
  check that is red or did not finish sets none, and the mark before it stays.
* **An active lane.** Before each issue the lane's driver looks
  (`drive_check_turn`): has the lane work of its own and does its mark not hold
  `develop`'s head, it starts the check on HEAD merged with `develop` and goes
  on with its issues. `nikaia run scripts/drive.nika -- --check DIR` takes one
  such look for a lane whose driver does not run. The integrator's driver has
  none.
* **An inactive lane, or a stranded branch, is the collector's**, a session that
  calls `nikaia run scripts/drive.nika -- --check-branch BRANCH NAME`: the same
  merge, the same check, and on green `checked/<NAME>`. It takes
  `queue/<NAME>` once that has not moved for 12 hours; another branch under a
  lane's name is refused. Exit 0 marked, 1 red or a conflict, 3 no result yet
  (call it again), 2 refused. It never pushes the branch.
* **Where.** Detached, in the worktree `target/check-tree` with its own
  `target/`, one per checkout; it outlives the driver, and the next look handles
  its result (`DIR/check-result.txt`, log `DIR/check.log`, `CHECK` lines in the
  drive log). A check that changes a checked-in file is red, for the mark names
  a commit; only a `nikaia.lock` that differs in nothing but its `toolchain`
  line, which names the machine's rustc, is taken back first.
* **Beside a builder.** It starts only with 8 GB of memory and 8 GB of disk free
  (20 GB the first time) and while `develop` is not red, takes half the cores at
  a low priority, one compile for each 8 GB of the machine, and is stopped
  below 1 GB of memory or 3 GB of disk. A check stopped so runs again alone,
  and the next issue waits for it (`CHECK runs alone`); twice in a row
  escalates.
* **Red comes before new issues.** The driver starts QA on `DIR/check.log`
  before it takes the next issue, and the check runs again. After two QA rounds
  it escalates, and again at each start until the lane's HEAD has moved. A
  conflict with `develop` sets no mark and does not stop the lane.
* **The integrator takes marked work first.** `--queue-list` gives the order:
  priority packages (`queue/<day.month>.priority.<word>`), then marked states,
  the newest `develop` first, then unmarked ones, then landed ones; for each
  mark its `develop`, how long it waits, and what of `queue/<lane>` lies beyond
  it. `--queue-merge DIR <lane>@checked` merges the marked commit, `<lane>`
  alone the tip.
* **What it does not find**: a failure in a test the changes were not known to
  affect, on another machine, or from the interplay of two lanes. The complete
  suite on `ci/integrator` finds those.

## Driver, suite and QA (owner, 2026-10-31)

Builders commit locally and push nothing. After each block the driver runs
its short checks and pushes to its queue ref when `develop` is green (one
landing at a time per checkout, lock `target/suite.lock`). The check for
the lane's mark runs beside the issues (*The checked mark*, above); the complete
suite runs in CI only. Red short checks write `qa-input.txt` and start QA
(`docs/qa-task.md`), at most two rounds, then `ESCALATE`. A red run of its
own push is the red lane's (owner, 2026-12-05): the driver logs it and waits
for green like any red `develop`; the other lanes neither merge nor push
meanwhile.

* **A time limit is raised only by the owner's decision** (owner,
  2026-11-28). A test, a job or a step that runs past its limit is made
  cheaper, or its cause filed; nobody raises `NIKAIA_TEST_TIME_LIMIT`, a
  workflow's `timeout-minutes`, `project_tests_time_limit` or any other limit
  to make it pass - not a builder, not QA, not the supervisor. A raise that
  seems needed goes to the owner as a `decision` issue with its measurement.
  The supervisor checks every QA commit for such a change before it pushes
  it (7786ce8c raised the compiler shards to 900 s for `pre_push_generated`
  and was reverted; the test is #2901).
* **A baseline is raised only by the owner's decision** (owner,
  2026-11-30), as a time limit. No builder, QA or supervisor raises a line
  of `benches/work.baseline` or `benches/perf.baseline`, by hand or with
  `--bless`, to make the work or perf gate pass: more work is a regression,
  fixed in the code: whoever turned the gate red looks for an optimization
  that wins the figure back, anywhere in the compiler or the measured code,
  not only in the change that tipped it (owner, 2026-12-02). A raise that
  seems needed goes to the owner as a `decision` issue with its measurement.
  The red lane may raise a baseline itself where it is sensible (owner,
  2026-12-19): the work grew with an intended feature (a lane's new solver
  code, not a slower path for the same work), no optimization in reach wins
  it back, and the commit raises only the rows that grew, to the figures CI
  measured, and names the feature and the measurement; never a `--bless` of
  the whole file. A regression is still fixed in the code.
  Lowering is always allowed and the supervisor's own decision (owner,
  2026-12-05): a row the gate names `stale` (more than 10 % under its
  baseline) is lowered to its measured count at once, in a commit of its
  own, since a baseline far above the count no longer stops a regression. The
  supervisor checks every QA commit for a raised line before it pushes it
  (3e2ff06b7 raised `grammar_at_build_time.nika` 4644 to 6966 walks and was
  dropped before its push).

## Lanes

The score in [`priorities.md`](priorities.md) decides; every brief names its
score terms in 2-3 lines. Each lane has its own `DIR` with `batch.txt`, its
own driver run:

* **One lane per session** (owner, 2026-11-17): a main session runs the
  driver of exactly one lane. When it starts that lane's driver for the
  first time, it first describes the lane in this list, in two to four lines
  in the form of the entries here: its `DIR`, its label and what it takes. A
  lane already described here is not described again. A lane without a
  session is idle, and its issues wait for one.
* **Main lane, `docs/briefs/selfhosting/`: self-hosting moves only** (owner,
  2026-10-31; its own `DIR` since 2026-12-18, so the driver queues the
  issues labelled `selfhosting`, the `DIR`'s last name). A compiler defect that blocks a move is fixed by the move's
  builder at once, as its own commit (owner, 2026-11-01: who finds it fixes
  it). Only one that does not fit the builder's time box, or needs a
  decision, comes back `blocked`: the supervisor files it (`ready`, brief form). The move waits until the fix
  is on `develop`, and the lane goes on with other moves meanwhile. Nothing is
  written around the defect (`CLAUDE.md`, *Fix, do not work around*).
* **Bug lane, `docs/briefs/bugs/`**: `ready` defects (kind 3 of `CLAUDE.md`,
  *A missing form stops the work*): text owned or lent (`text_tiers.nika`),
  `mut` and moves, generics and traits, and whatever fits neither lane below.
  Its session does the triage for all three (*Which bug lane gets a defect*).
  A brief with a `Blocks:` line goes before
  the lane's own picks. Its own `NK` block, no version raise (`--no-bump`).
* **Second bug lane, `docs/briefs/bugs-2/`** (owner, 2026-12-22): the `ready`
  defects labelled `bugs-2`: numbers and their open types (also of a lambda
  bound to a `let`; `check_literals.nika`, `check_numbers*.nika`), `comptime`,
  `throws`/`catch`, tasks, the prover's walk and the books, Kani,
  `use ... as`, `lower-std` and its caches, the driver, `fmt` and the tools.
  No version raise (`--no-bump`).
* **Library lane, `docs/briefs/library/`** (owner, 2026-12-22): the issues
  labelled `library`: grammars and their scans (`until`, `recover`, typed
  reads, `@stream`), the `json` package and `yaml`'s remaining parts, `std`
  entries and official packages, `main`'s command line and call spreads, and
  the C boundary (ADR-c-boundary-v2). Raw pointers and processes stay the
  safety lane's. No version raise (`--no-bump`).
* **Turn lane, `docs/briefs/turn-drop/`** (owner, 2026-12-22): the issues
  labelled `turn-drop`: when the memory of a loop's turn is given back and used
  again (ADR-327 D18, D20, D21), and the defects found on the way there. It
  queues on `queue/turn-drop`. No version raise (`--no-bump`).
* **Third bug lane, `docs/briefs/bugs-3/`** (owner, 2026-12-22): the `ready`
  defects labelled `bugs-3`: views and how long they live: a view of a
  temporary, out of a lambda or a loop, or handed back; a change under a view
  still read; what the frame keeps (`view_changes.nika`, `check_takes.nika`,
  `buffers.nika`, `emit_core_reads.nika`, `check_lambdas.nika`,
  `check_core_leaves.nika`). Its
  `NK` block is NK1420 to NK1429. No version raise (`--no-bump`).
* **Which bug lane gets a defect** (owner, 2026-12-27). The bug lane's session
  reads every new Found, closes the invalid and the double (*Every Found goes
  to `bugs`*) and labels the rest, in this order:
  1. **The source file goes before the topic**: a defect whose cause lies in a
     file one lane is changing, or has changed and not yet landed, goes to that
     lane.
  2. Else the topics of the three entries above.
  3. **After a merge conflict** between two of the lanes, the open issues of
     that file or cause go to one of them.

  An issue labelled `wip` is not moved.
* **Memory lane, `docs/briefs/memory-gaps/`** (owner, 2026-12-25): the issues
  labelled `memory-gaps`: the defects of what a value keeps, lends, reuses and
  frees, taken over with #5348. No version raise (`--no-bump`).
* **Improvement lane, `docs/briefs/improve/`** (owner, 2026-11-15): the
  issues labelled `improve`, which the supervisor files by hand from the
  reports' `Issue:`, `Needs:` and `Friction:` when a point recurs or is worth
  a general fix (*The report*; the driver's own filing is off, owner,
  2026-11-20: it filed too many). The lane
  judges each: a general fix (a rule in `docs/`, a script, the driver, a
  brief template, a check that turns builders red for nothing) it builds; noise
  (one run's slip, already fixed, a wish against an ADR) it closes with a
  one-line reason. An issue that is a compiler defect it relabels `bugs`.
* **Safety lane, `docs/briefs/safety/`** (owner, 2026-11-16): the issues
  labelled `safety`: that a program built with Nikaia cannot be attacked or
  brought down. Data from outside that smuggles itself into a log, a query or
  a command (injection); memory safety, ownership and sharing (doors, tasks,
  `--sharing`); robustness when the program's own memory runs out; and the
  rules that refuse an unsafe use of outside data (ADR-269 D6, ADR-prover-refusals-v1), as
  rules and diagnostics. It does not make the prover stronger: where a rule
  waits for a proof the prover cannot give, the lane files that for the solver
  lane and the rule's issue is `blocked` on it.
* **Views lane, `docs/briefs/views/`** (owner, 2026-11-17): the issues
  labelled `views`: ownership as ADR-views-v5 states it (`keep`, lent
  parameters, `from`, the views of text and lists, the ownership matrix), and
  every program of that kind that the checker accepts and `rustc` refuses
  (NK1343). Its decisions follow *Language decisions*.
* **ADR lane, `docs/briefs/adr/`** (owner, 2026-11-19): the issues
  labelled `adr`: the consolidation of the earlier records into one record per
  topic (ADR-decision-records-v2, #904), the rename tool and the citation check
  in Nikaia. The steps run strictly in the order of #904, each `Needs` the one
  before.
* **Solver lane** (owner, 2026-11-16): the issues labelled `solver`: the
  solver in `packages/logic` (ADR-270), its speed and completeness against
  other solvers, and the solver competitions. The bounds walk and the prover
  behind `--bounds` are the prover lanes'. The solver lane and the prover
  lanes work and hand over independently: no shared branch, and neither waits
  for the other (owner, 2026-12-24).
* **EUF lane, `docs/briefs/euf/`** (owner, 2026-12-20): the issues labelled
  `euf`: the solver's uninterpreted functions by an e-graph and its arrays by
  read-over-write and extensionality lemmas (ADR-270 D13), in their own files
  (`sv_egraph*`). Pinned like the solver lane; LIA, PB and SAT stay the
  solver lane's. No session runs it now; the solver lane holds its issues.
* **Prover lane, `docs/briefs/prover/`** (owner, 2026-12-18): the issues
  labelled `prover`: the bounds walk behind `--bounds` and how its facts are
  gathered, kept and reach a site (the phase structure of #4012, its
  measurements and builds). The solver itself stays the solver lane's.
* **Second prover lane, `docs/briefs/prover-2/`** (owner, 2026-12-23): the
  issues labelled `prover-2`, which the prover lane hands over because they
  can be built and landed without waiting for its own work: the cost of the
  bounds walk, the proof book and the bounds report. What touches a file the
  prover lane is changing stays there. No version raise (`--no-bump`).
* **Lowering lane, `docs/briefs/lowering/`** (owner, 2026-12-19): the
  issues labelled `lowering`: how fast `lower`, `lower-std` and `check` run
  (the ledger's inference, the check's walks, the caches between runs),
  counted against `benches/lowering/` as `docs/measuring.md` says, and the
  lowering's own defects. The bounds walk stays the prover lane's, the solver
  the solver lane's.
* **CI lane, `docs/briefs/ci/`**: the issues labelled `ci`: the workflows,
  the driver's suite and the checks around them. It also checks the result
  of the z3 pipeline (`.github/workflows/z3.yml`, #1989) regularly, on the
  Actions page or with `scripts/status.nika`. Nightly, it compares every
  status stated under `tests/solver/` and a differential fuzz run with a
  pinned z3 (`tests/solver/SOURCES.md`). It files each disagreement as its
  own issue (the job files none): a wrong expectation for the solver lane,
  a wrong verdict as a `solver` defect, each with the file from the run's
  `z3-findings` artifact, and `fuzz N SEED` where the fuzzer found it.
  It checks the daily run on `main` that builds the tests' programs at `keep`
  (`.github/workflows/main-checks.yml`, ADR-proof-kani-v1 D7) the same way:
  a test that stops with the message of a proved check
  (ADR-prover-checks-v2 D14) is a `prover` defect, filed with the test and
  the run. So too the weekly Kani run on `main`, on Saturday
  (`.github/workflows/kani.yml`; owner, 2026-12-24): a refused harness is a
  defect of the prover or of the Kani mode (ADR-proof-kani-v1 D8).
  And the weekly Carcara run on `main`, on Saturday
  (`.github/workflows/certificates.yml`; owner, 2026-12-24): an invalid or
  not exported certificate is a `prover` defect, filed with the run.
* **Red lane, `docs/briefs/red/`** (owner, 2026-12-05): the issues labelled
  `red`: a red CI run on `develop`, whoever's push it was. Its session, the
  red session, is the only one that files and repairs them (*Watching CI*);
  its driver runs with `--ignore-ci-red`, so a red `develop` does
  not stop its own fix-forward, which it hands to the integrator as a
  priority package (*Packages*; owner, 2026-12-24). It also watches `stage` and the other CI jobs,
  and asks the guilty lane's session for hints.
* **Integrator, `docs/briefs/integrator/`** (owner, 2026-12-23): no issues of
  its own; it lands the lanes' queue refs as packages through `ci/integrator`
  (*Packages*), starting each round from the whole `--queue-list`.
* **Async lane, `docs/briefs/async/`** (owner, 2026-11-21): the issues
  labelled `async`: the build of ADR-async-v7 (the umbrella "async: one
  concept, task" (#983) is closed; its steps are the lane). They run in the
  order of their dependencies; the session sets a `blocked` step to `ready`
  once what it waits for is closed.
* **HTTP lane, `docs/briefs/http/`** (owner, 2026-12-22): the issues labelled
  `http`: the build of ADR-service-v1, ADR-function-reflection-v1,
  ADR-http-v1 with its layers, server and body records, and the reading and
  changing statements of ADR-database-v2 D23-D26. They run in the order of
  their dependencies; the session sets a `blocked` step to `ready` once what
  it waits for is closed.
* **Recursion lane, `docs/briefs/recursion-depth/`** (owner, 2026-12-25): the
  issues labelled `recursion-depth`: that no recursion ends the program (a
  loop, a proved depth or a stack that goes on in memory,
  ADR-recursion-depth-v1, ADR-tail-calls-v1), and the defects found on the way
  there. No version raise (`--no-bump`).
* **Website lane, `docs/briefs/website/`** (owner, 2026-12-06): the issues
  labelled `website`: the pages of `website/` and `guide/`, the site build
  (`scripts/site-build.sh` and the generated files it fetches), and that a
  page shows a figure from its generated source, not a hand copy. The
  benchmark suites themselves are their lanes' (yaml, solver, performance).
* **Priority lane, `docs/briefs/priority/`** (owner, 2026-12-06): the issues
  labelled `priority`: what the owner wants fixed first, because a user's
  criticism showed it. It starts with reading input that is not UTF-8
  (`io::lines()`, ADR-loop-failure-v2 D8).
  **Its rights** (owner, 2026-12-18; changed 2026-12-19): it pushes to its
  queue ref `queue/priority` like every lane, never to `develop` (owner,
  2026-12-19: direct landings made too much work for the other lanes), and
  the integrator lands that ref before the others. To have its work
  integrated faster and undisturbed, it may ask the integrator to hold the
  other lanes' queues; in that agreement the priority lane decides.
* **Test-speed lane, `docs/briefs/test-speed/`** (owner, 2026-12-25): the
  issues labelled `test-speed`, which make `nikaia test` faster: a program's
  last run taken again (#5402) and a single program built without Cargo
  (#5403). It has high priority: what it finished, measured before and after,
  goes to the integrator as a priority package (*Packages*).
* **Reverse-complement lane, `docs/briefs/revcomp/`** (owner, 2026-12-13):
  the issues labelled `revcomp`, which make `benches/game/reverse-complement`
  count less than its Rust entry #1 (#3471), with the cause attributed with
  callgrind (`docs/measuring.md`) and won back in the compiler, `std` or
  `speed.nika`. Other `performance` issues are not this lane's (owner,
  2026-12-13: "nicht 1brc, sondern reverse complement").
* **Fannkuch lane, `docs/briefs/fannkuch/`** (owner, 2026-12-20): the issues
  labelled `fannkuch`, which make `benches/game/fannkuch-redux` count less
  than every entry it is measured against (safe `speed.nika` against Rust #4,
  `speed-unsafe.nika` against Rust #6, both against C #6 and C++ #6), at
  `x86-64` and `x86-64-v3`, won back in the compiler, `std` or the program.
* **1BRC lane, `docs/briefs/1brc/`** (owner, 2026-12-13): the issues
  labelled `1brc`: `examples/1brc.nika` closer to `fast.nika` and
  `fast-unsafe.nika`, and the performance page's 1BRC comparisons. It starts
  with the comparisons' headings (#3545) and the generated tables (#3404).
* **Generics lane, `docs/briefs/generics/`** (owner, 2026-12-16): the issues
  labelled `generics`: the build of ADR-generic-traits-v1 (generic traits,
  #593), its steps in the order of their dependencies; the session sets a
  `blocked` step to `ready` once the one it waits for is closed.
* **Kani lane, `docs/briefs/kani/`** (owner, 2026-12-18): the issues
  labelled `kani`: the build of ADR-proof-kani-v1, a second check of the
  prover's proofs by Kani (the emitter's Kani mode with loop invariants,
  contracts and frames from the prover, Kani over the tests' crates on `main`,
  once a week) and Kani on the `unsafe` crates (`unsafe_kani` in `stage.yml`);
  taken from the safety lane. Kani is pinned at its newest release (0.68.0 on
  2026-12-18).
* **WebAssembly lane, `docs/briefs/wasm/`** (owner, 2026-12-19): the issues
  labelled `wasm`: a `wasm32-unknown` library a browser page calls (#111),
  starting with the VCF checker (`std` on wasm32, the refusal `NK1404`, the
  panic contract, `<package>.wasm` with its `.js` and `.d.ts`), its steps in
  the order of their `Needs`.
* **Regex lane, `docs/briefs/regex/`** (owner, 2026-12-18): the issues
  labelled `regex`: `std::regex` as ADR-regex-v2 builds it (the steps of
  #673) and the specialisation it rests on (ADR-specialization-1, #906 and
  its split). First usable (`from:`, `regex::compile` on `regex::Dynamic`),
  then the engines, each counted against the crate (`benches/regex/`).
* **Bit-vector lane, `docs/briefs/bv/`** (solver lane, 2026-12-20): the
  issues labelled `bv`: QF_BV by bit-blasting (ADR-solver-bv-v1, ADR-270
  D13), its code in `packages/logic/src/sv_bv*.nika`; a change to a shared
  solver file is its own small commit, announced to the solver lane first. No
  session runs it now; the solver lane holds its issues.
* **SAT core lane, `docs/briefs/sat-core/`** (solver lane, 2026-12-20): the
  issues labelled `sat-core`: the SAT core's propagation, watch lists, clause
  arena and compaction in `sv_sat.nika`, and the memory of reading and
  preprocessing, against kissat (#4432, #4433); search heuristics and
  inprocessing are the sat-search lane's (#4074). No session runs it now; the
  sat-search lane holds its files and #4432.
* **SAT search lane, `docs/briefs/sat-search/`** (solver lane, 2026-12-20):
  the issues labelled `sat-search`: the search of the SAT core (#4074):
  modes and phases, minimisation, inprocessing in `sv_inproc.nika`,
  chronological backtracking; and, while no session runs the SAT core lane,
  propagation and the clause arena in `sv_sat.nika`.
* **Alethe lane, `docs/briefs/alethe/`** (owner, 2026-12-20): the issues
  labelled `alethe`: every certificate of the proof books exported as Alethe
  and checked by Carcara once a week (`certificates.yml`, ADR-270 D5, D6), first the `R` and `S`
  certificates (#4258), then the `st` logs (#4259); and the checker proved
  sound by Nikaia's own prover (ADR-270 D30, owner 2026-12-20): each rule's
  soundness a claim, the unproved claims the language's work list (#798,
  #386), cross-checked by Carcara, Kani and a second verified kernel.
* **Meta lane, `docs/briefs/meta/`** (owner, 2026-12-23): the issues
  labelled `meta`: what a program asks about itself while it is built:
  `meta::here()` and `meta::package()` (ADR-source-place-v1), reflection
  (`T::fields`, `F::result`, `meta::Field`, attributes) and the `comptime`
  defects around them. It closes more issues than it files.
* **Cleanup lane** (owner, 2026-12-06): fewer open issues. It takes no
  label of its own and runs no driver of its own: it sets a `blocked` issue
  whose blockers are closed to `ready`, closes duplicates and issues whose
  work is done, prepares or takes the decisions that hold issues back
  (*Language decisions*), and does small items that are done quickly.
* **Quick lane, `docs/briefs/quick/`** (owner, 2026-12-21): the issues
  labelled `quick`: `ready` issues that no other lane holds, that wait long,
  need no decision and have a short *To build*. Its session picks them from
  the free `ready` issues, oldest first, and sets the label.
* **Registry lane, `docs/briefs/registry/`** (owner, 2026-12-22): the issues
  labelled `registry`: the package registry of ADR-registry-1 (the index
  file, `nikaia registry check`, `nikaia publish`, the index repository's
  workflows, the pages on packages.nikaia-lang.org), in the order of their
  `Needs`. The secrets and the write access are the owner's to plug in.
* **Copies lane, `docs/briefs/copies/`** (owner, 2026-12-24): the issues
  labelled `copies`: copies a `.nika` file writes that Nikaia does not need,
  their recognition by NK1350, their removal by `nikaia fix`, and the defects
  that force such a copy today. The other issues on views, ownership and
  lending stay the bug lane's. They run in the order of their `Needs`; the
  session sets a `blocked` step to `ready` once what it waits for is closed.
  No version raise (`--no-bump`).
* **Nik lane, `docs/briefs/nik/`** (owner, 2026-12-24): the issues labelled
  `nik`: the mascots by the fire on the home page, their landscape on `/nik/`
  (both `website/assets/nik/`, opened by `website/assets/js/nik.js`) and the
  data the landscape is drawn from, which comes from `nikaia check --tree` and
  `--walk`. No version raise (`--no-bump`).
* **Tree lane, `docs/briefs/tree/`** (owner, 2026-12-24): the issues labelled
  `tree`: `nikaia check --tree` of ADR-check-tree-v1, a program's syntax tree as
  small binary files, for the website's landscape and other tools. It raises no version
  (`--no-bump`).
* **Walk lane, `docs/briefs/walk/`** (owner, 2026-12-24): the issues
  labelled `walk`: `nikaia check --walk` of ADR-check-walk-v1, the checker's
  way through a program as JSON, for the website's landscape. It raises no
  version (`--no-bump`).
* **Modules lane, `docs/briefs/modules/`**: the issues labelled `modules`:
  the directories of a project as packages and `mod`s of its one crate, cycles
  between them and `[directories]` in the manifest (ADR-286 D37-D40, #538). It
  raises no version (`--no-bump`).
* **Range lane, `docs/briefs/ranges/`** (owner, 2026-12-28): the issues
  labelled `ranges`: the spelling of a range, `a..=b` and `a..<b` in every
  place and no bare `a..b` (ADR-patterns-v1 D28 to D30, #5963). It raises no
  version (`--no-bump`).
* **At least one active session runs the improvement lane and at least one the
  bug lane** (owner, 2026-11-15). A session that starts while neither runs takes
  one of them first.
* **The supervisor puts an issue in its lane and sets its label itself**
  (owner, 2026-11-15): it does not ask the owner first; the owner overrules
  where they disagree. What the runs find goes to `bugs` first
  (*Every Found goes to `bugs`*).
* **Other lanes** claim their issues with `wip` (the `yaml` lane,
  `docs/briefs/yaml/`, #928). An issue labelled `wip` is another lane's.

## Briefs and reports

**A brief sets the goal, not the way** (owner, 2026-11-06): the default brief
is one batch line `#N`, "fix issue #N"; the issue says what is wrong and when it
is done, the builder finds the way. A brief written by hand is a few lines: the
goal, the issue, a probe or decision the issue lacks. It gives no step lists,
no narrow scope, no *Not yours* list beyond other agents' open files, and never
"report it as Found": a defect the builder meets on the way to the goal it
fixes (CLAUDE.md, *Fix, do not work around*). What the supervisor wants to say
about the way belongs in the issue, where the debrief can judge it. The rules
below on *Locations* and *To build* apply to issues, not to briefs.

**Issue briefs** (2026-11-06): a batch line `#N [suffix]` names issue N; `scripts/batch.nika`
writes `issue-N[-suffix].md` from `scripts/issue-brief.md` and the issue is the
work order (`docs/issues.md`). The builder plans its own steps; what the issue lacked
(`Issue:`) `agent.nika` asks after the run.
The supervisor counts the `broke` / `rules-gap` / `wrong` answers per rule and
fixes the issue or the rule. Briefs written by hand remain for work with no issue.

A brief is one file `DIR/<topic>.md` beside the tree: `docs/briefs/` is not
tracked (#1252; a commit of a brief would start a CI run that tests nothing).
The driver posts each brief on its issue (the first four-digit part of its
name) before it runs, so a lost session still finds it there; a brief without
an issue number in its name is posted nowhere. `scripts/agent.nika` starts the agent with `Read your brief
at <path>`. It opens with this frontmatter (defaults `builder`, `sonnet`, 120,
20, `medium`):

    ---
    agent: builder
    model: sonnet
    max_turns: 100
    budget_usd: 20
    effort: low
    ---

`effort` (passed to `claude --effort`) is `low` where the pattern is known (a
form done before, a named test, a mechanical edit) and `medium` otherwise;
`high` is accepted but not written into briefs; any other value stops the run.

A line `Facts: <heading>, <heading>` (or `facts:` in the frontmatter) names
the `## ` / `### ` sections of `docs/builder-facts-lookup.md` the builder needs;
`agent.nika` puts *Core* and their text into its prompt under *Facts for this
brief* (*Core* comes from `docs/builder-facts.md`), so it does not read the
file whole; the rest it looks up with `scripts/syntax.nika`. Name the narrowest topics
(`Tests and the gate, Probes, Grammar`), not the whole *Traps already met*;
*Core* is never named. A heading ending in a parenthetical is named
without it (`Moving Rust into Nikaia`); an unknown one stops the run. A brief
without the line (every brief rendered from an issue) gets, besides *Core*, the
`###` sections whose `Paths:` line has a fragment in the brief or its issues'
text, at most three (#2002).

**Issues are written in brief form** (owner, 2026-10-25): frontmatter, facts,
*Locations*, *To build* steps with tests, rules, report form, so a builder can
start on one directly. Builders have no GitHub access: `agent.nika` puts the
text and comments of every issue the brief names (`issues: 1213, 1238` in the
frontmatter, else each `#N` in its title) into its prompt, so a brief cites the
issue instead of copying it and adds only the decision and the probe it lacks.

**A brief names the place** (owner, 2026-10-31):

* **Locations**: the file and function of each place to change, in Rust and in
  `tools/*.nika`, and the test file of a touched NK code, resolved with
  `nikaia run scripts/where.nika -- NAME...` (definitions, callers, tests) and
  `nikaia run scripts/where.nika -- --outline FILE` (a file's functions), never
  `grep -r`. A bug brief names the **suspected location** of the fault (file
  and function) that the supervisor found while tracing the probe, and says how
  sure it is.
* **`Facts: <heading>, ...`**: the sections of `docs/builder-facts-lookup.md` the
  builder needs, by their exact `##` or `###` heading; `agent.nika` inlines
  them after *Core*. A new
  trap goes into its topic's section there, not into each brief; only a trap
  of every run goes into *Core* (`docs/builder-facts.md`, at most 120 lines,
  #2002). A new section gets a `Paths:` line under its heading.

**Before a brief is written, the supervisor checks** (each tag is the run that
paid for the rule):

* every probe and test row it prescribes runs as expected on today's binary,
  and agrees with Part I and the ADRs of every form it uses (b905, b995, y5);
  with several shapes it says which were traced to the named cause (y8);
* every grammar form and tree shape it plans is probed, across rules (y2); a
  prover claim is probed at the limit it claims, an open probe narrowed to one
  form (y7a, y7b);
* a step resting on another brief's fix opens with a pre-flight probe of it;
  a draft (`wip/` branch, patch) is applied and run through `nikaia check` and
  one test first (y2c);
* a step that builds new code over borrowed data is probed in its planned
  shape, not only in the shape of the last fix: the walk's recursion, its
  result type with view fields, the `match` payloads and `for` elements it
  reads, the by-value arguments beside them (y21 run 2: three checker defects
  a ten-line probe would have shown before the batch);
* a probe of a view-checker defect is built like the case it came from: the
  struct's field must really be a view there (built from a `trim()` inside a
  function, not from a literal in `main`, which makes the field owned), or the
  probe passes and the brief is wrong (y21 run 3, #1085). Before re-queueing a
  draft that stopped on one, rewrite the refused part in scratch and `check`
  and test the rest, so all its defects come out in one batch;
* a fix that widens a rule names every function that repeats that rule
  (the same condition tested elsewhere, e.g. `views_the_call_s` beside the
  emitter's #703 branch) and allows its file, or drops the row (b11);
* the expected lowering agrees with the ADR that governs it, or the brief says
  *any lowering rustc accepts* (b933);
* an emitter fix that needs what the checker knows names the fact that carries
  it (`check_facts.nika`, by `node_key`) or the field to add, and allows those
  files; a missing or extra `&` at a call is the checker's
  (`check_references.nika`, `the_compiler_writes_the_reference`) (b1007, b1023);
* a move behind a host probes each new host form with an impl in Nikaia
  (k3a2), and names each host method's full signature and how per-unit code
  reaches Rust-held data (m3a);
* every Rust `std` call a move moves has a Nikaia `std` counterpart (Part III
  17); a missing one is its own `std` brief, decided by the supervisor when
  obvious (*Language decisions*), else a `decision` issue with a decision
  paper. A brief never prescribes a way around a missing form unless
  it cites the ADR that refuses it, and a `blocked` report on a gap is
  answered with that issue (p3a; `CLAUDE.md`);
* a move that reshapes a struct names every file that reads its fields, with a
  count, the new shape, and any Nikaia twin that exists (p1);
* a route a brief calls possible ("one way needs no backend change") is
  probed by the supervisor in the failing case it must carry (a Cut, a
  template rule the macro inlines), the generated Rust read, before the brief
  offers it (j6 run 1: the backend's `item N` frame vanished on a Cut);
* a fix-forward lists every commit of the first red run's push
  (`git log <last green>..<first red>`), cheap suspects first
  (b-fixforward-sweep).

**Brief rules:**

* **No optional step.** Every step is what `done` means; split into two briefs
  instead (b867).
* **Time box** (owner, 2026-10-31). A builder that has found no cause after
  about 40 turns, or goes in circles, stops and says
  what it ruled out, the probe, and where it suspects the fault
  (`.claude/agents/builder.md`). The supervisor then narrows the probe or
  re-traces; it does not re-queue the same brief. A long brief tells the
  builder to stop about 15 turns before `max_turns`, commit what is finished
  and say what is left (y4).
* **The fixed block** `docs/briefs/common.part` (rules, disk) ends
  every brief, also a fix-forward; it names no report form.

**A move brief** (owner, 2026-10-28) hands over its draft: one `Cut:
crates/<crate>/src/<file>.rs:A-B` line per range (400-600 lines a brief), one
`Convert: --profile check|check-free|emit [--prefix X_]` line (`--prefix`
whenever the target file prefixes its names, P4b) and one `Shape:` line.
`agent.nika` converts before the agent starts and names the draft. The brief
names the callees' locations, the syntax gaps the draft hits, the tests
between steps, and the callers of what moves including
`crates/nikaia/tests/it/` (P4b).

**A move is faithful unless a named reason forces a redesign** (owner,
2026-10-29):

* `Shape: faithful` (default): the same functions, bodies and data; Rust that
  stays Rust is reached through one-line adapters with unchanged signatures.
* `Shape: schematic <pattern>...`: one fixed rewrite applied by hand to every
  occurrence, each pattern stated in the brief with a three-line Rust probe and
  the Nikaia it becomes.
* `Shape: redesign <reason>`: only for (1) data held by a crate or type that
  stays Rust and no adapter reaches, or (2) a shape `std` or the lowering
  cannot say yet, with the issue. Not taste, names, "cleaner". The brief
  states the full target shape. A redesigned part under a third of
  the brief splits off into its own brief.

### The report

`agent.nika` writes `<full brief path>.report.md`, not the builder, whose
instructions name no field (owner, 2026-12-27: agents keep to their task).
`Files:`, `Commit:`, `Pushed:` and `Fixes:` come from the commits
`commit.nika` recorded during the run, the others from one question asked
after it; a report an agent wrote itself is kept. The fields:

    Result: done | noop | partial | blocked   (noop: nothing to change; batch.nika counts it done)
    Files: <paths of the commit, space-separated>   (for scripts/commit.nika)
    Commit: <subject line>
    Body: <one paragraph for the commit message>   (optional)
    Fixes: #N[, #M] | Part: #N   (optional)
    Pushed: <sha> | rejected | none   (drive.nika rewrites `rejected` when it pushed the commit itself)
    Tests: <test filters run> - pass | <failing names>
    Gate: green | red <tests>   (#852; batch.nika cuts on red, #862)
    Deviation: none | <one sentence>   (bare `none`, no note after it: batch.nika cuts on anything else)
    Found: none | <one sentence, issue number if filed>
    Needs: none | <NK code, supervisor decision, owner decision>
    Changelog: none | <one sentence for the version heading>
    Owner: none | <one question for the owner, never a role>   (batch.nika: `OWNER <brief>: <text>`; cycle.nika writes the first to DIR/QUESTION, a second while it exists prints `OWNER second: ...`)
    Friction: none | <one sentence: what cost turns or tokens needlessly (a tool, a rule, noise such as a red check that was not the run's); a claim that the compiler refuses or lacks something names each shape tried, its snippet and the code it drew, #1728>
    Comment: #N <text>   (optional, one line each: what to say on issue N, which the run is not about; drive.nika posts it there, #1698)
    Cache: none | <large entries newly created, MB>
    Disk freed: <GB>
    Measure: <builds=.. clippy_with_tests=.. ...>   (never under Found)

The builder's commit trailers go into its commit messages; its last message
is free and is quoted at the report's end.

The driver files issues from the report itself (owner, 2026-11-15): each
`Found:` as an issue labelled `bugs` (*Every Found goes to `bugs`*). The points of `Issue:`,
`Needs:` and `Friction:` it no longer files (owner, 2026-11-20: one issue per
report buried the lane); the supervisor reads them and, when one recurs or
earns a general fix, files it with `--improve-issue` (`--improve-plan` shows
which points are new, #1818). The driver also posts each `Comment: #N <text>`
as a comment on issue N (#1698: a `Needs: supervisor: comment on #N` became an
issue no builder could do, having no GitHub). A `Comment:` without its `#N`
stays in the report.
The supervisor reads the reports' fields, writes the `Supervisor:` line,
comments on or reopens an issue a `Deviation` leaves open, and lists what the
change decided for its version heading.

## Self-optimisation

Every cycle the supervisor looks at the reports for waste (polling, repeated
builds, a missed rule, a chafing tool, a missing script), changes the rule or
the tool at the source, and notes the figure in [`tokenspeed.md`](tokenspeed.md):
tokens and turns per finished step, steps per day; counted, not timed.
