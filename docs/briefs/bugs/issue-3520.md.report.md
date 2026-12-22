Result: done
Files: crates/nikaia-std/src/task/gate.rs tests/compiler/tests/admission_reads_the_machine_once_per_many_starts.nika tests/compiler/tests/admission_reads_the_machine_once_per_many_starts.stdout
Commit: Admission keeps the machine's figures: read once per 1024 asks and before a refusal, not at every start
Body: load_of (task/gate.rs) read /proc/self/fd, /proc/self/limits and the cgroup/meminfo memory figure at every ask, and a strategy that admits one at a time asks at every start. Now kept() returns the figures of the last read_machine(), which runs at the first ask and once per READ_EVERY = 1024 asks (process-wide atomics). decided() wraps every ask (room_in, admission_first): where a decision on kept figures starts none, fresh_for_refusal() reads the machine again and, if the figures differ, asks once more on the fresh ones (with the task counts zeroed, since the first ask took them). So a refusal is always made on a fresh read. The memory figure is kept the same way: it cost the same per start. Callgrind 2026-12-20 on HEAD 969b5a6a4, the Found's probe (par_iter of 20000 elements, limit 64, 63 held tasks, a strategy starting 64 - running), dev build: before 1,232.3M Ir total, load_of 765.0M inclusive (38.4k Ir per start); after 198.6M total, Admitting::start 7.57M inclusive (380 Ir per start: GateState::load 196 of it, the /proc read amortized to about 40). Rust reference (from #3511): 40.9M total. Rust changed in place in the std runtime (platform reads, ADR-platform-layer-v1), for #557 / #125.
Fixes: #3520
Tests: new admission_reads_the_machine_once_per_many_starts at --both-settings: ok. On the unfixed gate.rs it printed "13520 reads for 3000 starts" (syscr of /proc/self/io); fixed: 38 reads. tests/compiler --filter admission (10), par_iter (29), strateg (9), adaptive (1): all ok. cargo clippy -p nikaia-std --all-targets -D warnings clean; cargo fmt --all; pre-push: index, fmt, adr-refs, badges, version, area-tests green; expectations red on 2 of 980 tests, let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it: each expects a move refusal (.stderr) but builds and runs, and fails the same on $NIKAIA_OLD (HEAD 969b5a6a4) on this tree. It is a checker stop that a runtime gate.rs change cannot touch, so it is red on develop, not this change.
Gate: green
Deviation: the supervisor's comment says load_of should "count the descriptors the runtime opens and closes itself" between reads. Not built: the runtime has no one place that opens and closes descriptors. Files, sockets and processes are opened in fs.rs, net.rs, process.rs, io.rs and rt/readiness.rs, and closed when user code drops a std type. So between reads (at most 1024 asks) a strategy sees the last read's count. A refusal still reads fresh, as the decision requires.
Found: none
Needs: none
Changelog: A task start no longer reads /proc: admission keeps the descriptor and memory figures, reads them once per 1024 asks and before a refusal, so a start costs about 380 instructions instead of about 38,000.
Issue: broke I7: the Found named only the descriptor count; the memory figure (cgroup memory.max or /proc/meminfo) and /proc/self/limits were read at every start too, and cost as much
Owner: none
Comment: none
Friction: the first pre-push run was cut off with the session; it was run again in the background.
Disk freed: scratch probe target removed; target/nikaia-project-tests 1.4G, disk 31G free, no new cache entry over 100 MB
Reviewed: 4fefa9df7671392d916f0779777e6fe68b5c6cd7cd5644c86328acd9ec7c5ea2
Pushed: local 074439a9b1a7f4a6759e0aa26e1c1d222199e10c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
