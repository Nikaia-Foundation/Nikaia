Result: done
Files: crates/nikaia-std/src/par.rs crates/nikaia-std/src/tasks.rs tests/compiler/tests/known/par_iter_runs_on_at_most_cores_threads.nika tests/compiler/tests/known/par_iter_runs_on_at_most_cores_threads.stdout tests/compiler/tests/par_iter_runs_on_at_most_cores_threads.nika tests/compiler/tests/par_iter_runs_on_at_most_cores_threads.stdout
Commit: std: walks, folds and pool tasks run on a rayon pool sized at task::cores(), not rayon's global pool
Body: Traced with `strace -f -k -e openat` on the issue's probe: the second opens of /proc/self/cgroup, cpu.cfs_quota_us and cpu.cfs_period_us come from `rayon_core::registry::global_registry`, whose Registry::new calls `available_parallelism` again; the first opens come from `nikaia_std::rt::may_run_on` via `user_cores`. The same global pool broke ADR-372 D1: at `user-pool = 2` a `par_iter` walk ran on as many threads as the process may use. Now `par::user_pool()` is a rayon ThreadPool of `task::cores()` threads, made at first need. `Run::limited`, `on_workers`, `on_stacked` and `tasks::spawn_on_pool` use it instead of rayon's global pool. A walk asked from a rayon worker stays on that worker's pool, so a fold's `limit:` still caps the walks inside it. `build_global` was tried first and dropped: it waits for every worker to start, and sched_yield rose from 3-16 to 34-123 a run. Rust changed only in the existing runtime around rayon, for #557 / #125. The rest of the gap to C is Rust's lang_start (/proc/self/maps, sigaltstack and the SIGSEGV/SIGBUS handlers per thread) and the task-block allocator's 4 MB refill, outside this issue.
Fixes: #4552
Pushed: local b200bd86b
Tests: the new test failed on the unfixed std (`threads at most cores: false`, three runs) and passes now; `nikaia test --known` moved it into tests/. `nikaia test --both-settings` with filters par_iter par_fold _fold rt_ detached cores walk thread stack_bytes: 338 passed, 0 failed. Re-measured on 398a47c58 (C runtime linked statically, 2026-12-22): fannkuch speed.nika built with `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64-v3` against a `git archive` copy of HEAD and the same copy with the fix (`NIKAIA_SYSROOT`), run as `strace -f -c BIN 3`, 8 runs each. Total system calls, median 156 -> 107.5 (125-202 -> 106-162); without futex and sched_yield, 122-161 -> 100-116; quota and cgroup opens 6 -> 3; clone3 4 both. Callgrind `BIN 3`, 7 runs each: median 335,468 -> 315,416 instructions. cargo build --profile fast, cargo fmt and cargo clippy -p nikaia-std --all-targets -D warnings are clean; pre-push: index, fmt, adr-refs and version green, badges stale (the driver's).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `par_iter` walk, a `fold` and a pool task run on a pool of `task::cores()` threads, so `user-pool` caps them (ADR-372 D1), and a program reads the CPU quota once at start-up instead of twice (about a third fewer start-up system calls in fannkuch-redux).
Issue: broke I7: the cause was marked suspected but the Found also named mmap, mprotect, futex and sched_yield counts that are Rust's runtime and thread start, not this cause
Friction: the supervisor's merge stopped the first run mid-test; the saved patch no longer applied after the merge (par.rs gained `stack_bytes:` pools, tasks.rs `spawn_on_pool`) and was redone by hand
Disk freed: 136 MB (scratch build copies); target/nikaia-project-tests 4.7G, / 17G free
Reviewed: f334787d445e050c3d264f076ade316199503be24e936b3a21c12bd506a828ea
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
