1. **Most turns and time:** the fix needed three cold build cycles of about 10–20 minutes each, because `lower-std` re-proves after a change to `comptime_tree.nika`. Each cycle turned up a new layer of the bug:
   - the build-time program saw only `scope[0]`;
   - a folded `comptime` keeps its value in `constant`, not `built`;
   - the sub-program wrote `let`s only for file-level comptimes;
   - the cache was keyed without the copy's values.
   
   Before that, the E0277 lowering oddity (`&Text == Text`) took a time box. The run ended after the dry run: **step 2 is not committed.** Step 1 (`1d24f5fd`) is the only commit. The working tree holds the finished, tested fix, and `issue-4105.md.report.md` holds the reviewed Files list.
2. **Looked up:** the path from comptime to sub-program: `check_host.compiled_build_time_value` → Rust `comptime_run::compute` → `comptime_tree.comptime_sub_program` / `comptime_constants_as_lets`. Also the cache keys (`remembered_key`, `value_key` in `comptime_run.rs`) and the turn-copy precedent (`check_program_turns`).
3. **Checks run:**
   - the probes p2/p3/p6/p7/p8/q1 on HEAD's binary and on mine;
   - `test --both-settings --filter comptime`, run twice: the first found the cache bug, the second gave 39 passed;
   - `test --known`, `pre-push` and the commit dry run.
   
   Wasted: the first probe runs, which used the stale `target/fast` binary, and its `fmt`, whose output I had to undo.
4. **One change to builder.md:** say that `target/fast/nikaia` may be older than HEAD, and that probes and `fmt` should use `target/bins/<HEAD>/nikaia` or a fresh build.
5. **What the issue lacked:**
   - `rules-gap`: it said nothing about the build-time sub-program or its cache key, which decided whether the fix was right.
   - `knowledge: Lowering | comptime_tree.comptime_sub_program declares only file-level comptime items, so a function-local value read by a build-time call needs its own let.`
6. Traps the next builder will meet:
   - `Fact: Core | target/fast/nikaia can predate HEAD; its fmt reindents unrelated hunks, so use target/bins/<head-sha>/nikaia until you build.`
   - `Fact: Lowering | a literal comptime is folded and keeps its value in CheckLocal.constant, not built; read both with host_known.`
   - `Fact: Lowering | the build-time cache keys (remembered_key, value_key) hash only bound, value and type, so any value that differs per copy must go into the bound text passed to them (comptime_remembered_as).`
7. `Fact: none` (no topic section; the figure measured is a cold `lower-std` plus build cycle of about 10–20 minutes after a change to `comptime_tree.nika`, 2026-12-19, uncommitted tree on 1d24f5fd).

Not committed: the step-2 commit has to be run with `target/fast/nikaia run scripts/commit.nika -- docs/briefs/regex/issue-4105.md.report.md`. Before that, the report's `Disk freed:` line still has to be filled in.
