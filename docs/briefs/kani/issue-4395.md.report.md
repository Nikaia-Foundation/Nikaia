Result: done
Files: tests/compiler/tests/a_map_loop_is_verified_by_kani.nika tests/compiler/tests/a_map_loop_is_verified_by_kani.stdout
Commit: Kani: a map loop over two entries is proved under the run's bound and cap
Body: #2732's map-loop probe, with the contract the prover derives from its assert (a plain harness, D6 amendment 1), proves on this tree with no change: `nikaia run tools/kani.nika -- a_map_loop_is_verified_by_kani` says `proved: 1 harness` in 128 s wall (2026-12-20, develop 3dd950bdd), CBMC peak resident 1,399,148 KiB (VmHWM sampled every 2 s), under the 7,812,500 KiB cap, loop bound 17, field sensitivity 1024, Kani 0.68.0 / CBMC 6.11.0; the `for` over the map is reported `unwound` (a walk Kani's loop contracts do not take), as D5 says.
Fixes: #4395
Tests: new test passes under `nikaia test --filter a_map_loop_is_verified_by_kani` (prints `1 1`: the `mut v` binding writes back, 8%7 and 1%7); tools/kani.nika proved it; no compiler source changed, so `kani_mode_off_writes_the_same_rust` and the other kani_* tests are untouched; no fails-before run (a new coverage test, not a fix)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Comment: #2732 The map-loop probe proves on the lane's tree with no further change (#4395): proved, 1 harness, 128 s, CBMC peak 1.33 GiB under the 8 GB cap, bound 17, Kani 0.68.0; test a_map_loop_is_verified_by_kani.
Friction: none
Disk freed: none (target/nikaia-project-tests 2.2G, 22G free on /; no new cache entry over 100 MB under the project-tests cache)
Reviewed: 0c9a0a0074eae1588a8388f6a071f9e1bd510ae0b4231bf85d684ab440bd21ca
Pushed: local d9cfaac57201490d61dc8d41bdf124ea71e4f08a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
