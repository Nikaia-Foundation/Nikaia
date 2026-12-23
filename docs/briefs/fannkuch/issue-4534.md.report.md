Result: done
Files: benches/game/fannkuch-redux/speed.nika benches/game/README.md
Commit: fannkuch-redux: speed.nika splits by the two highest counts, n (n-1) blocks handed out one at a time
Body: Two causes, both traced and closed, in two local commits. (1) One thread, 1.11x C #6: `std`'s `mask_of` (97c5decdf, merged into this lane 2026-12-23) made each select by a compare four instructions instead of one blend; fixed in the first commit ("simd: a compare's mask is copied whole again"), 1.03x after. Tested on the emitted assembly before building: the blend alone took 630 to 615 ms. (2) Four threads, a further 1.09x: n equal blocks on 4 cores take 3 rounds where n/4 would do (3/11 against 1/4 = 1.09 at n 11, 1.033 x 1.09 = 1.126, measured 1.127). This commit hands out n (n-1) blocks of (n-2)! permutations with `par_iter(piece: 1)` (Part II 12.6), an existing form, so std needed nothing; C #6 takes 24 blocks the same way. Wall ratio to C, interleaved: n 10 1.187 to 1.047, n 11 1.071 to 1.033. Instructions at n 9: x86-64-v3 23,709,362 to 23,747,023, x86-64 (byte path) 53,509,072 to 53,732,029 (+0.4 %, tolerance 1 %). Rest, about 3-4 % on one thread: C's outer loop unrolled by two; in a C kernel of the same algorithm (gcc), undoing that unroll costs 4.6 % (560 to 586 ms). Start-up (item 3) is closed by #4552; at n 3 one thread is 1.07x C.
Fixes: #4534
Tests: game.nika fannkuch-redux --time --runs 15, three runs back to back, speed against C #6 = 1000: 1072, 1043, 1042 (first run of the day, before: 1287); counts row 69.7 instructions, 1.077 mispredicted a permutation (Rust #6 75.2); interleaved medians after: n 10 1.048, n 11 1.047, n 12 1.028, one thread n 11 1.036; output equal to the former program at n 0-5, 7, 9, 10 at both levels; the new test simd_select_by_a_compare_is_one_blend FAILS on HEAD's std (NIKAIA_SYSROOT: "6 instructions more") and passes now, run on x86-64 only, not aarch64; nikaia test --both-settings filters simd 36, splat 12, hash_table 1, hint_here 5 passed; check --bounds scripts/gate.nika unchanged (831.5M before, 831.3M after); clippy on nikaia-std, fmt, pre-push green (expectations 992)
Gate: green
Deviation: none
Found: scripts/perfgate.nika counts fannkuch-redux only at the baseline level x86-64, where speed.nika runs its byte path, so the `simd::Fixed[u8, 16]` path has no guard: 97c5decdf raised it from 23,709,362 to 29,583,831 instructions (+25 %, n 9, `nikaia build --cpu=x86-64-v3`, overflow checks off) and the gate's row could not move. Traced: `grep -i cpu scripts/perfgate.nika benches/perf.baseline` finds nothing, the gate's `nikaia` build line has no CPU option and its build is a plain `nikaia build`. Expected: a `nikaia` line can name a level (`cpu=x86-64-v3`) and the baseline holds a fannkuch-redux row at x86-64-v3, red at more than 1 %
Needs: none
Changelog: fannkuch-redux: speed.nika hands out n (n-1) blocks one at a time, so no core waits for another's last block; 1.04 to 1.07 against C gcc #6 in wall time (was 1.29)
Issue: wrong I7: the split was ruled out in the 2026-12-21 run and is a cause after all, 1.09x at n 11, beside the one-thread gap; the last comment's "remaining 7 %" was measured before the merge that brought the select's regression
Owner: none
Friction: none
Disk freed: scratch builds; target/nikaia-project-tests 3.9G, / 12G free of 252G; new cache entries over 100 MB: target/nikaia-project-tests/rlib/e0a2677149d065df5ecab6c48515789da828a3f59e7e273b152fda9c1bff01f6 (407M) target/nikaia-project-tests/rlib/4f5e82b28037485cc491ed169bc25cca188f24b803d0a186bcfb1230c4fffdd5 (2098M) target/nikaia-project-tests/build-time/4f5e82b28037485cc491ed169bc25cca188f24b803d0a186bcfb1230c4fffdd5 (409M) 
Reviewed: 2e6b8c26636b2076bb8b76f2d43ff7c8c4730741782516113ac81f638db2122f
Pushed: local e953a8d58e855801b909db1ca5e9e55ea3ec4900
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
Supervisor: 2026-12-23: accepted; the Found is filed as #4758.
