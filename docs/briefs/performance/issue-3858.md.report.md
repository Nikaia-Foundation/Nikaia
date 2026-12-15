Result: done
Files: benches/game/fannkuch-redux/speed-unsafe.nika
Commit: fannkuch-redux speed-unsafe: tables written out and n bounded, 76.0 instructions a permutation instead of 92.2
Fixes: #3858
Body: No regression since 0.0.1685: bench-history's history.tsv counts speed-unsafe.nika at 334.6M Ir (92.2 a permutation) on every day from its first row (2026-12-08, 2c3f7d18c) to 2026-12-14 (85d29bb92). The 1.13x of #3476's comment divided by Rust #6's 2026-11-23 count (295.7M, 81.5 a permutation); Rust #6 has counted 272.8M (75.2) since 2026-12-06, so the row has always been 1.23x. Attribution (callgrind --dump-instr, per permutation at n 10): the flip loop is 8 instructions x 6.11 flips in both programs, but Nikaia's 8 hold a `vpand` (the `& simd::splat(15)` that proves the index of a table built in a loop, ADR-377 D10) where Rust #6's hold a spill; that `and` again in each rotation (about 7.8 together); then the loop resetting the counts paid about 9 in total for the bounds checks of `count[r - 1]` and its vectorizer prologue, since `n` was unbounded. Won in the program: the 32 masks written out as constant `Fixed::from` lists (as Rust #6 writes them), which D10 proves, so no `and`; and a safe `if n < 1 || n > 16` guard (Rust #6 has `assert!(n <= 16)`), which drops the checks of the count loop. Measured here (x86-64-v3, overflow checks off, game.nika's manifest): 334,674,152 -> 293,429,497 (tables) -> 275,792,759 Ir (guard), output equal at n 7, 10 and 11. Cost of it: the tokens rise from 981 to 2124 (the 32 tables; Rust #6 has 954). Left: Rust #6 counts the permutations up with no reset loop (the program's algorithm, not a compiler cost); none needs an issue.
Pushed: local 90191a5131552ea1616e27191d3f1215c3d086f1
Tests: `nikaia run benches/game/game.nika -- fannkuch-redux` (Nikaia 0.0.1771, this machine): unsafe row speed-unsafe.nika 76.0 a permutation, 2124 tokens, against Rust #6 81.5 here = 0.93x (Rust #6 varies with rayon's scheduling: CI counts it 75.2, which gives 1.01x), safe row unchanged 104.4 / 0.48x; also built and counted with game.nika's settings: n 10 73196/38 and 275,792,759 Ir; n 11 output equal to the old program; n 7 228/16 by `nikaia run`; `nikaia check` clean; pre-push green (index, fmt, adr-refs, badges, version); the bench_* tests name speed-unsafe only as a path, not its count
Gate: green
Deviation: To build 3 asked for the win in the compiler, the lowering or std; the cost was the program's own (a table built in a loop, which ADR-377 D10 does not prove by design, and an unbounded n), so the win is in speed-unsafe.nika. To build 1's bisect has nothing to find, since the count never rose.
Found: none
Needs: none
Changelog: fannkuch-redux for speed with unsafe counts 76.0 instructions a permutation, 1.01x Rust #6 instead of 1.23x | speed-unsafe.nika writes its flip and turn tables out, so a lookup needs no mask (ADR-377 D10), and bounds n by 16, so the counts are indexed without a check.
Issue: wrong I7: the regression from 1.13x is not real; history.tsv counts speed-unsafe.nika at 334.6M from its first row, and 1.13x divided by Rust #6's old 81.5 a permutation, not its 75.2 since 2026-12-06
Owner: none
Comment: none
Friction: my report first lacked the `Fixes:` line, so commit.nika wrote no `Fixes #3858`; I added it with a message-only `git commit --amend` of the local, unpushed commit (index empty)
Disk freed: scratch builds and the Rust #6 target in the scratchpad; target/nikaia-project-tests 1.5G, / 7.9G free of 252G (80 %); no new cache entry over 100 MB
Reviewed: cbd907239a0c9ada59b0f6691deef9ee0cc595f6b4ebac65baef2d1cd2aabaef
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
