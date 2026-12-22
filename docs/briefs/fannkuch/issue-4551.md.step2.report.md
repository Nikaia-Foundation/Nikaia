Result: done
Files: benches/game/fannkuch-redux/speed.nika
Commit: fannkuch-redux: speed.nika works out the next permutation before the flips, as C #6 does
Body: The next permutation (the level from the counts, the counts reset, the lookup by `TURN`) now comes first in each turn, the flips of the current permutation after it, so its chain runs beside the flip loop and its mispredicted exit (owner's decision, 2026-12-22). With 6eafbb148 the flip loop stays in xmm registers in this order. Callgrind per permutation at n 10 (`fannkuch-redux 10`, 10! permutations): x86-64-v3 68.8 -> 70.7 instructions (game.nika: 70.7, 1.077 mispredicted, Rust #6 75.2), x86-64 baseline 171.9 -> 171.9 (the byte path, unchanged). The +1.9 a permutation is LLVM's: MachineSink moves the counts' update from before the flip branch into the latch, and register coalescing and block placement add a copy and a jump; `-disable-machine-sink` takes about half away; accepted by the owner for now. Wall time: game.nika `fannkuch-redux --time`, speed against C #6 = 1000: 1248 (15 runs) and 1100 (9 runs); interleaved medians at n 11: 254.5 ms against 288.2 ms in the former order, C #6 238.4 ms.
Fixes: #4551
Changelog: fannkuch-redux: speed.nika works out the next permutation before the flips, as C #6 does; 12 % less wall time at n 11
Reviewed: 98f1f634dbf9be8f1224b9891e55715f0a02bf560e4b8821d1d75c310414667f
Pushed: local 96fd6571f9fddceeff0dbd67aca707fe3e409df7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
