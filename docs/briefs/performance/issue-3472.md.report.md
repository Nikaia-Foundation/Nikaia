Result: done
Files: benches/game/fannkuch-redux/speed.nika benches/game/README.md
Commit: fannkuch-redux for speed flips an array of bytes at a level without a 16-byte lookup
Body: Item 0: speed.nika at x86-64 counted 927.7 Ir a permutation (11.38x Rust #6, checks off, game.nika 2026-12-08, Nikaia 0.0.1684 at 0b60680ef) because simd lookup goes byte by byte without pshufb (ADR-377 D10), the cause #3356 had. Now `comptime BYTE_LOOKUP = target::has(target::Instruction::ByteLookup)` picks between the existing vector path and a new `fannkuch_bytes` (permutation in Array[u8, 16], prefix reversed item by item, ADR-371 D6): x86-64 183.6 (2.25x), x86-64-v3 unchanged at 104.4 (1.28x); output 73196 / Pfannkuchen(10) = 38 at both levels. Items 1-2 (x86-64-v3, n=10, callgrind --dump-instr, all code inlined into main, so the costs are split by address range): flip loop Nikaia 221.7M (58.5%, 10 instr a flip) against Rust 177.4M (60.0%, 8 a flip), and the 2 extra are the bounds check on `reverse[k]`, where k comes from a lane the prover cannot bound (checked indexing by design); next permutation (rotation by lookup, count update) 67.6M against 37.4M, plus count reset 44.7M against 47.2M for Rust's setup block (Rust #6 uses another permutation step, and the `count[r - 1]` check is already hoisted out of the loop); flip bookkeeping (most, checksum) 23.6M+21.0M against 33.4M. None of these is a lowering, codegen or std defect, so nothing is filed. README's speed rows and prose re-counted.
Fixes: #3472
Tests: game.nika -- fannkuch-redux before and after (same output check passes, table above); nikaia run --cpu=x86-64 and --cpu=x86-64-v3 speed.nika -- 10 prints 73196 / Pfannkuchen(10) = 38; nikaia test --filter bench_game_tsv ok; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: fannkuch-redux for speed at the baseline x86-64 (no pshufb) flips an array of bytes instead of a byte-by-byte lookup: 2.25x Rust #6 instead of 11.38x; x86-64-v3 stays 1.28x.
Issue: broke I9: Done when needs the newest table.md on bench-history to show the lower ratio, which a run cannot see, and that history counts only x86-64-v3, which item 0 does not move; rules-gap: the retarget to speed.nika keeps "the program stays the way it was first written", which does not fit a program written for speed whose item 0 orders a program change
Comment: #3472 Attribution at x86-64-v3 (n=10, checks off, callgrind --dump-instr, 2026-12-08, 0b60680ef; all inlined, split by address range), Nikaia speed.nika against Rust #6 one thread: flip loop 221.7M (58.5%, 10 instr a flip) against 177.4M (60.0%, 8 a flip), the 2 extra being the checked `reverse[k]` index on a lane value; next permutation 67.6M against 37.4M; count reset 44.7M against Rust's setup 47.2M; flip bookkeeping 44.6M against 33.4M; total 379.0M against 295.8M (1.28x). Not a compiler defect: checked indexing and Rust #6's other permutation step. x86-64: 927.7 -> 183.6 a permutation (11.38x -> 2.25x) with the target::has scalar path.
Owner: none
Friction: none
Disk freed: target/nikaia-project-tests 2.7G, / 6.0G free (85% used); no new cache entry over 100 MB; scratch project target removed; target/game-bench 182M kept (game.nika's work dir)
Reviewed: 94b37572ac6b86ef4180f5c8f55aa0a2f8748d62bd152b2a46bba80b356fe89e
Pushed: local 821d988f803f100cdfc2936b68696c5d6ffc2a2b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
