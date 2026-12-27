Result: done
Files: crates/nikaia/src/main.rs crates/nikaia-std/src/rt/mod.rs crates/nikaia-std/std.contracts crates/nikaia-std/src/runtime/run_config.nika crates/nikaia-std/src/runtime/lowered/run_config.rs crates/nikaia-std/src/runtime/lowered.rs
Commit: The compiler counts its allocations: mem::allocations() reads the thread's requests in a nikaia test --std block, and rt's one-runtime test is one
Body: Cause traced: task_block::allocations reads TALLY, which only block::Counting's alloc/realloc raise, and crates/nikaia/src/main.rs declared no global allocator. main.rs now declares `#[global_allocator] static NIKAIA_HEAP: nikaia_std::block::Counting` (the two host lines EMIT_PROGRAM_COUNTING_HEAP writes into every program). rt/mod.rs there_is_one_runtime_and_it_is_already_running moved to a test block of runtime/run_config.nika: a second rt::handle() requests 0 allocations, rt::Runtime::build(rt::UserCode::Sequential, config_default()) requests more, and io_workers >= 1 (ADR-303 D4, ADR-400 D1). std.contracts describes rt::Runtime, rt::UserCode, rt::handle, rt::Runtime::build (keeps = ["config"], it stores it) and rt::Runtime::config, all pub = false; Runtime::build became pub(crate). Rust added: the two allocator lines and `pub(crate)`. Callgrind Ir before -> after (old vs new binary, HEAD copy): check runtime/run_config.nika 2,429,946,231 -> 2,520,376,240 (+3.7 %); check packages/yaml/src/main.nika 6,570,450,567 -> 6,833,849,815 (+4.0 %); lower-std, all cached, 1,047,880,815 -> 1,054,173,682 (+0.6 %). The rise is in malloc/free's wrapper (count + tally per request), no single hot spot.
Fixes: #2338
Tests: nikaia test --std --filter there_is_one fails with the global_allocator lines commented out (FAILED: it panicked, the count stayed 0) and passes with them; nikaia test --std all 122 ok; cargo test -p nikaia-std --lib rt:: 9 ok; clippy --all-targets clean; cargo fmt; lower-std fixpoint (second run: already what this compiler lowers); pre-push green
Gate: red cost: the checks are all green, but the issue says a rise above 1 % is reported to the supervisor before pushing, and one compile rises 3.7-4.0 % (figures in Body); hold the push for the supervisor's decision
Deviation: none
Found: none
Needs: supervisor decision: accept the +3.7-4.0 % instructions per compile (`nikaia check` of one file) that the counting allocator costs, which #2338's comment asks to hear before pushing
Changelog: The compiler counts its own allocations: `mem::allocations()` and `mem::usage()` read the calling thread's requests in a `test` block of `nikaia test --std` (ADR-400 D1), so std's own tests can count, and the one-runtime check of ADR-303 D4 is a test block. Costs about 4 % instructions on a check.
Issue: complete
Owner: none
Comment: none
Friction: a callgrind run of `nikaia check crates/nikaia-std/src/compiler/libraries.nika` (old binary) and one of `check packages/yaml/src/main.nika` (new) ran past 10 minutes under valgrind's default scheduler while both end in about a second natively; `--fair-sched=yes` finished, so docs/measuring.md could name that flag for the compiler's worker threads
Disk freed: scratch HEAD copy and callgrind files deleted; target/nikaia-project-tests 2.1G, / 7.5G free, no new cache entry over 100 MB
Reviewed: 7b0c2737a094fdaaddc8404b7838cbd3a0c351ad2ef9c54e1bcfd33f6dcee525
Pushed: local 62242538b7c78b96b6c6731b86200f049e7d523a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
