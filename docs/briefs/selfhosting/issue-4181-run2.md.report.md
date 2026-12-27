Result: done
Files: crates/nikaia-std/src/par.rs crates/nikaia-std/src/process.rs crates/nikaia-std/std.contracts crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/par_iter_stack_bytes_sizes_the_workers_stack.nika tests/compiler/tests/par_iter_stack_bytes_sizes_the_workers_stack.stdout tests/compiler/tests/par_iter_stack_bytes_below_the_least.nika tests/compiler/tests/par_iter_stack_bytes_below_the_least.stops tests/compiler/tests/std_process_spawn_group_kill_ends_the_group.nika tests/compiler/tests/std_process_spawn_group_kill_ends_the_group.stdout
Commit: par_iter(stack_bytes:), process::spawn(group:) and Child::wait_timeout (ADR-host-primitives-v1 D2, D3)
Body: m1 is a27cf911 (crates/nikaia/src/build_env.rs, host.nika). m2: the par_iter walk takes stack_bytes: i64 beside limit:, with workers on a pool of that stack (par.rs pool_of keyed by workers and stack; below 64 KiB it panics, naming the option); at limit: 1 the walk runs on the caller's thread, so there the value is only checked. m3: spawn(group: true) starts the child in its own process group (unix process_group(0)) and kill then ends the group (elsewhere kill ends the child); wait_timeout(d) hands back null while the child runs. Rust added for #557/#125: build_env.rs, the par.rs stack pool, process.rs group/kill_group/wait_timeout, all platform primitives (ADR-platform-layer-v1).
Fixes: #4181
Tests: new par_iter_stack_bytes_sizes_the_workers_stack, par_iter_stack_bytes_below_the_least, std_process_spawn_group_kill_ends_the_group, a_package_reads_a_build_constant_through_its_own_rust, all pass --both-settings; filter par_iter 31/31, std_process_spawn 3/3; clippy -D warnings clean; lower-std fixpoint holds
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Platform primitives for the toolchain's moves: build constants through one Rust accessor each, `stack_bytes:` on `par_iter`, `process::spawn(group:)` and `Child::wait_timeout` (ADR-host-primitives-v1 D1-D3).
Issue: fits docs/issues.md as amended on 2026-12-20; m4-m6 dropped or done per the ADR
Owner: none
Comment: none
Friction: a cargo build failed at link with rust-lld undefined hidden symbols (anon.*.llvm.*) from a stale libnikaia rlib; removing the incremental directory alone did not rebuild it, touching crates/nikaia/src/lib.rs did
Disk freed: none (cache 1.9G, disk 35G free of 252G, no new entry over 100 MB)
Reviewed: 022ea3314b79fb8bb036d37cdd890b2f3bf3f934cb4a58f35a75c0e202e46b60
Pushed: local 8743a77c90a8b22184ea93d832eb2068c9d9371d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
