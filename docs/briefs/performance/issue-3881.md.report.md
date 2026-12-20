Result: done
Files: benches/game/n-body/speed.nika
Commit: n-body speed.nika reduces four pairs' d * d in one register with float shuffle_with, 165.4 instructions a step against Rust #9's 196.4
Body: The pair loop keeps the ten distances in order (0,1)..(3,4) in 12 slots (two of ones) and sums each group of four with shuffle_with + add, Rust #9's hadd, permute2f128 and blend; lane 3 is zero, so each lane adds (x + y) + (z + 0), sum()'s order, and the output is the same bit for bit (1000 and 50,000,000 steps). LLVM emits vhaddpd, vperm2f128 and vblendpd for it. game.nika -- n-body: 199.4 -> 165.4 instructions a step (Rust #9 196.4, Rust #3 274.4), tokens 1303 -> 1307, 2026-12-15 on 07d61307 plus this change. The velocity rows of solar_system are nikaia fmt's break of lines over 100 columns that were not fmt-clean at HEAD.
Fixes: #3881
Tests: known/simd_float_shuffle passed under `nikaia test --known` and moved into tests/ (step 1, commit 07d61307); speed.nika prints the same as HEAD's at 1000 and 50,000,000 steps; game.nika -- n-body 165.4 a step (was 199.4); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Reviewed: d8b1e5a6a6f31bdda05087e384b7ed1149b86f289c790716f1e02b8567e0fc70
Pushed: local 56c93ce489d704478a830f8cd8329c7dad8c5739
Issue: wrong I7: the issue's cause path crates/nikaia-std/src/compiler/check_simd.nika does not exist, the check is in crates/nikaia-compiler/src/check_simd.nika; items 1 and 2 were already built by 2845a29e2 (Fixes #3059), so only the test and the n-body rewrite were left
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, 34G free, no new entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
