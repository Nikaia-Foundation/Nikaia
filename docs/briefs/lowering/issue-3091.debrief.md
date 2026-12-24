1. **Most turns or time:** working out why the first count said "2 units walked" when later runs said 1. The difference was the cache: a cold `comptime-value` cache adds a walk of the build-time program for `default_limits()`. Finding that took a callgrind run of about 8 minutes, two gdb watchpoint runs, and two temporary Rust debug dumps, each needing a build.

2. **Looked up:** where `WALKED` is counted (`bounds::proven`, inlined, so a gdb watchpoint was needed rather than a breakpoint). That `NIKAIA_PROVER_COUNTS` turns off reading the walk cache. That a computed default is evaluated by building a separate sub-program (`comptime_run ComputeHost::derived`). That #3092's fix (c0268e016) was already on develop. The issue's last comment did not say it had landed.

3. **Checks run:**
   - Useful: the probe on cold and warm caches, the cache-part removal runs, the gdb watchpoint, the debug question dumps, the fails-before run (a hand-edited lowered order), `nikaia test --both-settings --filter`, and `pre-push`.
   - Wasted: the callgrind run. Without the counting env var it read the walk cache, so it showed no walks. The first gdb run was also lost, because the symbol suffix changed after a rebuild.

4. **One change that saves the most:** a line in builder.md saying a walk count reported with `NIKAIA_PROVER_COUNTS` must be compared on a warm cache. A cold cache also counts the build-time programs for `comptime` values.

5. **What the issue lacked:**
   - `broke I13`: the last comment ("3 walks, was 4") did not name the fixing commit for the defaults part (c0268e016, Fixes #3092), which had landed the same day.
   - `knowledge: Ledger and bounds proofs | "units walked through loops" also counts each comptime build-time program's unit, so a cold cache reads higher than the file alone.`

6. **Traps:**
   - `Fact: Probes | A gdb watchpoint on the mangled `bounds::WALKED` symbol (found with nm, its .llvm suffix changes on every rebuild) gives the stack of each walk through loops, since `proven` is inlined.`
   - `Fact: Measuring | Callgrind without NIKAIA_PROVER_COUNTS (or NIKAIA_FRESH_WALKS) reads kept walks from the user cache, so it shows no walk cost.`

7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | The handover of a unit's proof is bounds.rs proven_for_lowering / proven_taken / question_asked, and the order of passes is ledger_items.nika ledger_infer_package.`
   - `Fact: Ledger and bounds proofs | benches/lowering: NIKAIA_CACHE_DIR=C NIKAIA_PROVER_COUNTS=1 nikaia lower --no-cache src/main.nika gives 1 walk warm and 2 cold (one is the comptime program of 88 items) (2026-12-19, HEAD c6534d77f, run issue-3091).`
