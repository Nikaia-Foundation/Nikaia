# The lanes

Each lane has its own `DIR` under `docs/briefs/`, its label and its own driver
run. A session reads the entry of its lane; the rules for all lanes are in
`docs/supervisor.md`, *Lanes*.

* **Main lane, `docs/briefs/selfhosting/`: self-hosting moves only** (owner; its own `DIR`, so the driver queues the
  issues labelled `selfhosting`, the `DIR`'s last name). A compiler defect that blocks a move is fixed by the move's
  builder at once, as its own commit (owner: who finds it fixes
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
* **Second bug lane, `docs/briefs/bugs-2/`** (owner): the `ready`
  defects labelled `bugs-2`: numbers and their open types (also of a lambda
  bound to a `let`; `check_literals.nika`, `check_numbers*.nika`), `comptime`,
  `throws`/`catch`, tasks, the prover's walk and the books, Kani,
  `use ... as`, `lower-std` and its caches, the driver, `fmt` and the tools.
  No version raise (`--no-bump`).
* **Rebuild bug lane, `docs/briefs/rebuild-bugs/`** (owner, 2027-01-01): the
  issues labelled `rebuild-bugs`: compiler defects met in the rebuild of
  #6155 that belong to none of its steps. It never merges the rebuild's
  branch: both meet on `develop`, and the rebuild lands first. No version
  raise (`--no-bump`).
* **Library lane, `docs/briefs/library/`** (owner): the issues
  labelled `library`: grammars and their scans (`until`, `recover`, typed
  reads, `@stream`), the `json` package and `yaml`'s remaining parts, `std`
  entries and official packages, `main`'s command line and call spreads, and
  the C boundary (ADR-c-boundary-v2). Raw pointers and processes stay the
  safety lane's. No version raise (`--no-bump`).
* **Turn lane, `docs/briefs/turn-drop/`** (owner): the issues
  labelled `turn-drop`: when the memory of a loop's turn is given back and used
  again (ADR-327 D18, D20, D21), and the defects found on the way there. It
  queues on `queue/turn-drop`. No version raise (`--no-bump`).
* **Third bug lane, `docs/briefs/bugs-3/`** (owner): the `ready`
  defects labelled `bugs-3`: views and how long they live: a view of a
  temporary, out of a lambda or a loop, or handed back; a change under a view
  still read; what the frame keeps (`view_changes.nika`, `check_takes.nika`,
  `buffers.nika`, `emit_core_reads.nika`, `check_lambdas.nika`,
  `check_core_leaves.nika`). Its
  `NK` block is NK1420 to NK1429. No version raise (`--no-bump`).
* **Which bug lane gets a defect** (owner). The bug lane's session
  reads every new Found, closes the invalid and the double (*Every Found goes
  to `bugs`*) and labels the rest, in this order:
  1. **The source file goes before the topic**: a defect whose cause lies in a
     file one lane is changing, or has changed and not yet landed, goes to that
     lane.
  2. Else the topics of the three entries above.
  3. **After a merge conflict** between two of the lanes, the open issues of
     that file or cause go to one of them.

  An issue labelled `wip` is not moved.
* **Memory lane, `docs/briefs/memory-gaps/`** (owner): the issues
  labelled `memory-gaps`: the defects of what a value keeps, lends, reuses and
  frees, taken over with #5348. No version raise (`--no-bump`).
* **Improvement lane, `docs/briefs/improve/`** (owner): the
  issues labelled `improve`, which the supervisor files by hand from the
  reports' `Issue:`, `Needs:` and `Friction:` when a point recurs or is worth
  a general fix (*The report*; the driver's own filing is off, owner: it filed too many). The lane
  judges each: a general fix (a rule in `docs/`, a script, the driver, a
  brief template, a check that turns builders red for nothing) it builds; noise
  (one run's slip, already fixed, a wish against an ADR) it closes with a
  one-line reason. An issue that is a compiler defect it relabels `bugs`.
* **Safety lane, `docs/briefs/safety/`** (owner): the issues
  labelled `safety`: that a program built with Nikaia cannot be attacked or
  brought down. Data from outside that smuggles itself into a log, a query or
  a command (injection); memory safety, ownership and sharing (doors, tasks,
  `--sharing`); robustness when the program's own memory runs out; and the
  rules that refuse an unsafe use of outside data (ADR-contracts-v1 D5, ADR-prover-refusals-v1), as
  rules and diagnostics. It does not make the prover stronger: where a rule
  waits for a proof the prover cannot give, the lane files that for the solver
  lane and the rule's issue is `blocked` on it.
* **Views lane, `docs/briefs/views/`** (owner): the issues
  labelled `views`: ownership as ADR-views-v5 states it (`keep`, lent
  parameters, `from`, the views of text and lists, the ownership matrix), and
  every program of that kind that the checker accepts and `rustc` refuses
  (NK1343). Its decisions follow *Language decisions*.
* **ADR lane, `docs/briefs/adr/`** (owner): the issues
  labelled `adr`: the consolidation of the earlier records into one record per
  topic (ADR-decision-records-v2, #904), the rename tool and the citation check
  in Nikaia. The steps run strictly in the order of #904, each `Needs` the one
  before.
* **Solver lane** (owner): the issues labelled `solver`: the
  solver in `packages/logic` (ADR-270), its speed and completeness against
  other solvers, and the solver competitions. The bounds walk and the prover
  behind `--bounds` are the prover lanes'. The solver lane and the prover
  lanes work and hand over independently: no shared branch, and neither waits
  for the other (owner).
* **EUF lane, `docs/briefs/euf/`** (owner): the issues labelled
  `euf`: the solver's uninterpreted functions by an e-graph and its arrays by
  read-over-write and extensionality lemmas (ADR-270 D13), in their own files
  (`sv_egraph*`). Pinned like the solver lane; LIA, PB and SAT stay the
  solver lane's. No session runs it now; the solver lane holds its issues.
* **Prover lane, `docs/briefs/prover/`** (owner): the issues
  labelled `prover`: the bounds walk behind `--bounds` and how its facts are
  gathered, kept and reach a site (the phase structure of #4012, its
  measurements and builds). The solver itself stays the solver lane's.
* **Second prover lane, `docs/briefs/prover-2/`** (owner): the
  issues labelled `prover-2`, which the prover lane hands over because they
  can be built and landed without waiting for its own work: the cost of the
  bounds walk, the proof book and the bounds report. What touches a file the
  prover lane is changing stays there. No version raise (`--no-bump`).
* **Lowering lane, `docs/briefs/lowering/`** (owner): the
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
  pinned z3 (`tests/solver/SOURCES.md`). The integrator's driver
  repairs what is red there by itself (*Watching CI*; owner); this
  lane files only what that repair left open, each disagreement as its own
  issue (the job files none): a wrong expectation for the solver lane,
  a wrong verdict as a `solver` defect, each with the file from the run's
  `z3-findings` artifact, and `fuzz N SEED` where the fuzzer found it.
  It checks the daily run on `main` that builds the tests' programs at `keep`
  (`.github/workflows/main-checks.yml`, ADR-proof-kani-v1 D7) the same way:
  a test that stops with the message of a proved check
  (ADR-prover-checks-v2 D14) is a `prover` defect, filed with the test and
  the run. So too the weekly Kani run on `main`, on Saturday
  (`.github/workflows/kani.yml`; owner): a refused harness is a
  defect of the prover or of the Kani mode (ADR-proof-kani-v1 D8).
  And the weekly Carcara run on `main`, on Saturday
  (`.github/workflows/certificates.yml`; owner): an invalid or
  not exported certificate is a `prover` defect, filed with the run.
* **Integrator, `docs/briefs/integrator/`** (owner): no issues of
  its own; it lands the lanes' queue refs as packages through `ci/integrator`
  (*Packages*), starting each round from the whole `--queue-list`, and
  repairs red CI runs (*Watching CI*).
* **Async lane, `docs/briefs/async/`** (owner): the issues
  labelled `async`: the build of ADR-async-v7 (the umbrella "async: one
  concept, task" (#983) is closed; its steps are the lane). They run in the
  order of their dependencies; the session sets a `blocked` step to `ready`
  once what it waits for is closed.
* **HTTP lane, `docs/briefs/http/`** (owner): the issues labelled
  `http`: the build of ADR-service-v1, ADR-function-reflection-v1,
  ADR-http-v1 with its layers, server and body records, and the reading and
  changing statements of ADR-database-v2 D23-D26. They run in the order of
  their dependencies; the session sets a `blocked` step to `ready` once what
  it waits for is closed.
* **Recursion lane, `docs/briefs/recursion-depth/`** (owner): the
  issues labelled `recursion-depth`: that no recursion ends the program (a
  loop, a proved depth or a stack that goes on in memory,
  ADR-recursion-depth-v1, ADR-tail-calls-v1), and the defects found on the way
  there. No version raise (`--no-bump`).
* **Website lane, `docs/briefs/website/`** (owner): the issues
  labelled `website`: the pages of `website/` and `guide/`, the site build
  (`scripts/site-build.sh` and the generated files it fetches), and that a
  page shows a figure from its generated source, not a hand copy. The
  benchmark suites themselves are their lanes' (yaml, solver, performance).
* **Priority lane, `docs/briefs/priority/`** (owner): the issues
  labelled `priority`: what the owner wants fixed first, because a user's
  criticism showed it. It starts with reading input that is not UTF-8
  (`io::lines()`, ADR-loop-failure-v2 D8).
  **Its rights** (owner): it pushes to its
  queue ref `queue/priority` like every lane, never to `develop` (owner: direct landings made too much work for the other lanes), and
  the integrator lands that ref before the others. To have its work
  integrated faster and undisturbed, it may ask the integrator to hold the
  other lanes' queues; in that agreement the priority lane decides.
* **Test-speed lane, `docs/briefs/test-speed/`** (owner): the
  issues labelled `test-speed`, which make `nikaia test` faster: a program's
  last run taken again (#5402) and a single program built without Cargo
  (#5403). It has high priority: what it finished, measured before and after,
  goes to the integrator as a priority package (*Packages*).
* **Reverse-complement lane, `docs/briefs/revcomp/`** (owner):
  the issues labelled `revcomp`, which make `benches/game/reverse-complement`
  count less than its Rust entry #1 (#3471), with the cause attributed with
  callgrind (`docs/measuring.md`) and won back in the compiler, `std` or
  `speed.nika`. Other `performance` issues are not this lane's (owner: "nicht 1brc, sondern reverse complement").
* **Fannkuch lane, `docs/briefs/fannkuch/`** (owner): the issues
  labelled `fannkuch`, which make `benches/game/fannkuch-redux` count less
  than every entry it is measured against (safe `speed.nika` against Rust #4,
  `speed-unsafe.nika` against Rust #6, both against C #6 and C++ #6), at
  `x86-64` and `x86-64-v3`, won back in the compiler, `std` or the program.
* **1BRC lane, `docs/briefs/1brc/`** (owner): the issues
  labelled `1brc`: `examples/1brc.nika` closer to `fast.nika` and
  `fast-unsafe.nika`, and the performance page's 1BRC comparisons. It starts
  with the comparisons' headings (#3545) and the generated tables (#3404).
* **Generics lane, `docs/briefs/generics/`** (owner): the issues
  labelled `generics`: the build of ADR-generic-traits-v1 (generic traits,
  #593), its steps in the order of their dependencies; the session sets a
  `blocked` step to `ready` once the one it waits for is closed.
* **Kani lane, `docs/briefs/kani/`** (owner): the issues
  labelled `kani`: the build of ADR-proof-kani-v1, a second check of the
  prover's proofs by Kani (the emitter's Kani mode with loop invariants,
  contracts and frames from the prover, Kani over the tests' crates on `main`,
  once a week) and Kani on the `unsafe` crates (`unsafe_kani` in `stage.yml`);
  taken from the safety lane. Kani is pinned at its newest release (0.68.0).
* **WebAssembly lane, `docs/briefs/wasm/`** (owner): the issues
  labelled `wasm`: a `wasm32-unknown` library a browser page calls (#111),
  starting with the VCF checker (`std` on wasm32, the refusal `NK1404`, the
  panic contract, `<package>.wasm` with its `.js` and `.d.ts`), its steps in
  the order of their `Needs`.
* **Regex lane, `docs/briefs/regex/`** (owner): the issues
  labelled `regex`: `std::regex` as ADR-regex-v2 builds it (the steps of
  #673) and the specialisation it rests on (ADR-specialization-1, #906 and
  its split). First usable (`from:`, `regex::compile` on `regex::Dynamic`),
  then the engines, each counted against the crate (`benches/regex/`).
* **Bit-vector lane, `docs/briefs/bv/`** (solver lane): the
  issues labelled `bv`: QF_BV by bit-blasting (ADR-solver-bv-v1, ADR-270
  D13), its code in `packages/logic/src/sv_bv*.nika`; a change to a shared
  solver file is its own small commit, announced to the solver lane first. No
  session runs it now; the solver lane holds its issues.
* **SAT core lane, `docs/briefs/sat-core/`** (solver lane): the
  issues labelled `sat-core`: the SAT core's propagation, watch lists, clause
  arena and compaction in `sv_sat.nika`, and the memory of reading and
  preprocessing, against kissat (#4432, #4433); search heuristics and
  inprocessing are the sat-search lane's (#4074). No session runs it now; the
  sat-search lane holds its files and #4432.
* **SAT search lane, `docs/briefs/sat-search/`** (solver lane):
  the issues labelled `sat-search`: the search of the SAT core (#4074):
  modes and phases, minimisation, inprocessing in `sv_inproc.nika`,
  chronological backtracking; and, while no session runs the SAT core lane,
  propagation and the clause arena in `sv_sat.nika`.
* **Alethe lane, `docs/briefs/alethe/`** (owner): the issues
  labelled `alethe`: every certificate of the proof books exported as Alethe
  and checked by Carcara once a week (`certificates.yml`, ADR-270 D5, D6), first the `R` and `S`
  certificates (#4258), then the `st` logs (#4259); and the checker proved
  sound by Nikaia's own prover (ADR-270 D30, owner): each rule's
  soundness a claim, the unproved claims the language's work list (#798,
  #386), cross-checked by Carcara, Kani and a second verified kernel.
* **Meta lane, `docs/briefs/meta/`** (owner): the issues
  labelled `meta`: what a program asks about itself while it is built:
  `meta::here()` and `meta::package()` (ADR-source-place-v1), reflection
  (`T::fields`, `F::result`, `meta::Field`, attributes) and the `comptime`
  defects around them. It closes more issues than it files.
* **Cleanup lane** (owner): fewer open issues. It takes no
  label of its own and runs no driver of its own: it sets a `blocked` issue
  whose blockers are closed to `ready`, closes duplicates and issues whose
  work is done, prepares or takes the decisions that hold issues back
  (*Language decisions*), and does small items that are done quickly.
* **Quick lane, `docs/briefs/quick/`** (owner): the issues
  labelled `quick`: `ready` issues that no other lane holds, that wait long,
  need no decision and have a short *To build*. Its session picks them from
  the free `ready` issues, oldest first, and sets the label.
* **Registry lane, `docs/briefs/registry/`** (owner): the issues
  labelled `registry`: the package registry of ADR-registry-v3 (the index
  file, `nikaia registry check`, `nikaia publish`, the index repository's
  workflows, the pages on packages.nikaia-lang.org), in the order of their
  `Needs`. The secrets and the write access are the owner's to plug in.
* **Copies lane, `docs/briefs/copies/`** (owner): the issues
  labelled `copies`: copies a `.nika` file writes that Nikaia does not need,
  their recognition by NK1350, their removal by `nikaia fix`, and the defects
  that force such a copy today. The other issues on views, ownership and
  lending stay the bug lane's. They run in the order of their `Needs`; the
  session sets a `blocked` step to `ready` once what it waits for is closed.
  No version raise (`--no-bump`).
* **Nik lane, `docs/briefs/nik/`** (owner): the issues labelled
  `nik`: the mascots by the fire on the home page, their landscape on `/nik/`
  (both `website/assets/nik/`, opened by `website/assets/js/nik.js`) and the
  data the landscape is drawn from, which comes from `nikaia check --tree` and
  `--walk`. No version raise (`--no-bump`).
* **Tree lane, `docs/briefs/tree/`** (owner): the issues labelled
  `tree`: `nikaia check --tree` of ADR-check-tree-v1, a program's syntax tree as
  small binary files, for the website's landscape and other tools. It raises no version
  (`--no-bump`).
* **Walk lane, `docs/briefs/walk/`** (owner): the issues
  labelled `walk`: `nikaia check --walk` of ADR-check-walk-v1, the checker's
  way through a program as JSON, for the website's landscape. It raises no
  version (`--no-bump`).
* **Modules lane, `docs/briefs/modules/`**: the issues labelled `modules`:
  the directories of a project as packages and `mod`s of its one crate, cycles
  between them and `[directories]` in the manifest (ADR-286 D37-D40, #538). It
  raises no version (`--no-bump`).
* **Range lane, `docs/briefs/ranges/`** (owner): the issues
  labelled `ranges`: the spelling of a range, `a..=b` and `a..<b` in every
  place and no bare `a..b` (ADR-patterns-v1 D28 to D30, #5963). It raises no
  version (`--no-bump`).

## The solver lane

* **The solver lane works against a pinned compiler** (owner).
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
  built by #4192. A landing checks only what the lane changes (owner, "A und B jetzt", #4278): a change that leaves `crates/`,
  `std/` and the Cargo manifests and locks alone is short-checked with the
  pin by the package's `nikaia test` and the compiler tests `solver_` and
  `prover_` (`SUITE <sha8> pinned: N passed`); one that touches them gets
  the full short checks. The compiler-wide checks run at the handover:
  `--handover DIR` builds HEAD's compiler and runs the watched tests of
  `it`, `nikaia test --std`, `lowered_digest_names_its_set` and `solver_`
  and `prover_`; red stops the handover.
* **The solver lane has two queues with two priorities** (owner).
  Its sub-lanes (`sat-search`, `bv`) are lanes like any other: each has its own
  mark, and the integrator takes it directly (owner). The solver
  lane itself hands over two refs:
  * **`queue/solver-fixes`, high priority**: the compiler and `std` fixes
    (and the solver lane's workflow documents) that block the solver lane,
    each a small commit on `develop`'s head. The integrator lands it like
    `queue/priority`, first, in the next round.
  * **`queue/solver`, low priority**: the solver's own work
    (`packages/logic`, its tests, its research notes). The solver works
    against its pin and does not wait for it, so the integrator lands it when
    convenient, when no other ref waits for the round, at least once a day.


## The body-steps lane

* **Body-steps lane, `docs/briefs/body-steps/`** (owner, 1 January 2027): the
  issues labelled `body-steps`: the steps of #6155 that turn a function body
  into one table of rows, from step 3 on, in the order of that issue. It owns
  `parser_grammar.nika`, `ast.nika` and `packages/parser-generator/`; what it
  finds outside its steps goes to the lane it belongs to. No speed is given up
  for a step: each one is counted against the state before it (#4099). It
  raises no version (`--no-bump`).
