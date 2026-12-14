Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs tests/compiler/tests/a_simd_mask_position_inline_is_below_its_lane_count.nika tests/compiler/tests/a_simd_mask_position_inline_is_below_its_lane_count.stdout tests/compiler/tests/a_simd_mask_position_inline_is_below_its_lane_count.bounds
Commit: bounds: a sequence's ensures_each holds where its receiver is a call, not a name
Body: `bounding_each` returned no fact when the receiver of a `std` sequence method was no path (`group.eq(simd::splat(tag)).positions()`), though the path is needed only for `self.len()`; such a receiver now keeps every `ensures_each` fact, its length a number of its own. The ledger already stated `0 <= item < 64` for `simd::Mask::positions`, and `first()`/`last()` were already proved; a named mask proved before too.
Fixes: #3697
Pushed: local fa3d4447255df6b56e7b87e34fa86d1a63b4cf69
Tests: new tests/compiler/tests/a_simd_mask_position_inline_is_below_its_lane_count (both settings green; on the unfixed compiler line 17 `pos + bit` was `checked: a value read out of a list ... element of a call's result`); `nikaia test --both-settings --filter` find_all (2), simd (16), positions (6) green; `check --bounds benches/map/reference.nika` now reports lines 202 and 234 `pos + bit` proved; lower-std fixpoint stable; clippy, cargo fmt, pre-push (expectations 833) green
Gate: green
Deviation: To build 1 asks `0..<N` for a mask of N lanes; the ledger keeps its `item < 64` (any mask's lane count), which already proves the issue's goal, so no N-specific fact was added
Found: none
Needs: none
Changelog: Bounds: the positions of a `simd` mask written inline in a `for` (`group.eq(simd::splat(t)).positions()`) are known below 64, as for a named mask, so `pos + bit` loses its overflow check.
Issue: wrong I7: the issue says the positions lack a lane-count fact, but `std.contracts` already states `0 <= item < 64`; the check showed the fact was dropped only because the mask receiver was a call, not a name (a named mask proved)
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 2.4G, disk 33G free, no new entry over 100 MB)
Reviewed: 888fe885f434f791b09cf7bee482a324cd8f86839042283ebf3de671a908599a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6czTQ6zGvP8DbqM7M
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
