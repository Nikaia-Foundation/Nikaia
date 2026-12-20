Result: done
Files: crates/unsafe/task-block/src/lib.rs crates/unsafe/task-block/src/classes.rs crates/unsafe/task-block/Cargo.toml tools/kani.nika tests/compiler/tests/kani_driver_names_a_refusal.stdout tests/compiler/tests/a_dropped_block_vec_is_verified_by_kani.nika tests/compiler/tests/a_dropped_block_vec_is_verified_by_kani.stdout
Commit: ADR-proof-kani-v1 D4: task-block's thread-locals carry no destructor under cfg(kani), and the Kani run names the limit
Body: To build 1 confirmed: with `#[cfg(not(kani))]` on `impl Drop for Spares`, the issue's probe `h_plain` (block Vec from `any_vec::<u8, 8>()`, no forget) goes from the ICE at kani-compiler/src/intrinsics.rs:243 to VERIFICATION SUCCESSFUL (0 of 2781 failed). To build 2: `impl Drop` of task-block `Spares` (lib.rs) and `Owner` (classes.rs) under `cfg(not(kani))`, plus `[lints.rust] check-cfg = ['cfg(kani)']` in task-block's Cargo.toml as the other unsafe crates have; no other runtime thread-local destructor was reached by the probe or the map loop. To build 3: `tools/kani.nika` prints `not checked: thread-end clean-up (ADR-proof-kani-v1 D4)` once at the end of each run, on stdout and into `--out`. To build 4: `a_dropped_block_vec_is_verified_by_kani`, a plain `kani::proof` harness that drops a block Vec. The `forget` in contracted harnesses (#4121, CBMC's `--dfcc` frame check) is a separate cause and stays.
Fixes: #4210
Tests: issue probe under cargo kani 0.68.0: ICE before, SUCCESSFUL after; `nikaia run tools/kani.nika -- a_dropped_block_vec_is_verified_by_kani`: `failed: could not compile program_test` with the task-block change reversed, `proved: 1 harness` with it; #4167's map-loop crate (#2732, unwind(17)) now compiles under Kani and reaches `Checking harness __probe_bumped` (CBMC still running after 20 minutes, its result not seen); kani_driver_names_a_refusal re-recorded (gains the limit line twice: stdout and the file) and passes; task-block `cargo test` 30 passed, `cargo clippy --all-targets -D warnings` clean, `cargo build` without cfg(kani) has no warnings; Miri check not run: cargo-miri missing for nightly here, and the non-kani code is unchanged; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Kani: task-block's spare cache and thread heap carry no thread-end destructor under cfg(kani) (ADR-proof-kani-v1 D4), so a harness can allocate and drop the program's `Vec`; `tools/kani.nika` names the limit once per run.
Issue: complete
Owner: none
Comment: #4167 After the fix for #4210 the map-loop crate of #2732 compiles under Kani 0.68.0 and reaches CBMC (`Checking harness __probe_bumped`, unsupported constructs left: caller_location 1, foreign function 6); CBMC ran past 20 minutes at unwind(17) without a result in that run.
Friction: the first Kani run of the #2732 map crate ran in the foreground and moved to the background at 600 s, then the session was cut off before CBMC ended; `check-unsafe-crates.sh` fails at Miri because cargo-miri is not installed for the auto-installed nightly
Disk freed: my Kani probe targets under /tmp/claude/issue-4210 removed; target/nikaia-project-tests 767M, disk 34G free, no new cache entry over 100 MB
Reviewed: d83c08467ffb61fe08686985d52147c0a594ae5573d100e3c36885fb4cf45180
Pushed: local 3917603320418762da68d801d6cb0f7960e1ee4d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
