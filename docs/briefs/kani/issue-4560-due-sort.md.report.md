Result: done
Files: crates/nikaia-std/src/task/gate.rs
Commit: std: the gate's due ids are sorted by a plain insertion sort under cfg(kani) (ADR-proof-kani-v1 D4 amendment 11 item 2, ADR-platform-layer-v1)
Body: pump_due calls a new helper sort_due before dedup: not(kani) is due.sort_unstable() as before (D1), kani is a swap-based insertion sort over the u64 ids, unwound to the run's bound (D5). Platform arm per ADR-platform-layer-v1, no decision in it.
Fixes: #4560
Tests: cargo build --profile fast -p nikaia clean; cargo clippy --all-targets -D warnings clean (non-kani); the cfg(kani) build under cargo kani compiles with no new warning; tests/compiler --filter async_group 18 passed; pre-push green. Kani on a git-archive HEAD copy plus this change, harness waiting_during (unwind 2), ulimit -v 7812500, --max-field-sensitivity-array-size 1024: Out of memory after 1358 s (before this arm 1508 s, cf6eea488); sort_due is fully unwound (8 trace lines, no core::slice::sort left)
Gate: green
Deviation: none
Found: Kani D8, #4512 probe (harness `#[kani::proof] #[kani::unwind(2)] fn waiting_during() { let g = Gate::new(usize::MAX, admitted(Adaptive::new())); let w = Waiting::new(&g); let rest = Rest::new(); let fut = w.during(rest.finish()); poll once with Waker::noop() }`, nikaia-std with this commit, --max-field-sensitivity-array-size 1024, ulimit -v 7812500): CBMC out of memory after 1358 s; the sort is gone, the trace is now the recursion of task/group.rs `<Wake as std::task::Wake>::wake_by_ref` through `parent.wake()` (line 607, unwound 36 times, plus Waker::wake / raw_waker::wake_by_ref / Arc<Wake> drop_slow recursion), with `held(&line.ids).push(*id)` growing Woken.ids (raw_vec grow_one/handle_error 275 lines) and single_lock::Mutex::lock (291 lines); 44 lines of std futex_wake_all remain from a source not traced. Suspected: the parent chain of Wake is unbounded for CBMC, settled by a run with the parent wake cut under cfg(kani). It should verify (#4512); no decision yet
Needs: none
Changelog: std: under cfg(kani) the task gate sorts its due ids with a plain insertion sort, so CBMC no longer meets slice::sort_unstable; nothing changes outside Kani
Issue: complete
Owner: none
Comment: #4512 With the due sort an insertion sort under cfg(kani) (#4560), waiting_during at unwind 2 still runs out of memory, at 1358 s (was 1508 s); the sort is gone from the trace, which is now Wake::wake_by_ref's recursion through parent.wake() (group.rs:607) with Woken.ids Vec growth
Friction: none
Disk freed: scratch copy and harness target 538M; target/nikaia-project-tests 1.7G, / 6.9G free, no new cache entry over 100 MB
Reviewed: 31e1b44fa8d8ad666a9423fda3ee541f017c1ac5a7060048e129eff8bf6bc737
Pushed: local 63b9246410ff64d7e6a146335ecb27dcc5f65a58
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
