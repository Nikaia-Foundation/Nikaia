Result: partial
Files: crates/unsafe/task-block/src/lib.rs tools/kani.nika tests/compiler/tests/kani_driver_names_a_refusal.stdout
Commit: Kani mode: task-block hands out each allocation as its own object under cfg(kani) (ADR-proof-kani-v1 D4 amendment 3, ADR-platform-layer-v1)
Body: Under cfg(kani) Where::allocate returns Global.allocate(layout) (exact layout, one CBMC object each) and take_space takes no region; the block takes no segment, its filter stays 0, so every free and growth goes to Global. tools/kani.nika prints "allocator: one object per allocation (ADR-proof-kani-v1 D4 amendment 3)" after the thread-end line; kani_driver_names_a_refusal.stdout gains it.
Part: #4328
Tests: Rust probe (bare map_table_with_capacity::<(i64,i64),raw::Block>(1) + find_or_insert inside task_block::enter(&block)): native held()==65536; cargo kani 0.68.0 with the change, --max-field-sensitivity-array-size 1024, ulimit -v 8000000: VERIFICATION SUCCESSFUL 0/7150 failed, held()==0, 29.2 s (2026-12-20, e3b841954+change); check-unsafe-crates.sh task-block fmt/test 30/clippy green, miri 30 + tree-borrows 30 green (miri installed by hand); kani_driver_names_a_refusal ok; kani_mode_off_writes_the_same_rust ok
Gate: green
Deviation: step 4 (tests/compiler test of the bumped map probe inside an entered block) not built: no Kani-mode harness enters a block; the Done-when probe was run as a Rust crate instead
Found: Kani mode writes no harness for an async fn, so a block-entering program cannot be checked: `fn in_task(n: Int) -> Int { let h = async bumped(n) catch { -1 }; let k = n + 1; return h + k }` under `tools/kani.nika` proves only `__nikaia_kani_bumped`, `in_task` lowers to an async fn without harness (ADR-proof-kani-v1 D7 names sync functions with contracts only); no decision yet on how a harness enters a task block
Found: `nikaia test --kani` on `xs.par_iter().map(fn(x) { bumped(x) }).collect() catch { [] }` (lowers to nikaia_std::par::in_block, rayon) panics kani-compiler: "Kani unexpectedly panicked at kani-compiler/src/intrinsics.rs:243:17"; runs natively ("1 1"); cause unknown (suspected a rayon/crossbeam intrinsic Kani 0.68 does not model; settle with cargo kani on a bare rayon::join harness)
Changelog: Kani mode: under cfg(kani) task-block gives each allocation its own object, so CBMC tracks a block's bytes; the run output names "allocator: one object per allocation".
Issue: ok, but step 4 assumes a Kani-mode harness can enter a block, which none does today (async fn has no harness, par_iter ICEs Kani)
Comment: #4328 Done-when probe as Rust crate: native held()==65536, under cargo kani with the change 0/7150 failed, held()==0, 29.2 s; step 4 waits for a harness that enters a block
Friction: check-unsafe-crates.sh fails on a host without cargo-miri (needed `rustup component add miri rust-src --toolchain nightly`); tools/kani.nika refuses an absolute --project path
Disk freed: scratch probe targets removed; nikaia-project-tests 926M, / 23G free, no new entry over 100 MB
Reviewed: 5fb736a8082a4f8c88df65b30803b11db897344f479ee3d5fc2e70bfcaa9cad7
Pushed: local 73ba188fd7e0524bbe969faa8e07022ff3f69cd3
Supervisor: 2026-12-20: accepted as partial; steps 1-3 built (73ba188fd); step 4 decided in ADR-proof-kani-v1 D6 amendment 2 (df66c4a45) and filed as #4414; the par_iter ICE filed as #4415, the absolute --project path as #4416
Needs: #4414
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Needs: #4414
