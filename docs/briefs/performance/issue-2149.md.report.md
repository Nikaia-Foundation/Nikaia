Result: done
Files: crates/nikaia-std/src/compiler/comptime_tree.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/comptime_tree.rs crates/nikaia/src/comptime_run.rs crates/nikaia/src/grammar_run.rs tests/compiler/tests/a_comptime_value_follows_its_dependency.nika tests/compiler/tests/a_comptime_value_follows_its_dependency.stdout tests/compiler/tests/a_comptime_value_is_found_before_its_program_is_written.nika tests/compiler/tests/a_comptime_value_is_found_before_its_program_is_written.stdout
Commit: A comptime value unchanged since the last check is read from the user cache before its build-time program is written (ADR-321 D4)
Body: New Nikaia entry `comptime_value_computed` (comptime_tree.nika, not `sync`, so it may use `std::fs`) asks the in-memory `remembered`, then reads `user_cache_dir()/comptime-value/<sha256 of host.value_key>/answer`; a hit is decoded and remembered; a miss runs `comptime_computed` (now handing out the answer text in a `mut answered` parameter) and writes the answer beside-then-rename with `comptime_bundle_write_if_changed`; the entry is marked with `use_entry`. Rust (`comptime_run.rs`) calls it through `block_on` and adds the host methods `value_key`, `user_cache_dir`, `use_entry`, `unique_beside` (the last three one-line delegations as `BundleHost` has them); `BuildTimeDir::bundle_stamp` in grammar_run.rs. The key: the files' `program` and `package` as `Debug` prints them with every `Symbol(N)` written as its name (`named_print`), the file index, the name, the value and type (named the same way), the bounds, `compiler_identity()`, the toolchain, the bundle's stamp and the CPU level (always, not only where `target::has` is reached: a level change is only a miss). Dependency files are among `ComputeHost.files` (with their `package`), so item 3 needed nothing added; its test shows it. Callgrind on the issue's probe (blocking io, second run): literal 163,885,792; `square(12)` hit 170,358,861 (+6.5 M, of which the bundle record 5.8 M); neither `emit_program` nor `derived` is called.
Fixes: #2149
Tests: both new tests pass under `--both-settings`; both also pass on the unfixed binary (the old compiler kept no value cache, so values were always right there: the tests guard against a stale hit, not a gap); `nikaia test --filter comptime --filter build_time --filter claim` 28 passed; `cargo test --test it -- comptime build_time grammar_at_build_time dsl_grammar` 114 passed; clippy, fmt, pre-push green; lower-std fixpoint clean.
Gate: green
Deviation: item 1 does not reuse the in-memory key's files hash: `printed_hash(&self.files)` prints each file's `InternerContext`, whose `lasso` map uses `ahash::RandomState` (winnow-grammar interner.rs:7), so its order and the hash differ in every process and a disk key built on it would never hit; the key reads the names instead. Item 2's test uses the shared user cache, not its own `NIKAIA_CACHE_DIR`: its own dir builds the bundle cold (some forty crates) per run; the key is by content, so sharing is safe. Three host methods besides `value_key` (delegations), since `user_cache_dir`, `use_entry` and `unique_beside` are not on `ComptimeComputeHost`.
Found: none
Needs: none
Changelog: A `comptime` that calls a function and whose program did not change since the last check is read from the user cache (`comptime-value/`) before its build-time program is written: a second `nikaia check` of the issue's probe costs 170 M instructions instead of 424 M.
Issue: wrong I7: item 1 says the disk key is the key `remembered_key` already builds, but its files hash prints the interner, whose map order is random per process (ahash RandomState), so it cannot key a cache across processes; broke I5: the test of item 2 asked for its own NIKAIA_CACHE_DIR without weighing the cold bundle build it costs
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G, / 7.0G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: 17346d525b919a925d361dd222d278ce0d26c9f33a09c4cf4db3285f1b2fde02
Pushed: local 44bcb64cd56c4774b54d289b0029bbf0bcbd5df9
Supervisor: 2026-11-19: auto-accepted (Result/Deviation as written)
