1. **Most time:** the one CBMC run of `waiting_during`, which ran out of memory after 1358 s. The edit, build, clippy and pre-push took only a few minutes.
2. **Looked up:** the Kani measure recipe (harness crate, `k4512.sh`, the field-limit flag). I found it in `/tmp/claude-scratch/issue-4558/` and in the #4512 debrief. The brief could have handed me that script and harness, or a path to them.
3. **Checks:**
   - Useful: fast build, clippy, tests/compiler `--filter async_group`, pre-push, one Kani run.
   - Wasted: `cargo test -p nikaia-std --lib task::`, which has 0 tests and showed nothing.
4. **Biggest saving:** give each Kani brief the exact measure recipe: a `git archive HEAD` copy, the harness crate inside its workspace, `ulimit -v 7812500`, and `--harness X -Z unstable-options --cbmc-args --max-field-sensitivity-array-size 1024` under `timeout 1800`.
5. **What the issue lacked:**
   - `broke I5`: it has no runnable probe. It names "the probe of #4512" but gives neither the harness text nor the command line.
   - `knowledge: Core | The Kani harness of #4512 and its run script were only in an earlier run's scratch directory, /tmp/claude-scratch/issue-4558/.`
6. **Traps:**
   - `Fact: Core | Kani's cfg(kani) build of nikaia-std already prints about 8 dead-code warnings (read_into, may_run_on, ...); they are not yours.`
   - `Fact: Core | nikaia-std has no unit tests under task::, so a gate.rs change is checked through tests/compiler (--filter async_group).`
7. **Kani mode (all on 2026-12-21):**
   - `Fact: Kani mode | Measure: scratch copy from git archive HEAD, harness crate h with nikaia-std = { path = COPY/crates/nikaia-std, default-features = false } and an empty [workspace]; run cargo kani --harness waiting_during -Z unstable-options --cbmc-args --max-field-sensitivity-array-size 1024 under ulimit -v 7812500 and timeout 1800.`
   - `Fact: Kani mode | waiting_during, unwind 2, with the due insertion sort (63b92464, #4560): out of memory after 1358 s; before it, 1508 s at cf6eea488.`
   - `Fact: Kani mode | After the sort arm, the next cost is the recursion of group.rs Wake::wake_by_ref through parent.wake() (line 607, unwound 36 times), with Woken.ids Vec growth and single_lock::Mutex::lock; 44 lines of std futex_wake_all remain, source not traced.`
