1. **What cost the most.** The order of output across threads. Once each thread had its own buffer, the start of a task or a `par_iter` walk printed ahead of what the starter had printed before it. I found these one at a time, from failing tests: `async_deferred_runs_from_start` (the deferred group child starts through `task::on_pool`), `stdout_per_thread`, and then the walk's "before the walk" line. Each one took a fix and another build.
2. **What I looked up.** Every place a task or walk starts: `Pool::start_task`, `start_on_pool_pinned`, `tasks::on_pool` and `on_pool_lent`, `par::Run::limited` and `fold_merged`. I also checked that D3 of ADR-output-buffering-v1 lists no "task start" point. The brief could have named these start sites and the earlier attempt that was backed out (0ac3e6aa, backed out in 630574ef).
3. **Checks run.** Callgrind at O1 and O3; strace under `script` to see what a terminal gets; `--both-settings` runs for 13 filters (stdout_, async_, task, par_, group and others); the `it` tests `cleanup_points::` and `range_spelling::`; clippy; `cargo fmt`. Two were wasted: `cargo test -p nikaia-std --lib io::`, which has 0 tests, and clippy, which is red only on develop's lowered `table.rs` (not mine). I did not run `scripts/pre-push.nika` before committing.
4. **One change.** The brief should say that per-thread buffers need an emptying point wherever a task or walk starts, and list those start sites.
5. **What the issue lacked:**
   - `broke I7`: it did not say why the backed-out attempt failed (the order tests disagreed between user-pool 1 and the default) or what would settle that.
   - `rules-gap`: no list of the order-sensitive tests to run with `--both-settings` (async_deferred_runs_from_start, stdout_per_thread, par_).
   - `knowledge: Core | ADR-output-buffering-v1 D3 has no "task or walk start" point, but per-thread buffers need one (the starter empties its own buffer, as D3.4 does for a child process).`
6. **Traps the next builder will meet:**
   - Fact: Core | A deferred group child starts through `tasks::on_pool` and `rayon::spawn`, not through `rt/pool.rs`, so an output point in the pool alone misses it.
   - Fact: Core | `cargo clippy --all-targets` is red on develop's `runtime/lowered/table.rs` (deref_addrof at lines 191, 322 and 565), which is not a builder's to fix.
7. **For the next builder in this area (Performance):**
   - Fact: Performance | The stdout fast path is `out_mine` in `crates/nikaia-std/src/io.rs`; one `state` byte (IN_CALL, HOLDING, WHOLE, KEPT) sends every unusual case to the cold `out_unusual`.
   - Fact: Performance | Measure with callgrind on 100000 × `println` into `/dev/null`. The tuned Rust BufWriter reference counts O1 39,118,614 Ir and O3 36,118,415 Ir.
   - Fact: Performance | On 2026-12-14 at commit fed36a0b, Nikaia counts O1 36,375,855 Ir and O3 35,962,503 Ir, both below the Rust reference.
