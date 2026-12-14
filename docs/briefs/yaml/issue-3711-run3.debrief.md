1. **Most time:** three rounds on the new test program's own slips, each a full `nikaia test` run. I passed borrowed list items to `process::run`, called `check` without a file, needed brackets around `??`, and put a pausing call in an `assert`. I also started the first run twice by accident.
2. **Looked up:**
   - Run 2's report and debrief, to learn what was left.
   - That #3753 had landed (checked-text without rayon), found by grepping `git log`, since the prompt did not list its state.
   - How `bench.nika` builds `load.off`: `RUSTFLAGS='-C overflow-checks=off' nikaia build`.
   - The Cargo stand-in pattern in `std_compiled_once.nika`.
3. **Checks:**
   - Useful: the `nm` count on a scratch build of yaml `load`, the new test plus run 2's test with `--both-settings`, and pre-push.
   - Wasted: the duplicate background run, and the two runs that failed on my own test-program errors.
4. **One change:** a run that follows a supervisor note ("runs once more after #N") should list that #N's state and the exact measure command in its brief.
5. **What the issue lacked:**
   - `broke I3`: the prompt's state list left out #3753, which this run waited on.
   - `knowledge: Runtime parts | after #3753, yaml load.off still imports dlsym, which is D10's lazy lookup and not a runtime part, and syscall, which any Rust program imports.`
6. **Traps:**
   - `Fact: Core | nikaia check needs a FILE argument even inside a project (exit 2, clap usage), unlike build/run/test.`
   - `Fact: Core | an assert condition may not call anything that pauses, file I/O included (NK1194); assert on a pure fn.`
   - `Fact: Probes | a `[command]` list built from a `for` over literals holds views, and process::run's `keep args` refuses it (NK1102); map each item through f"{a}".`
7. **Runtime parts:**
   - `Fact: Runtime parts | measure: copy benches/yaml/load/load.nika into a scratch project, run RUSTFLAGS='-C overflow-checks=off' nikaia build, then nm -D --undefined-only target/nikaia/bin/load.`
   - `Fact: Runtime parts | yaml load imports 80 undefined symbols, none of them pthread_create, sched_getaffinity, eventfd or opendir (2026-12-13, HEAD c78ee0746).`
   - `Fact: Runtime parts | one_std_build_for_programs_with_and_without_tasks counts nikaia-std compiles across check/build/run/test of both shapes: 1 (2026-12-13, d0110abb).`

The new test file changed on disk after my commit, and I did not look at what changed.
