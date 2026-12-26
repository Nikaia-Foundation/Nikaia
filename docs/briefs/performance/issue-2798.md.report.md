Result: done
Pushed: local a7f95797 (and 151cc114 before it)
Body: Two commits. "bounds: a list made with Vec() or Vec(capacity: n) starts at length 0, as [] does" fixes a defect on the path: bounding_built (bounds_walk.nika) gave only [] a length of 0, so sizing bigint's buffers turned 3 proved indexes into checked ones. The fix also proves new indexes in spelling.nika (d) and sv_simplex.nika (came_end, left_end). "std::bigint sizes its digit buffers up front with Vec(capacity: n)" sizes add, sub, mul, shifted_up, shifted_down, div_digit, the long-division quotient and low_part, with perf_bigint_sized. Spigot (300 digits, opt-level 3, no LTO, callgrind, io-method blocking): 68,278,874 Ir and 56,384 __rust_realloc calls before; 32,870,591 Ir (-51.9 %) and 13 after, same output.
Tests: perf_bigint_sized, perf_bigint_spigot, a_list_made_with_room_ahead_starts_empty_for_the_bounds (on the unfixed compiler its .bounds had lines 23 and 34 "checked: the length of another list"; now proved), room_held_ahead_by_the_constructor, a_negative_room_stops_the_program and 6 more .bounds tests that use Vec()/Vec(capacity:): 11 passed; lower-std fixpoint clean; cargo fmt, clippy -D warnings and pre-push green
Gate: green
Deviation: to_text's chunks buffer (bigint.nika line 304, in the issue's list without a bound) stays [] because the lowering places [] in the task block (block::list) and Vec(capacity:) would move it to the heap
Found: `Vec(capacity: n)` for a list that does not leave its function is not placed in the task block, though `[]` is: with `let mut chunks: Vec[u64] = Vec(capacity: self.digits.len() + 1)` in BigInt::to_text (crates/nikaia-std/src/bigint.nika), lower-std writes `Vec::with_capacity(nikaia_std::count::of(...))`, while `let mut chunks: Vec[u64] = []` writes `nikaia_std::block::list(nikaia_std::block::Place::Block)`; it should write a block list with room ahead (ADR-327 D9 puts a `Text` with room in the block with `with_capacity_in`); suspected emit_call_room in crates/nikaia-std/src/compiler/emit_core_args.nika, which has a `new_in` branch for Text only; no decision yet on a `Vec` `with_capacity_in`
Needs: none
Changelog: std::bigint builds each digit buffer at its final size: the pidigits spigot runs 52 % fewer instructions and its growth reallocations go from 56,384 to 13. The bounds prover now knows that `Vec()` and `Vec(capacity: n)` start empty, as `[]` does.
Issue: complete
Friction: none
Disk freed: scratch spigot project target removed; target/nikaia-project-tests 1.8G, / 11G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-23: auto-accepted (Result/Deviation as written)
