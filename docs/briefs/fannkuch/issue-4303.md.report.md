Result: done
Files: benches/game/fannkuch-redux/speed.nika benches/game/README.md
Commit: fannkuch-redux speed.nika: n blocks by the first item on every core with par_iter fold, 69.6 instructions a permutation and 2120 against C #6's 1000
Body: Both paths (vector counts at x86-64-v3, the bytes at x86-64) take a block b: the n items turned left b times (a comptime TURN_ONCE table for the vector, a byte rotation for the bytes), and count its (n-1)! permutations. The block's sign comes from its index b (n-1)!. main folds the n blocks with par_iter().fold, summing checksums and keeping the most flips. The bytes path ends a block at `r == n - 1`: written `r >= n - 1`, the prover proves the rotation's reads, LLVM turns the loop into a memmove call, and the count rises to 204.7 (from 171.9).
Fixes: #4303
Pushed: local 5db88c830dadbdea8005318b69a4093ac20a489b
Tests: output equal to the one-thread program at n 1, 2, 3, 4, 7, 10, 11 on both paths (--cpu=x86-64 too); game.nika -- fannkuch-redux: speed.nika 69.6 instructions a permutation (one thread 69.6), output equal; x86-64 by hand (game's manifest, callgrind, n 10): 623,904,122 Ir = 171.9 (one thread 617,734,085 = 170.2, +1.0 %); game.nika -- --time fannkuch-redux (5 rounds, 4 cores): C #6 1000, Rust #6 1547, g++ #6 1677, Rust #4 2481, speed 2120 (8315 on 2026-12-19); nikaia fmt clean; pre-push green
Gate: green
Deviation: none
Found: Array[u8, 16] rotation `for i in 0..<r { perm[i] = perm[i + 1] }` in benches/game/fannkuch-redux/speed.nika fannkuch_bytes, with the block exit written `if r >= n - 1 { return ... }` in place of `r == n - 1`, counts 742,981,982 Ir at n 10, --cpu=x86-64, opt-level 3 (204.7 a permutation; 104,419,621 of them in libc __memcpy_avx_unaligned_erms). The `==` form counts 623,904,122 (171.9). With the `>=` exit the lowered loop reads `proven::read(&perm, i + 1)` rather than `index::get`, and the cost should not rise when a proof drops a check. Suspected: LLVM's loop-idiom pass turns the proven, check-free copy into a memmove call for at most 15 bytes. To settle it, compare the `>=` build's IR or assembly for a memmove call in place of the loop. Fixing it may need the lowering to keep short known-bound copies inline; no decision yet
Needs: none
Changelog: fannkuch-redux `speed.nika` runs on every core: `par_iter().fold` over n blocks split by the first item, as Rust #6 does. Wall time 2120 against C #6's 1000 (was 8315); 69.6 instructions a permutation, as with one thread.
Issue: complete
Friction: none
Disk freed: probe build target in scratchpad; target/nikaia-project-tests 1.1G, / 41G free, no new entry over 100 MB
Reviewed: 72a58271e8aec3afd8b546cc3b87064804597bb2f7681ca603c49e90156a1bae
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
