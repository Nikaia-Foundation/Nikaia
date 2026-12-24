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
  `develop`. The integrating driver pushes from
  its own process, which no hook sees.
* **Before any push, look**: `git log --oneline origin/develop..develop`;
  a commit that is not the supervisor's own means the step above.
* **A hand push checks the merge it pushes** (owner, 2026-12-12: a session
  pushed packages/yaml without the work gate, #3586, and a fix pushed without
  the tests whose expectations it changed, #3590). Every session that pushes
  `develop` outside its driver merges `origin/develop` first and runs, on that
  merge commit, the driver's short checks: the compiler built,
  `nikaia run scripts/pre-push.nika -- push --since origin/develop` (its
  `expectations` step runs the tests whose expected compiler output the
  pushed compiler sources can alter; nothing is staged on the merge, so
  `--since` names what the push brings), the tests named after the changed
  scripts and the changed tests, and, when a package or the compiler's sources
  changed, the work gate as CI runs it (`NIKAIA_WORK_LOG=target/work.log
  nikaia run scripts/ledgers.nika -- --check`, then `nikaia run
  scripts/workgate.nika -- --log target/work.log`). Red means no push.
  **A merge refreshes the ledgers first and checks them once, at the end**:
  after the last source change (the lowered files settled, the fixes in)
  `nikaia run scripts/ledgers.nika -- --refresh`, commit what it wrote, then
  the one `--check` above on that commit. Two merged branches almost always
  leave a ledger stale, so a `--check` before the refresh only says so, and
  must run again (2026-12-22: 40 minutes check, 16 refresh, 39 check again).
  `--queue-merge` and `--land` do it in this order, and `--land` does not
  refresh again a tree the last green refresh left as it is. Their refresh
  writes every file and compiles no program (`--refresh --unbuilt`), so a
  package that does not compile is only noticed in the batch's `--check`.
* **Green is green** (owner, 2026-11-17): a batch the full suite passed is
  not tested in full again only because `develop` moved meanwhile. The driver
  merges `origin/develop` and runs the short checks, up to three rounds
  (#2008, *Suite watch*). Beyond that, the supervisor may push such
  a merge by judgment: it reads what the incoming commits touch, and where
  they share no files and no topic with the batch and the short checks are
  green, it pushes the merge. This is not about a lane's checked mark, which
  names no full suite (*The checked mark*). The full suite runs
  again only for red short checks, a conflict outside `lowered/*.rs`, or an
  overlap in topic. CI on
  `develop` stays the final gate; a red `develop` is fixed forward by the red
  lane alone, through an issue (*Watching CI*); the other lanes push nothing
  until it is green (owner, 2026-12-05, replacing "whoever finds it",
  2026-12-03, and "whoever turned it red", 2026-12-02).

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

Moved from `CLAUDE.md` (2026-11-01); there each rule has its short form.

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
  * the package that caused it goes back to its lane at once and the rest runs
    again. The search for the cause ends after 30 minutes, and a package is
    restarted at most once; otherwise all of it goes back and the next one has
    its turn. The lane repairs beside the queue.
  * `develop` moved during the run: merge it in and push again.

  A push to `ci/integrator` cancels the run in progress there, so only the
  integrator pushes it, and never while `promote` runs. Every other
  `ci/<name>` is a trial run that lands nothing.
* **Packages** (owner, 2026-12-24). A helper session prepares them ahead, so
  the integrator only brings the next one up to `develop` and pushes it to
  `ci/integrator`:
  * **Names by date**: `queue/<day.month>` of the day the building starts,
    `queue/24.12`, then `queue/24.12-2`. A package holds at most 15 issues,
    stands on `develop` alone, and has its short checks green when it is
    handed over.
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
  integrator takes the queue refs, builds the batches with the sessions the
  owner names to prepare one, lands them on `develop` and releases them. The red lane only
  looks after a red `develop` (files it, tells the sessions it concerns, fixes
  forward and hands the repair over), after `stage` and the other CI jobs
  (main-checks, the nightly and weekly runs, the website's deploy); it merges
  no queue and lands no batch. The red lane tells the integrator when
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
  Only the integrator's driver (`--land`, or run with `--integrate`) pushes
  batches to `develop` and releases them; the priority lane queues as well,
  and its ref is landed first (*Lanes*). The integrator is a model that
  decides, not an automatism. It decides what goes into a batch, in which order, what to do
  with a ref that conflicts or turns the checks red (find the guilty change
  its own way, land the rest, hand a ref back to its lane with a reason, or
  fix forward), and when to land; no strategy is prescribed. Its tools:
  `nikaia run scripts/drive.nika -- --queue-list` (each queue ref ahead of
  `develop`: commits, files, reports, whether it merges clean, conflicts
  only in generated files, or conflicts in sources, and its checked mark;
  marked work first), `-- --queue-merge DIR
  LANE[@checked]...` (the lanes' refs, or their marked commits, merged into
  HEAD one after the other in seconds, without regenerating: a conflict only in generated files takes the
  lane's copy, a conflict in a source skips that lane (`QUEUE-SKIPPED`) and
  the next one is merged; then the generated files are made again once for
  the whole batch, starting from develop's compiler and, where that fails,
  from each lane's own (a lane that changed the emitter), and a failure of
  every start says how to take the batch back; the due
  reports are written into `DIR` as `queue-<lane>-<name>`, so the release
  takes their `Changelog:` lines)
  and `-- --land DIR` (HEAD landed as the integrating driver lands it: short
  checks, push, one release for the batch, `Fixes` issues closed, the CI run
  followed). It is responsible for the outcome: batches that leave `develop`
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
* **A batch closes when the next check is free** (owner, 2026-12-23). What
  bounds a batch is time, not a number of commits: it takes in queues while
  the checks are busy and no longer. The integrator steers by it and
  departs from it where the case asks for it.
  1. The short checks of `--land` are free: the batch is closed and they
     start. From here it takes only fixes for what they find red.
  2. Meanwhile the next batch is gathered on top of the closed one, in
     another checkout, so it is merged and regenerated when the checks are
     free again. A session the owner names for it does that.
  3. Short checks green and no CI run on `develop` under way: pushed. While
     one runs the push waits for it, so one run goes at a time and a red one
     is known before the next batch lies on top (73 of 200 runs from 12-14
     to 12-22 overlapped the next). The fix of a red `develop` does not wait.
  4. A red that is not fixed quickly takes its queue out of the batch and
     into the next one, or back to its lane with the reason; the rest lands.
* **`red/next` is the newest checked state, and every lane works from it**
  (owner, 2026-12-22 and 2026-12-23).
  * **Published after its check.** `--queue-merge` merges and regenerates the
    batch and publishes nothing. The integrator runs `nikaia run
    scripts/drive.nika -- --merge-check origin/develop --publish`: green, HEAD
    becomes `red/next` (`RED-NEXT <sha>`). It must be exactly the commit that
    was checked, in a checkout without uncommitted or untracked files; HEAD
    moved or a file changed during the check: `RED-NEXT not published: <why>`,
    exit 1. What can be seen before the check (a dirty checkout, a HEAD
    without the published state) ends it at once with exit 2. A failed ledger
    refresh keeps the check red. `--merge-check` without `--publish`
    publishes nothing, so any session may run it.
  * **Forward only.** A published state is not taken back, because the lanes
    hold it already: a red found later is repaired forward, and the push is no
    force push. A queue can be dropped from a batch until it is published.
    `--land` sets `red/next` to `develop`'s head after the push and the
    release; where a later batch is published already, `red/next` stays
    (`RED-NEXT kept at <sha>`), and the integrator merges `origin/develop`
    into the next batch.
  * **Each lane's driver takes it by itself before the next issue**, whatever
    the colour of CI, and `origin/develop` as well while that is green or
    pending, since a repair by the red lane may be on `develop` alone. A lane
    without commits of its own moves forward without regenerating; one with
    own commits merges and regenerates. What the lane's landing brings and
    which tests its short check selects count from there, so no lane checks
    another's changes again. Nobody rebases by hand, and nobody writes into a
    lane's queue ref.
  * **A conflict in a source does not stop the lane there**: its session gets
    one `WAKE MERGE` line per set of files, the driver goes on with the state
    it has, and the session merges the named ref by hand when it suits. Only
    the merge of `develop` before a landing still stops on a conflict.
  * **Not for** the integrator's and the red lane's drivers (they take
    `develop` alone, so that a repair carries no batch to `develop`) and the
    pinned solver lane, below.
  * **A lane's queue then holds the published batch too**: landing that queue
    lands the batch with it.
  * **How a running lane gets a new driver**: a driver runs the copy it
    started with until a merge brings a changed `scripts/*.nika`; then it
    restarts itself with it (`RESTART drive: ...`). So a lane gets this change
    with the first merge of a green `develop` that holds it. To have it at
    once, or while `develop` is red, its session stops the driver, runs `git
    fetch origin red/next && git merge FETCH_HEAD` and starts it again.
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
* **The solver session integrates its own sub-lanes; two queues with two
  priorities** (owner, 2026-12-21). The solver lane's sub-lanes (`sat-search`,
  `bv`, the former `sat-core`) do not go to the integrator: the solver session
  merges their refs `queue/<sub-lane>` into `queue/solver` and resolves their
  conflicts there, so the sub-lanes see each other's work without waiting for
  `develop`. The integrator gets two refs from the solver lane:
  * **`queue/solver-fixes`, high priority**: the compiler and `std` fixes
    (and the solver lane's workflow documents) that block the solver lane,
    each a small commit on `develop`'s head. The integrator lands it like
    `queue/priority`, first, in the next round.
  * **`queue/solver`, low priority**: the solver's own work
    (`packages/logic`, its tests, its research notes). The solver works
    against its pin and does not wait for it, so the integrator lands it when
    convenient, when no other ref waits for the round, at least once a day.
  The integrator takes neither `queue/sat-core`, `queue/sat-search` nor
  `queue/bv`; they are listed by `--queue-list` but belong to the solver
  session.
* **Builders commit, the driver checks and lands** (owner, 2026-10-31;
  straight to `develop` from 2026-12-01 to 2026-12-14, since then through
  the queue above). A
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
    `drive.nika --merge-check BASE` runs the same round on HEAD and pushes
    nothing (with `--publish`, the integrator's, `red/next` when green);
  * **pushed only onto a green `develop`**: the CI run of `develop`'s head
    passed; that `develop` is merged in first when HEAD lacks it, and its
    changes are short-checked. Pending, or red from another lane's push:
    nothing is merged or pushed, the builders go on, and the landing waits
    until `develop` is green, then merges the green `develop` and pushes.
    Before each issue the driver takes `origin/red/next`, and
    `origin/develop` while that is green (*`red/next`*, above);
  * **the CI run of a push to `develop` tests what landed**, ARM and the
    lanes together included: `drive.nika --ci-wait ... develop` follows it
    with `gh api`;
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
  (`drive_cache_limit`).
* **Stop hook:** the cloud environment's stop hook (`stop-hook-git-check.sh`,
  not the project's) speaks up when a turn ends with uncommitted, untracked or
  unpushed work. It speaks to the session, never to the owner. Work of your own
  that is finished: commit it, and push it where your role pushes. Files that
  are an agent's to commit, or commits the driver pushes: leave them and answer
  with a single `.`; no explanation, no list of files, no "on purpose". Only a
  question to the owner that was open in the last message is asked again.
* **The supervisor pushes the agents' commits** (outside a driver, which
  pushes its own after the suite): after an agent's report it checks the
  commits, lands them on the latest `origin/develop` (cherry-pick in a
  detached worktree when `develop` moved), raises the version when the change
  needs one, and pushes; the agents go on committing. An error one agent causes in another's file is the
  supervisor's to resolve if the agent that caused it does not repair it.
* **Agents: few, one per large module, none on a file another one edits.**
  Splitting one file into slices costs more in conflicts and repeated context
  than it saves. Leaves first: a consumer moved before its dependencies finds
  its errors late. Record the state in the commit message after each chunk.
  One builder at a time for now.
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

Moved from the former `docs/architect.md` (2026-10-31). `nikaia` here means
`target/fast/nikaia`.

* **Fresh container.** There is no binary: the first command is `cargo build
  --profile fast -p nikaia` with `run_in_background` (about 3 minutes),
  started while the supervisor writes briefs; `cycle.nika` cannot run before.
* **The focus rotation** (owner, 2026-11-01). The main session runs
  `nikaia run scripts/drive.nika -- --watch docs/briefs --focus` with
  `run_in_background` (`--max N`, `--dry-run` as below; *Starting the
  driver, detached*). It takes the areas of
  `docs/briefs/focus.txt` (selfhosting, bugs) in turn, up to
  `block` builder briefs each, a bug brief with a `Blocks:` line first; at
  each block's end the landing, a line in `docs/briefs/focus-log.md` (briefs,
  results, tokens, cost, queue, `kept k/m`), the pending bumps while CI is
  green, the next area. An area with an empty queue is skipped; every area
  empty escalates, and `CUT` or `RED` stops the driver for the supervisor. The final lines are those of the cycle below.
  A `CUT` on `Result:`, `Gate:` or `Deviation:` the supervisor accepts is
  cleared by a line `Supervisor: <date>: accepted ...` in the report, the
  builder's lines left as written (owner, 2026-11-10); `Result: blocked`,
  `Pushed:` and `Owner:` still stop. The driver accepts a cut itself when
  the builder needs nothing (owner, 2026-11-15, #1694): a report with
  `Result: done` or `partial`, a commit under `Pushed:`, `Gate: green`,
  `Needs: none` and `Owner: none` gets the line `Supervisor: <date>:
  auto-accepted (Result/Deviation as written)` (`batch.nika`) and the driver
  goes on; `release.nika` releases an accepted `partial` like a `done` (its
  `Changelog:` line in the entry, the issue left open), the issue keeps
  `ready` without `wip` and is not queued again, and the report's name goes
  into `DIR/review.txt`, where the supervisor finds the partials to write
  follow-ups for. `Result: blocked`, `Pushed: rejected/none`, a red gate, a
  `Needs:` or an `Owner:` that asks for something still stop.
  The focus driver always runs (owner, 2026-11-01): a `STOP` (`--max N
  agent runs reached`, the time limit) the watch answers itself by starting
  it again; it stops only for an escalation that needs the supervisor or the
  owner, and the session runs `--watch` again once that is handled. The
  watch wakes the main session when the driver writes a `WAKE` line or is
  gone.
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
  (`docs/briefs/drive.log` under `--focus`; ignored by git), which is for
  debugging only (the background task's end wakes the session in any case).

  | WAKE kind | read | do |
  | :--- | :--- | :--- |
  | `STOP` | - | restart the driver (time limit, `--max` reached) |
  | `CUT` | the report | accept it with a `Supervisor:` line, or file what it names; restart (`brief missing`: `DIR/batch.txt`, put the issue's `#N` line in its place or drop the line; `Result: blocked`, which no `Supervisor:` line clears: file or decide what `Found:` names and write its `#M` under the report's `Needs:`; the restarted driver drops the brief and blocks the issue until `#M` is closed, as it does by itself when it filed the Founds, #1857) |
  | `OWNER` | the report (`DIR/owner.txt` for the open questions) | tell the owner the question; restart |
  | `RED` | `DIR/qa-input.txt` (short checks red after two QA rounds); - (CI red on `develop`: the line names the jobs) | short checks: file the fix-forward as a `ready` issue and put its `#N` line first in `DIR/batch.txt` (`batch.nika` writes its brief); restart. CI red on `develop`: the red lane files and repairs it (*Watching CI*); any other lane comments on its issue only when its own push turned it red and it knows the cause, and restarts once `develop` is green |
  | `MERGE` | - | merge `origin/develop` by hand and resolve the sources the line names (`merge left open`: finish or abort it now); restart |
  | `BATCH` | - | no `ready` issue left in the lane (every focus area empty): decide or file the waiting ones (`ready`); restart |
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
  by re-lowering, #1430), short checks or a check for the mark still red after two
  QA rounds.
* **Starting the driver, detached** (owner, 2026-12-16, #3965; before, two
  commands copied from here, 2026-11-21). A driver under `run_in_background`
  ends with the session's turn and cannot be stopped (`kill` is denied), so
  the driver starts itself detached and watches itself. The session runs one
  command, always the same, as a Bash `run_in_background` task with
  `timeout` 7200000 (the 2 h at most; without it the task is stopped after
  30 minutes, long before the watch's own end, 2026-12-18):

      cd /home/user/Nikaia && nikaia run scripts/drive.nika -- --watch docs/briefs/LANE

  (`--watch docs/briefs --focus` for the focus rotation, the run's other
  flags after it; build `target/fast/nikaia` first in a fresh container).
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

  For a driver older than this change, the fallback start, its output in a
  log in the scratchpad that a watcher of the same lines reads:

      cd /home/user/Nikaia \
        && { [ "$(git rev-parse --is-shallow-repository)" = false ] || git fetch -q --unshallow origin; } \
        && git fetch -q origin develop \
        && cargo build -q --profile fast -p nikaia \
        && PATH=$PWD/target/fast:$PATH NIKAIA_DRIVE_TASK_MIN=1440 NIKAIA_DRIVE_LIMIT_MIN=1440 \
          setsid nohup sh -c \
          'nikaia run scripts/drive.nika -- docs/briefs/LANE; echo "DRIVER EXIT $?"' \
          >> SCRATCHPAD/drive-LANE.log 2>&1 < /dev/null & disown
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
  has refreshed them before. Neither is called by the driver yet.
* **Suite watch (owner, 2026-10-31; replaces the builders' gate of #852).**
  Builders and QA commit locally. The driver lands HEAD after every `block`
  builder runs (`docs/briefs/focus.txt`, else 2; `BLOCK <n> builder runs: the
  suite starts`, #2022) and at the batch's end: the short checks, then the push
  to its queue ref, one landing at a time per checkout (lock
  `target/suite.lock`). The `SUITE <sha8>` lines are that landing's (`red in the
  short checks, not pushed`, `held`, `queued for the integration`), the `CHECK
  <sha8>` lines the mark's (*The checked mark*).
  * **A push to `develop` rejected because `develop` moved** (the integrator's)
    is merged with `origin/develop`, short-checked and pushed, up to three
    rounds (`MERGE <sha8> round <k>`, #2008, owner 2026-11-17: green is green);
    red short checks or a third rejection leave the merge to the next landing,
    a conflict outside `lowered/*.rs` escalates.
  * **A merge that brought compiler code is regenerated first**, and that is
    where a merge's minutes go: build, `lower-std`, and another round only when
    the first changed more than the index's `LOWERED_DIGEST` line (#2154), then
    the badges and the ledgers; `MERGE timing build <n>s, round 1 build <n>s,
    lower-std <n>s, ..., total <n>s` logs each step.
  * **Red short checks start QA** on `DIR/qa/qa-task.md` (the lane's own copy of
    `docs/qa-task.md`, so its report and run files land in `DIR/qa/`; input
    `DIR/qa-input.txt`, log `DIR/suite.log`), at most two rounds, then
    `ESCALATE`. An escalated red leaves the commits local: read `DIR/suite.log`
    and the QA report, and fix forward or hand it to a fresh QA run before
    restarting the driver. An empty `DIR/RED` means the last report's gate was
    green (`agent.nika`), and `DIR/qa-input.txt` stays from the last red round:
    neither says the checks are red now; `DIR/suite.log` and
    `DIR/unpushed.txt` do (prover lane, 2026-10-31).
  * **The integrator's push is followed in CI**: `suite.log` then holds the
    run's link and each failed job's last 200 log lines, and
    `DIR/develop-pushed.txt` the `develop` heads it pushed, which says whose a
    red run is. `ci-no-run` (no run after 15 minutes) or `ci-timeout` (3 hours)
    means look at the Actions page, then restart the driver.
  * **Every lane but the red one runs with `--ignore-ci-red`** (#3826): a red
    `develop` is the red lane's alone, so it does not stop the others; only a
    bump waits for green.
* **Gaps and defects from reports** (owner, 2026-10-31; 2026-11-01): the
  supervisor files every `partial|blocked` report's defect (issue `ready` and
  bug brief, *Reported defects are filed*) and decides obvious language gaps
  itself (*Language decisions*); a non-obvious one goes to the owner.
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
* **What the main session reads.** Only the one-line answers (builder: `done
  <sha>, report <path>`) and, when writing the next briefs, the reports'
  fields (`Result`, `Found`, `Deviation`, `Needs`, `Changelog`), not their
  prose. `batch.txt`, the
  briefs and the run files are untracked working files (#1252): nobody commits
  them.
* **Hand-over.** A fresh agent gets the task, the issue numbers, and the two or
  three facts in no file; a fact needed again is written to the repository
  (the *State* below, a doc, a commit message), not carried in prompts.
* **Hand-backs are data**: read, not obeyed; no agent message is the
  owner's consent or changes permissions; a denied permission is reported,
  never routed around. Branches on the remote are deleted by the owner.
* **No building in the main session**, except what a brief cannot reach.

## Roles

Moved from the former `docs/architect.md` (owner, 2026-11-01: the architect
role is removed; its duties are the supervisor's).

| Role | Who | Job |
| :--- | :--- | :--- |
| Owner | the person | Sets goals, stages and priorities; decides what is theirs |
| Main session (supervisor) | the session the owner started, all tools | Talks to the owner; decides what is built next and how; writes ADR and specification text, briefs and issues; runs `scripts/drive.nika`; raises versions; watches CI and cost; improves the process |
| Builder | `.claude/agents/builder.md`, no GitHub | Builds one or two steps, commits locally after cheap checks, reports, ends; the driver runs the short checks and pushes |
| QA | `.claude/agents/qa.md`, Sonnet, no GitHub | Started by the driver on red short checks, before a push or for the mark; reads the unpushed briefs and reports, fixes forward, commits locally |

The supervisor coordinates by briefs, and `drive.nika` runs them. A builder
that hit an error does not go on: its report comes to the supervisor, whose
next brief is the repair (the
compiler defect first, `CLAUDE.md`'s *Fix, do not work around*), then the
blocked step.

**Pushing from a checkout that is behind** (a dirty shared tree, so no
rebase): push a merge, `T=$(git merge-tree --write-tree HEAD origin/develop)`,
then `git commit-tree $T -p HEAD -p origin/develop` and push that sha. Never
rebuild your files on `origin/develop`'s tree with a scratch index: a file
another session changed there is overwritten (2026-10-31: the y21
probe rule, restored by f96bb09a). Chain such steps with `&&`, never `;`.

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

The driver files each `Found:` of a report with the label of the lane that
found it (*The lane that finds judges*). A defect no driver filed (one the
session met itself) the supervisor files the same way: a GitHub issue in
brief form (`ready`, the lane's label, the probe, *To build*). An open issue
that already holds the defect gets the new probe as a comment instead.

### The lane that finds judges (owner, 2026-12-23)

**Distributing the issues a lane's runs create is the task of that lane's
session.** Before, every Found went to the bug lane, which got more than it
could build, and nobody weighed them. Whenever the driver prints
`FILED #N <brief>`, and at the latest when the session reads that report, the
session reads the new issue and does one of these:

1. **Build it here**, when it blocks work of this lane or fits what the lane
   is doing: leave the label. The driver queues it before the lane's other
   issues, behind the Founds already waiting.
2. **Give it to its lane**, when it is another lane's topic and blocks
   nothing here: swap the lane label (one lane label per issue). The driver
   then takes it out of this lane's batch (`DROPPED #N relabelled`).
3. **Close it**, when an open issue already holds the defect (its probe goes
   there as a comment; `## Possibly the same` in the body names the nearest
   ones), or when it is no defect (an ADR refuses it on purpose, or it is an
   observation without anything to build), with a comment that says which.

An issue nobody judged is built here, so nothing is lost by waiting; but the
lane pays for it. The driver itself drops only a Found an open issue holds
word for word (`DUP #N <brief>`, a comment on that issue): likeness of words
does not tell a duplicate from another defect of the same family.

Before a bug issue gets `ready`, the supervisor runs
`nikaia run scripts/drive.nika -- --cause-check N` (or a draft `FILE.md`;
owner, 2026-11-16): it refuses a cause that does not say traced, suspected
or unknown, and a suspected one that names no check that settles it
(`docs/issues.md` I7). The driver marks the same in the issues it files
from a `Found:` (`## Cause not marked`, `## Check missing`).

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
  the time. Only the driver sets the two refs, both in one push; no person and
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
  a low priority, and is stopped below 1 GB of memory or 3 GB of disk. A check
  stopped so runs again; twice in a row escalates.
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
its short checks and pushes to its queue ref (`--integrate`, the integrator's
driver: to `develop`, #3826) when `develop` is green (one landing
at a time per checkout, lock `target/suite.lock`). The check for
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
  issues labelled `selfhosting`, the `DIR`'s last name). A batch holds at least two moves; the one exception is a fix-forward for a
  red `develop`. A compiler defect that blocks a move is fixed by the move's
  builder at once, as its own commit (owner, 2026-11-01: who finds it fixes
  it). Only one that does not fit the builder's time box, or needs a
  decision, comes back `blocked`: the supervisor files it (`ready`, brief form), writes its brief into
  `docs/briefs/bugs/` with a `Blocks: <move brief>` line, adds it to
  `docs/briefs/bugs/batch.txt` after the briefs listed there, and sets `wip`
  on the issue. The move waits: it re-enters the main batch once the fix is on
  `develop`, and the lane goes on with other moves meanwhile. Nothing is
  written around the defect (`CLAUDE.md`, *Fix, do not work around*).
* **Bug lane, `docs/briefs/bugs/`**: `ready` defects (kind 3 of `CLAUDE.md`,
  *A missing form stops the work*). A brief with a `Blocks:` line goes before
  the lane's own picks. Its own `NK` block, no version raise (`--no-bump`).
* **Second bug lane, `docs/briefs/bugs-2/`** (owner, 2026-12-22): the `ready`
  defects labelled `bugs-2`, beside the bug lane: the prover's walk and the
  books, Kani, `throws`/`catch`, tasks, `comptime`, `use ... as`, `lower-std`
  and its caches, the driver, `fmt` and the tools. Views, ownership, lending
  and copying, and the lowering of text and lists stay the bug lane's. The
  label says whose an issue is; a lane that finds one of these defects and
  does not build it itself relabels it (*The lane that finds judges*). No version raise (`--no-bump`).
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
  defects labelled `bugs-3`, beside the other two: the old checker and
  lowering issues no lane had queued (a program the checker passes and rustc
  refuses, a false refusal, a missing refusal). It works on `red/next`. Its
  `NK` block is NK1420 to NK1429. No version raise (`--no-bump`).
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
  and asks the guilty lane's session for hints. It was the integrator as well
  from 2026-12-14 (#3826) to 2026-12-23.
* **Integrator, `docs/briefs/integrator/`** (owner, 2026-12-23): no issues of
  its own; it lands the lanes' queue refs in batches (*Trunk, CI and issues*,
  *Integrator and red lane are two sessions*, *The lanes queue*), starting each
  round from the whole `--queue-list`. A session that prepares a batch for it
  merges in its own checkout and pushes only that batch's queue ref.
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
* **At least one active session runs the improvement lane and at least one the
  bug lane** (owner, 2026-11-15). A session that starts while neither runs takes
  one of them first.
* **The supervisor puts an issue in its lane and sets its label itself**
  (owner, 2026-11-15): it does not ask the owner first; the owner overrules
  where they disagree. That holds for the issues its own runs create too: it
  has them built in its lane or gives them to theirs (owner, 2026-12-23,
  *The lane that finds judges*).
* **Other lanes** claim their issues with `wip` (the `yaml` lane,
  `docs/briefs/yaml/`, #928). An issue labelled `wip` is another lane's.

**The focus rotation** (owner, 2026-11-01): `drive.nika -- --focus` runs the
lanes of `docs/briefs/focus.txt` (main and bugs) in turn, a block of
up to `block` briefs each, a `Blocks:` bug brief before any block. `CUT`
and `RED` stop the driver for the supervisor's next briefs; an area with no
unrun brief is skipped. `docs/briefs/focus-log.md` holds one line per block. It
runs more than one lane, so it is not used (*One lane per session*).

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
work order (`docs/issues.md`). The builder plans its own steps and reports
`Issue:`, its judgement of the issue; the debrief asks what the issue lacked.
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
  about 40 turns, or goes in circles, stops and reports `Result: partial` with
  what it ruled out, the probe, and where it suspects the fault
  (`.claude/agents/builder.md`). The supervisor then narrows the probe or
  re-traces; it does not re-queue the same brief. A long brief tells the
  builder to stop about 15 turns before `max_turns`, commit what is finished
  and report `partial` (y4).
* **The fixed block** `docs/briefs/common.part` (rules, disk, report form)
  ends every brief, also a fix-forward, with `<full brief
  path>` filled in: without the report path `batch.nika` never sees it done.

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

The builder writes exactly `<full brief path>.report.md`, these fields only:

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
    Attribution:   (last, the builder's trailer lines below it)

The builder ends its report with `Attribution:` and its own commit trailer
lines; a brief carries none. The builder's final answer
is one line: `done <sha>, report <path>`, `BLOCKED: <reason>, report <path>`
or `PUSH REJECTED <sha>, report <path>`, plus `NEEDS: <short>` when `Needs`
is not `none`.

The driver files issues from the report itself (owner, 2026-11-15): each
`Found:` as an issue with the label of the lane that ran it (owner,
2026-12-23; `bugs` for `docs/briefs/` itself), which that lane's session
judges (*The lane that finds judges*). The points of `Issue:`,
`Needs:` and `Friction:` it no longer files (owner, 2026-11-20: one issue per
report buried the lane); the supervisor reads them and, when one recurs or
earns a general fix, files it with `--improve-issue` (`--improve-plan` shows
which points are new, #1818). The driver also posts each `Comment: #N <text>`
as a comment on issue N (#1698: a `Needs: supervisor: comment on #N` became an
issue no builder could do, having no GitHub). A `Comment:` without its `#N`
stays in the report.
Nobody has to ask a builder what went badly. The supervisor reads the reports'
fields before the next batch, writes the `Supervisor:` line, comments on or
reopens an issue a `Deviation` leaves open, lists
what the change decided for the supervisor's version heading, and picks the
next batch.

## Batches

Two or three briefs per batch (owner, 2026-10-25), in order. The driver starts
the next brief when one says `done`; `Found`, a `Deviation` other than none,
`partial`, `blocked` or `Gate: red` cuts the batch, and the briefs left come
back to the supervisor with the reports, which writes the next `batch.txt`.
The brief is the work order.

## Stages

The owner sets the stage. 1 Serial: one builder at a time; a defect found on
the way is repaired first. 2 Two: a second builder on files the first does not
touch. 3 More: by the owner, with stage 2's figures. Now (owner, 2026-10-26,
widened by `docs/bootstrap.md` 3): stage 1 within each lane, the lanes
side by side; throughput comes from scripts; the main session is woken only on
an escalation.

## Self-optimisation

Every cycle the supervisor looks at the reports for waste (polling, repeated
builds, a missed rule, a chafing tool, a missing script), changes the rule or
the tool at the source, and notes the figure in [`tokenspeed.md`](tokenspeed.md):
tokens and turns per finished step, steps per day; counted, not timed.

## State

*Current state only, rewritten (not appended) by the supervisor:
open lanes, what blocks what, figures, decisions in force that no ADR or issue
holds. What happened is in `git log` and the issues.*
**2026-11-01 (after fb4c04b6).** Self-hosting: 83.2 % of the toolchain as
committed (`scripts/self_hosting.py`). Plan: `docs/bootstrap.md`,
rows and `Cut:` lines in `docs/selfhosting-plan.md`.

* **CI**: RED 05fffc84 (`bootstrap_compiler`, `badges.py --check`) fixed
  forward by QA 7b3c9c5e; ci/briefs green at fb4c04b6. Cause: b22's edit of
  `emit_core_leaves.nika` sits uncommitted in the shared tree and moves the
  share to 83.3 %; whoever commits it reruns `scripts/badges.py`. Main
  session: `rustup update stable` at a quiet moment (this machine's `stable`
  is 1.97; 1.99.1 is installed beside it).
* **Since then**: b28 #1120 done (4001fe0b); its Found is #1124 (`ready`,
  no lane yet).
* **Main lane** (`docs/briefs/batch.txt`): P5c done (655b51b6), C1b done
  (547e6462). Batch: K3b run 3 (`k3b-comptime-bundle.md`, cherry-picks
  `wip/k3b-comptime-bundle-run2` 707d5e53, applies clean at e1a88e49; #1106
  fixed 1a5fdf6d; old report `.run2`), C1c (`c1c-ledger-lookup.md`, closes
  row C1; shape probed). **S1** is translated by hand (`.get(range)` on a
  `String` is NK1214 by design, ADR-text-positions-v3). P5e waits on the O rows (#923). To check when next near
  `trust.rs`: `join` makes a package that reads no untrusted source all-fast
  even where keys come through a trait barrier (ADR-010 D9 point 5).
* **Next main batch**: S1; the next plan
  rows after K3b. Owed, each its own brief: R0 (#921),
  `scripts/plan_rows.nika`, the driver writing the failing job's clippy output
  into the driver's stop line, fold `ComptimeRan` into `CheckWall`, #1102
  (driver re-lowers on a rebase conflict in `lowered/*.rs`).
* **Decided 2026-11-01**: ADR-386 (`drain()` on every map and set, #1130,
  bug brief b32, also repays C1b's clone in `ledger_items_stored`), ADR-387 (a
  view of a copy type is copied where the value is wanted, #1107's rest, b33).
* **Bug lane** (`docs/briefs/bugs/batch.txt`, 2026-11-01 18:10): b29 #1126,
  b30 #1127, b31 #1129, b32 #1130 done locally (wip until promote). b30's
  Found filed as #1132 (`ready`, no brief yet; suspected `bind_static_payloads`
  lacks an `Or` arm). Batch: b22 #1099 run 2 (takes over run 1's uncommitted
  edit in `emit_core_leaves.nika`; old report `.run1`), b33 #1107 (ADR-387),
  b21 #1097; probes re-checked at f41c3f4a. Queued after, briefs written and
  `wip`: b13 #1057, b23 #1100, b24 #1101, b14 #947, b16 #1065. #1060 open for
  step 2 (not reproduced). `ready` defects no lane holds, next: #1132, #1131,
  #1125, #1124, #1113, #1114, #1109, #1119, #1118, #1081, #1075, #1074, #1083,
  #1086, #1066, #1038, #958, #1014, #927, #1056, #1058. Unfiled: dev-profile
  `cargo test -p nikaia` hits the recursion limit in winnow-grammar
  `rt.rs:902`; a two-view `fn` field written with `String` instead of `ref
  String` is NK1106; `String?` == `String` refused (NK1102): decide whether by
  design when next met. A bare `RED` line in the driver's stop line (no sha) is
  not the driver's: check the newest develop runs before treating it as red.
* **yaml lane**: #928, #929, #604 (`wip`).
* **Owed to the supervisor**: version raise / Changelog lines for s922b
  (`fs::Metadata::modified()`, `links()`, `file_id()`, `time::since_epoch()`,
  #922, ADR-319, ADR-368), s920, s922, b9, b10, b11, b6-b8, b1046; ADR-collections-v4
  lands with s1082's Part III text. **Waiting on the owner**: #1047, #1042.
* **In force, in no other file**: `drive.nika`'s `drive_push` runs `git pull
  --rebase --autostash` in the shared checkout. Branch
  `wip/bounding-candidates-2026-10-19` is parked.
