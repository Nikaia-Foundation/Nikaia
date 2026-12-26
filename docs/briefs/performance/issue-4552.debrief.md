1. **Most cost:** the first fix. Building rayon's global pool explicitly halved the quota reads but raised system calls (167 to 195) and wall time by 6 %. That took a redesign and a second build cycle. One 11-minute `it sequences::` run came on top.
2. **Looked up:** ADR-372 D1/D6, ADR-threads-v3 D2/D6/D9, ADR-327 D9, rayon-core's `build_global`, and where a method's omitted option gets its default (`method_options` in `check_fallible.nika`).
3. **Checks:** strace, callgrind, wall-time A/B, program tests, std and `it` tests, clippy, `lower-std`, pre-push. Wasted: one program-test call refused for `--skip`, one A/B on a stale binary after a failed probe build, and one pre-push that went red on a warning in my own test. `--both-settings` caught a lost `#[track_caller]`.
4. **Change that would save the most:** builder.md should say to measure the issue's own figure on the smallest draft before writing tests, also when there is no *Measure* line. It should also drop `--skip` for `nikaia test`.
5. **Issue lacked:**
   - `broke I5`: the probe names a binary built from `queue/fannkuch`; develop's `speed.nika` has one thread and makes 68 calls, so the probe as written shows nothing there.
   - `rules-gap`: no target for the call count; most of the gap to C is thread start, which this fix can't remove.
   - `knowledge: Core | A par_iter walk runs on rayon's global pool, separate from the task pool in rt/pool.rs.`
6. Traps:
   - `Fact: Core | rayon's build_global waits until every worker is up, its lazy start does not: 85 us more on a small fold (2026-12-22, draft on dbf8ee1a1).`
   - `Fact: Core | A closure inside a #[track_caller] function loses the caller's line, so a check that panics there names std's file.`
   - `Fact: Core | nikaia fmt on emit_core_calls.nika rewrites about 1400 lines (#4100); keep only your hunk.`
7. Next builder:
   - `Fact: Program start-up | Key files: crates/nikaia-std/src/par.rs (sized, on_workers), rt/mod.rs (walk_threads, user_cores, settings).`
   - `Fact: Program start-up | Measure with strace -f -c BIN, median of 20 runs since futex and sched_yield vary; strace -k -e trace=openat names the caller.`
   - `Fact: Program start-up | A 4-element par_iter().fold on 4 cores: 146 calls, 3 cgroup opens (2026-12-22, build before the final limit-check edit of 3a9d7f37); 167 and 6 at dbf8ee1a1.`
