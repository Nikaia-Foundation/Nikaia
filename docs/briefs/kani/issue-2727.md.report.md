Result: done
Files: .github/workflows/main-checks.yml tools/kani.nika
Commit: main-checks: a sharded job runs Kani over the test programs' emitted crates
Body: Step 2 of #2727 (step 1 is fbc33698, tools/kani.nika and its test kani_driver_names_a_refusal): main-checks.yml gets a job `kani` after `proofs_checked` (runs even if a suite shard failed, not when cancelled). It reuses the suite's artifact release-build-x64 and its rustc pinning, installs kani-verifier 0.68.0 (cached by version), runs `cargo kani setup`, then `nikaia run tools/kani.nika -- --shard K/16`, and uploads each shard's lines as the artifact kani-K. There are 16 shards: 33 programs took 456 s on 4 cores (2026-12-19, fbc33698), so 3729 programs come to about 14.5 h, past the runner's 6 h; a shard takes about an hour. The driver now names rustc's coded error (`error[E…]`) instead of cargo's `could not compile` count. The develop CI and the lowering are unchanged.
Fixes: #2727
Tests: kani_driver_names_a_refusal passes with real Kani 0.68.0 (and, with the stub on a PATH without cargo-kani, step 1); `nikaia test --kani --filter a_test_place_harness_is_verified_by_kani` passes; driver sample `--shard 7/116` (33 programs, 456 s): 22 proved (one with 1 harness), 2 "not harnessed: argument String has no Arbitrary", 8 no crate, 2 failed on E0271 (Found below); YAML parses; pre-push green
Gate: green
Deviation: the driver test runs a stand-in `cargo kani` (a sh stub that fails exactly the weakened invariant) where cargo-kani is not installed, so the test passes on the develop CI, which has no Kani; with Kani on the PATH it runs the real one
Found: Kani mode emits an untyped range whose type `kani::loop_invariant` fixes too early: `fn store() -> i64 { let mut big: Vec[i64] = []; for i in 0..<20000 { big.push(i) } return 1 }` (tests/compiler/tests/a_shared_value_set_past_its_block_is_poisoned.nika, also turn_place_sharing.nika), run with `nikaia test --kani --project tests/compiler --filter a_shared_value_set_past_its_block_is_poisoned`, gives `error[E0271]: type mismatch resolving <Range<i32> as KaniIter>::Item == i64` on the emitted `for i in 0..20000 { big.push(i); }` under the `#[cfg_attr(kani, kani::loop_invariant(...))]`; it should compile, as it does without --kani. Suspected: the Kani-mode loop emission in the lowering should write the literals' type (`0i64..20000i64`); check by editing the emitted line and re-running cargo kani
Needs: none
Changelog: Kani over the tests: a nightly job on `main` runs `cargo kani` over the emitted crate of every program in `tests/compiler`, in 16 shards, and keeps each shard's lines (proved, refused harness, Kani mode's report) as an artifact
Issue: broke I9: the first full run (job time, counts of harnesses, unwound loops and unharnessed functions) needs a dispatch on GitHub Actions, which no builder can do
Comment: #2727 The kani job is committed; please dispatch `gh workflow run main-checks.yml --ref main` once it reaches main, and record the job time and the counts from the artifacts kani-0..15 (`grep -c ': proved:'`, `grep -c 'unwound'`, `grep -c 'not harnessed'`, `grep -c 'refused'`). The local estimate is 14 s per program, about an hour per shard of 16
Friction: target/fast/nikaia predated HEAD, so every run used target/bins/e3bbbb3152de/nikaia; Kani's Failed Checks lines come in no fixed order between runs, so the driver sorts them before naming the first
Disk freed: scratch deleted; target/nikaia-project-tests 568M, no new entry over 100 MB; ~/.cache/nikaia/test-places 265M; / 46G free
Reviewed: 065daa491c598b3ce438f80e0c287dfb04fbdfc7e616811ed4bbfacadf4d4485
Pushed: local 157f85e44adc4cab0e3b0350241d78c0e5e5fad9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
