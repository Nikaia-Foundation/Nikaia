Result: done
Files: crates/nikaia-std/src/compiler/check_collect_reread.nika crates/nikaia-std/src/compiler/emit_core_reads.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_collect_reread.rs crates/nikaia-std/src/compiler/lowered/emit_core_reads.rs crates/nikaia-std/src/compiler/nikaia.proofs
Commit: NK1372 checker and race nesting: write the counts and positions so the prover proves them
Body: The fall's 92 new operations (36 unproved) sat in check_collect_reread.nika (13 unproved), emit_core_reads.nika (15: 13 in the race helpers, 6 `depth + 1` of the emitter's usual kind), emit_out.nika (4), check_places.nika (2), check_core_stmt.nika and bounds_reasons.nika (1 each); the walk proves no less than before. All 13 NK1372 ones and the race helpers' were operations with no bound, so the code was changed, not the prover: in the NK1372 pass `depth` was only compared with 0 and becomes `nested: bool`; `lens` and `calls.count` were only compared with 0 and become bools; `reads`, `walks` and `steps` were only told apart as 0, 1, more, and count through `reread_more` (held at 2). `index.lets` stays (compared with a set's size). The race helpers (ADR-async-v7 D48) read a task's place as `at % size` instead of `at - at / size * size`, the last place's size as `(count - 1) % size + 1` and the groups as `(count - 1) / size + 1`; the lowered Rust of races of 9, 66, 70 and 520 tasks is byte-identical to HEAD's. Left: `size *= 8` in emit_race_chunk (no invariant for a non-step, ADR-361 D5) and three `+ 1` after `/` or `%` by a variable divisor: the walk bounds `x / d` and `x % d` only where `d` has an upper bound (bounding_range, bounds_walk.nika).
Fixes: #3514
Pushed: local fbadac1345d4eed76c38f50e72ef924b8e5be3f0
Tests: lower-std --bounds --asserts with target/fast/nikaia on the same tree (2026-12-12): 0bfb7c8f operations 1836/2769 66.3 %; HEAD 08805c4d 1892/2861 66.13 %; this change 1898/2848 66.64 % (indexes 3956/4959 unchanged, 0 refused); check_collect_reread 27 -> 16 ops with 1 unproved (was 13), emit_core_reads 31 ops, 17 proved (was 33, 12); nikaia test --both-settings on the 5 NK1372 tests and the 4 race tests of D48: 9 passed; pre-push green; lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The NK1372 checker and the nested race lowering are written so the prover proves their counts and positions (proved operations back to 66.6 %).
Issue: complete
Friction: none
Disk freed: target/i3514 (measurement reports) removed; cache 1.1G, disk 40G free
Reviewed: 108c532acab23ff6c3c10a18acbc729185f4b4f69115d3da3867e422f5de661f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
