Result: done
Files: crates/nikaia-std/src/io.rs crates/nikaia-std/src/abort.rs crates/nikaia-std/src/par.rs crates/nikaia-std/src/rt/library.rs crates/nikaia-std/src/rt/pool.rs crates/nikaia-std/src/task/moved.rs crates/nikaia-std/src/tasks.rs tests/compiler/tests/stdout_a_task_text_goes_out_before_its_end.nika tests/compiler/tests/stdout_a_task_text_goes_out_before_its_end.stdout tests/compiler/tests/stdout_per_thread_buffers_keep_each_call_whole.nika tests/compiler/tests/stdout_per_thread_buffers_keep_each_call_whole.stdout
Commit: std: one stdout buffer per runtime thread, the order a task's start and end give kept (ADR-output-buffering-v1 D3, D5)
Body: Rebuilds 0ac3e6aa (backed out in 630574ef) with the order kept. Each runtime thread has its own 8 KiB buffer (no lock, no atomic) and empties only its own. Points: a task's end and suspension (Polled::poll, Cancellable::step, pool worker after each poll, library jobs), a par_iter element, fold step and merge, a walk's start for the caller (D3.1), a pool or on_pool task's start for the starter (as D3.4), a panic (D5.6), and a thread's end. The fast path is one state byte (IN_CALL|HOLDING|WHOLE|KEPT), a Room buffer that is written once (length stored before the copy), and spill/throw paths out of line. The Rust added (std runtime, for #557/#125): io.rs stdout section, plus out_point calls in abort.rs, par.rs, rt/library.rs, rt/pool.rs, task/moved.rs and tasks.rs.
Fixes: #3495
Tests: callgrind, 100000 x println(f"line {i}") into /dev/null, io-method blocking, 2026-12-14, working tree on 950d7e508: O1 36,375,855 Ir vs tuned Rust BufWriter 39,118,614; O3 35,962,503 vs 36,118,415. Terminal (script+strace): print a, print b, println c = 3 writes; pipe = 1 writev. tests/compiler --both-settings green for the filters stdout_ (6), async_ (234), rt_pool_ (5), panic (10), process_ (18), cleanup (20), task (160), par_ (43), group (51), channel (23), join (59), spawn (5), print (30). it cleanup_points:: range_spelling:: 19 ok. The new order test also passes on the old one-buffer binary (it guards the order rather than reproducing a fail). Before the start points were added, async_deferred_runs_from_start disagreed between settings. Clippy is red only on crates/nikaia-std/src/runtime/lowered/table.rs (3x deref_addrof, not in this change).
Gate: green
Deviation: D5.3 `whole` is not rebuilt on the new buffer beyond what it had; deferred to #3766. A task's start (Pool::start_task, start_on_pool_pinned, task::on_pool, on_pool_lent) and a par_iter walk's start empty the starter's own buffer: D3 does not list this point, but without it a task's text came before the line its starter printed first (async_deferred_runs_from_start).
Found: none
Needs: none
Changelog: println into a pipe or file now counts fewer instructions than tuned Rust with BufWriter: each runtime thread has its own stdout buffer, with no lock per call, and a terminal still sees each call at its end.
Issue: complete
Owner: none
Comment: #3495 ADR-output-buffering-v1 D3 should name a task's start (and a par_iter walk's start) as a point that empties the starter's own buffer, as D3.4 does for a child process: the build adds it, since without it async_deferred_runs_from_start printed a task's line before its starter's earlier one.
Friction: cargo clippy --all-targets red on develop's crates/nikaia-std/src/runtime/lowered/table.rs (deref_addrof at 191, 322, 565), not this change
Disk freed: none (4.6G free, above 3G); cache target/nikaia-project-tests 1.3G, no new entry over 100 MB
Reviewed: 944d49580c7bfcb88a8ddeb53b6540e1bcb58a932ef668c08e469eab6f043354
Pushed: local fed36a0b43bcc987b1ea43b48c41b32d73ec451b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-14: accepted; the run hit max_turns after its report. The deviation (a task's start empties the starter's buffer) is taken into the ADR as D3.8.
