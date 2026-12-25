# Measuring performance

Moved from `CLAUDE.md` (2026-11-01). For whoever measures, benchmarks or
quotes a figure.

* **Count for the trend, time only relative** (owner, 2026-12-13, #3746).
  Every trend, gate and figure over time is a count: instructions and
  mispredicted branches, from callgrind (`valgrind --tool=callgrind
  --branch-sim=yes`). On these shared machines the same binary moves by
  1.4-1.9x from one day to the next; a count does not. Wall time is allowed
  only as a ratio to other languages measured in the same run (rounds in
  shuffled order, 1.0 = the fastest, published only as the next point
  says), beside the counts and
  never in their place. No absolute figure in seconds goes into a document.
* **When a time ratio may be published** (owner, 2026-12-23, #4535). A
  ratio of wall times stands beside the counts only when all three hold;
  otherwise it is a hint in a report and goes no further.
  1. **A ratio a round.** Each round runs every program once, back to back,
     in a shuffled order. The figure is the median over the rounds of each
     round's ratio to the reference program of that round, so load that hits
     a round hits every program in it. At least 15 rounds.
  2. **The spread beside it.** The interquartile range of the round ratios
     is printed with the figure, never left out.
  3. **Three runs apart.** Three runs at least an hour apart agree within
     5 %; the published figure is the middle one, with the range of the
     three.

  Counts stay first: a gate, a trend or a claim of "fewer instructions" is
  a count, and a time ratio is a second column, never a gate. `game.nika
  --time --samples FILE --runs N` prints the figure as estimate (b), with
  its spread. What the rule leaves out, and why:
  * No load guard from `/proc/stat`: on a shared VM it does not see the
    neighbour's load (owner, 2026-12-21).
  * No pinned pairs (`--together`): they moved every estimate more than
    sequential rounds did, and changed the ratios of entries on every core
    (fasta's Rust 1.39 to 1.06-1.18; #4549, 2026-12-21).
  * Not the ratio of medians over the whole run, today's `--time` row: under
    a 3 s burst on one core it moved up to 138 thousandths, the ratio a round
    up to 72 (#4549). Five rounds of it gave fannkuch-redux 1.25 and 1.10 against
    C on two days.
  * Not the ratio of the fastest runs: its spread is narrow, but sessions
    differed by 110-121 thousandths (#4549).

  The same ratio from user plus system time moved least of all (at most 23
  thousandths), but it counts work on all cores, not the time a person
  waits, so it is a check beside the figure, not the figure.
* **The performance gate** (#2811): `nikaia run scripts/perfgate.nika`
  counts the rows of `benches/perf.baseline` (compile rows at 2 %, runtime
  rows beside their Rust entries at 1 %) with the compiler of the release
  build (incremental, as `fast`; its counts move a little with rustc's
  partition, accepted by the owner 2026-12-02), and CI's ARM build counts it
  with `perf stat` after building; `--bless` writes new counts after a change that moves them on
  purpose.
* **A counted `nikaia` gets an empty user cache** (#4593): the run that adds an
  entry to a filled cache may walk all of it (`cache_settle`), the next run of
  the same commit finds the entry and does not. On a cache of 35,000 files that
  was 35 M instructions in `check.gate` and `check.chain` alike (2026-12-22,
  3098605994, callgrind-x86_64). The gate gives each row `{work}/cache`; a
  count by hand sets `NIKAIA_CACHE_DIR` to a new empty directory.
* **A compile row measures the checker, never the growth of its input** (owner,
  2026-12-22, #4588). A program that gains a function must not fail the gate:
  * *A frozen input.* A compile row checks a file that changes only on purpose:
    a copy under `benches/compile/`, taken at one commit that the comment in
    `benches/perf.baseline` names. It is renewed only in a commit of its own,
    with `--bless`, never as a side effect of work on `scripts/`; so is a copy
    that no longer checks with today's compiler. A program still in work
    (`scripts/drive.nika`, `benches/game/game.nika`) is never a row's input.
  * *A figure per token.* The tolerance holds against instructions per token of
    all source the check read (the row's `reads` line: the program, `std`'s
    ledger, its packages), printed beside the count; a source that shrank
    alone (`rate over 2%`) is no red either. Where the count alone
    passes the tolerance the line says `count over 2%` and stays green: look
    whether the source grew or hides a slower checker, since a token of the
    ledger costs far less than a token of the program.
* **A Nikaia program runs under callgrind with `io-method = "blocking"`**
  (`NIKAIA_RUNTIME_CONFIG` naming a file that holds that line, Part III
  13.3b). valgrind 3.22 runs the executor's `io_uring_enter` wait as a call
  that does not block, under its one-thread lock, so a program that reads
  standard input waits for ever, silently, and a plain `timeout` does not
  end it (`timeout -s KILL` does; #1874: two hung runs before
  `--trace-syscalls` showed it). `benches/game/game.nika` sets it for every
  Nikaia row; a program counted by hand needs it too.
* **A criterion over a whole `lower-std` is counted on its parts** (ADR-prover-loops-v1
  D15's "at most 5 % more instructions", #1980). Callgrind takes hours on a
  whole `lower-std`, which does not fit a run, and there is no `perf` here.
  Count instead, with a before and an after binary built from the same tree:
  `nikaia check --bounds FILE` under callgrind on the std file of the site the
  change targets, and on each file whose verdicts the change moves (a
  `lower-std --bounds` with each binary, diffed). Give the figure per file and
  the sum. A phase the change adds outside the walk is cut out of the whole
  run with `NIKAIA_LOWER_TIMES=1` and `callgrind_control -d` at its
  `lower-std~ NAME ended` line. The user time of the whole `lower-std`, two
  interleaved rounds (`docs/builder-facts.md`), only checks that the parts
  missed nothing and is never quoted. A report that names the files it
  counted has met the criterion as written; that needs no `Deviation:`.
* **Against tuned Rust**, `unsafe` allowed, never against a loop this project
  wrote to lose. Each Rust program is a binary of its own: two programs in one
  binary change what LLVM inlines (it cost `tuned` 40 instructions a row).
* **Release builds on both sides, the same settings**: `opt-level = 3`, link-time
  optimisation on both or on neither, and say which. Each side is built as its
  users build it, and linked alike: a Nikaia program links glibc statically
  (ADR-static-link-v1), so the Rust one is built with
  `RUSTFLAGS="-C target-feature=+crt-static"` (with `--target host-tuple`
  where a dependency has a proc macro), or it pays about 200,000 instructions
  for the dynamic loader. Nikaia keeps its overflow
  checks; measure them off as a second row (`RUSTFLAGS="-C overflow-checks=off"`)
  rather than leaving them out.
* **The same output first**, byte for byte, or the counts mean nothing.
* **Length in tokens, not lines**: `nikaia run scripts/tokens.nika -- F...`, the
  same rule for both languages, whole files, `use` lines included.
* **A benchmark's README holds the current table and the method, not a diary.**
  Re-measuring replaces the table; how a number got there is the commit's and
  the issue's. Quote only that table, and before recommending a change from an
  attribution, check it was taken on today's code.
* **Understand a result before publishing it**: if a number moves, find out why
  (callgrind_annotate) before anything quotes it. `benches/brc/brc.nika` is the
  pattern: it builds, compares the outputs, counts and prints the table.
* **A loss against another entry is split by a control before it is blamed**
  (#1847): write the Nikaia program's own algorithm in plain Rust (scratch, not
  committed) and count it too. Nikaia near the control: the gap is the other
  entry's algorithm, and the loss names the form Nikaia lacks for it (a
  `Found:`, e.g. a run-time byte shuffle, #1845). Nikaia well above the
  control: the cost is Nikaia's own, a defect to trace with
  callgrind_annotate. Quote the control's count beside the loss (#1614:
  fannkuch-redux 516 against a control of 499 a permutation, Rust #6 81.5).

* **A program build's rustc is counted alone, through a `RUSTC` shim** (#2016):
  never callgrind a whole `nikaia build` with `--trace-children=yes` (it
  counts Cargo, every dependency's rustc and the check, prove and lower
  passes; #2005's such run did not end in two hours). Count the top-level
  `nikaia build` with `--trace-children=no`, and rustc with a shim script set
  as `RUSTC`: Cargo hands it to the wrapper, which runs it in rustc's place;
  the shim runs the real `rustc` under `valgrind --tool=callgrind
  --trace-children=no` only when its arguments hold `--crate-name NAME` of
  the program's crate, and plainly otherwise (`-vV` too). About two minutes
  for the solver program. A store hit runs no rustc at all (ADR-021 D14), so
  a cold figure needs Rust that changed or the `rustc/` store moved aside.

* **A JVM caller is counted as a difference, with its JIT flags named**
  (#1337). A JVM's own start costs tens of millions of instructions, more
  than any crossing, so one run means nothing: count the same program twice
  under `valgrind --tool=callgrind --smc-check=all --trace-children=no`, once
  with a loop of N calls and once with N = 0, and divide the difference by N.
  The loop calls a no-op entry point (`pub extern fn nothing() sync {}`)
  through the generated binding, so the figure is the crossing alone. The JIT
  decides what is counted, so its flags are fixed and quoted with the figure:
  `-Xbatch -XX:-TieredCompilation -XX:+UseSerialGC -XX:CICompilerCount=1`
  (compiled before it runs, by C2 only, one thread), and a warm-up loop of
  the same fixed length (20 000 calls) runs before the counted one in both
  runs, so that both count the compiled crossing. The Python and Node
  bindings are counted the same way, with their interpreter's version named.
  The first figure (2026-11-17, OpenJDK 21.0.12 with `--enable-preview`, the
  `java.lang.foreign` that Java 22 makes final; the compiler at
  `--profile fast`): 822,513,063 Ir at N = 0 and 882,972,451 at N = 200,000,
  so about 302 instructions per crossing, the library's own entry wrapper
  included. A figure on Java 22 replaces it when it is counted.

* **Against another solver, count what is solved, then instructions; memory
  with its floor; time only beside** (#1338, ADR-270 D17).
  `nikaia run scripts/solver.nika -- compare` runs ours, z3 and cvc5 under one
  wall-clock limit per file and reports, per family, solved, wrong (against
  the file's status, and disagreements between the solvers) and PAR-2 (a
  file not solved counts twice the limit). PAR-2 there is in seconds, so it
  is a ranking, never a figure to quote: the figure is `--instructions`, the
  same run under callgrind, on the fixed sample `tests/solver/sample`. Peak
  memory is the child's `maxrss`, which Linux never reports below the
  runner's own high-water mark (ADR-368 D3): the header names that floor, and
  a value at the floor reads "at most the floor", not the solver's size.
  Memory under `--instructions` is valgrind's and is not quoted.
* **A change to the solver keeps the milestones** (#4997).
  `nikaia run scripts/solver.nika -- milestones [DIR]` runs the files of
  `tests/solver/milestones.txt` in the set `fetch-sat` wrote (default
  `target/satcomp`), each under the budget of conflicts its line states, and
  names every file lost; any lost file makes it exit 1. `--open` also runs the
  files that only kissat or CaDiCaL solves and names each one reached. It runs
  by command, not in the test suite.
* **A tuned value is judged on families it never saw** (#4997). `search` and
  `tune` put all files of a family on one side; `split` prints the two sides
  and `--swap` exchanges them, so that both runs together judge every file.
* **A wall-clock limit is judged by counts, and with a margin** (#2445).
  On the shared 4-core machine one file's wall time moves by about 0.7 s run
  to run (#2401: `40_40_11_5_unsat` took 9.7-10.7 s against the 10 s limit).
  So each step of the work is judged by callgrind counts (or the rod's case
  count, `run --stats --cases N`) on a fixed budget, never by seconds, and
  the limit itself is checked once at the end with `compare`. A file within
  10 % of the limit is reported as at the limit, with the range of three
  runs, so the supervisor sees how close it is.
* **Instructions per checker analysis** (#2187, item 3 of #1625).
  `nikaia run scripts/analysis_cost.nika` runs `target/fast/nikaia lower-std
  --findings` under callgrind, collecting only inside the check walk of each
  file (`check_walked_walk`), and prints one row per analysis: handles
  (ADR-312), outside data (ADR-prover-refusals-v1), bounds (ADR-prover-walk-v1), proofs, views, lints,
  then *rest of the walk* and *the walk*. It takes hours (valgrind runs the
  whole command); `--read FILE` reads an output kept from an earlier run,
  `--sysroot DIR` checks a cut of the package laid out as the checkout.
  An analysis counts the calls into its functions (each `@inline(never)` in
  the `.nika` source, listed in the script's `analyses()`) from a function
  that is not its own, so nothing is counted twice. Handles and lints run
  woven into the type walk: their rows hold the functions they call, and
  what they record on the way (each read the `.clone()` lint notes) stays in
  *rest of the walk*, with the type walk itself. So read a row as a floor of
  that analysis's cost, and compare one row across two runs or two package
  sizes, not rows against each other. *Per line* divides by the lines of
  the package's `.nika` files (`--lines N` to say otherwise). A function
  added to an analysis needs `@inline(never)` and its name in `analyses()`,
  else its cost lands in *rest of the walk*.
* **The same per file** (#2649): `nikaia run scripts/analysis_cost.nika --
  --files` runs the package's check on one thread (`NIKAIA_LOWER_THREADS=1`)
  with a callgrind dump after the ledger (`infer_package_checked`) and after
  each file's check (`check_tools_file`), and prints one row per file: its
  lines, then the instructions of each analysis inside that file's walk,
  the rest of the walk, the walk and the walk per line. A second table cuts
  the files, sorted by lines, into four quarters of equal count and gives
  each analysis's instructions per line in each: a row that rises from the
  small quarter to the large one grows faster than the lines. The package
  stays whole: every file is checked with the others beside it, as
  `lower-std` does; only the counting is per file. A dump is matched to its
  file by the order `lower-std --findings` checks them on one thread (by
  name, then the most bytes first), so the files must not change during the
  run. `--sample N` (at least 7) prints only N rows: the smallest file, the
  5 largest and the rest at evenly spaced ranks by lines; the quarters are
  always over every file. `--files --read FILE` reads the dumps `FILE.1`,
  `FILE.2`, ... of an earlier run. Callgrind cannot switch its
  instrumentation on at a function (only collection, `--toggle-collect`;
  the client request that switches it is Rust), so the run instruments the
  whole command and takes as long as the whole-package run: 3 h 45 min on
  2026-11-22 (develop `9fe994126`). Read the dumps only after it ends,
  because they appear one by one while it runs. Dump 1 holds the ledger's
  walks of every file in one sum. A cost fixed per file makes the quarters'
  ratio fall with size, so a third table fits each analysis as `fixed + per
  line × lines`, and gives the slope over the smaller and the larger half
  of the files. A slope that rises from the smaller half to the larger
  grows faster than the lines (`docs/analysis-at-scale.md`).
