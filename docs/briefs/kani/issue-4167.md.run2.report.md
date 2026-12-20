Result: partial
Pushed: local ccd06262
Tests: kani_mode_off_writes_the_same_rust --both-settings ok; nikaia_test_std ok; clippy nikaia-std -D warnings clean; pre-push green; lower-std fixpoint stable; `nikaia_std::rt::caught(|| 1 + 1)` harness on cargo kani 0.68.0: VERIFICATION SUCCESSFUL (0 of 96 failed); the plain 5-line catch_unwind probe still ICEs at intrinsics.rs:243 as the issue says
Gate: green
Deviation: the debug binary of a println program built against ccd06262~1 and ccd06262 differs (1,562,120 vs 1,560,416 bytes; each side reproducible): any std source change moves panic Locations and monomorphization; the emitted program Rust without --kani is unchanged (kani_mode_off_writes_the_same_rust)
Deviation: the map-loop test needed `assert(n >= 0 && n < 1000)` and `v = v % 7`, since the Kani mode writes a harness only for a function with at least one proved check site (kani_all_proved, emit_function.nika); without it `proved: 0 harnesses`
Found: none
Needs: #2732
Changelog: nikaia-std: one platform primitive `rt::caught` runs a body and catches a panic (catch_unwind); under cfg(kani) it calls the body directly and returns Ok, so a Kani harness over an emitted crate reaches no catch_unwind; std's task, lock, par sites and the emitted test runner and C-export wrappers use it (ADR-platform-layer-v1, ADR-proof-kani-v1 D4)
Issue: wrong I7: the map-loop harness of #2732 reaches no catch_unwind on HEAD (its crate compiles under `cargo kani --only-codegen` on 0.68.0 without the ICE; the only path was std's thread-local destructor, fixed by #4210); the primitive covers the task/lock/par/test-runner/C-export sites a harness over an emitted crate can reach; the four catch_unwind of task-block and tether are inside #[test]s; "byte-identical" off-mode cannot hold for a binary after any std source change
Comment: #2732 The map loop `fn bumped(n: i64) -> i64 { assert(n >= 0 && n < 1000); let mut m: collections::HashMap[i64, i64] = collections::HashMap(); m.insert(1, n + 1); m.insert(2, 20); for (_, mut v) in m { v = v % 7 }; return m[1] ?? 0 }` lowered with --kani compiles on Kani 0.68.0 with no catch_unwind ICE (since ccd06262, #4167), but CBMC gives no verdict: killed after 90 min at unwind(9) and after 15 min at unwind(3) (2026-12-20); an earlier unwind(3) run of the #2732 crate failed only the unwinding assertion of `<Fixed<u8,16> as Vector>::from_bytes` (16-lane loop); this is the item left of #4167 (the test program of To build 3)
Friction: `nikaia run tools/kani.nika -- a_map_loop_is_verified_by_kani` ran 90 minutes in the background and was killed with no output (piped through grep, buffered); a time limit or progress line in tools/kani.nika would have shown the CBMC phase
Disk freed: scratch /tmp/claude/issue-4167 targets removed; target/nikaia-project-tests 884M; / 32G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Needs: #2732
Supervisor: 2026-12-20, #4167 does not wait for #2732 (its To build 3 is a harness through rt::caught; the map loop moved to #2732).
Needs: none
