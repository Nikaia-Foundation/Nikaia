Result: done
Files: crates/nikaia-std/src/compiler/check_core_flow.nika crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_flow.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs tests/compiler/tests/a_pattern_binding_of_a_map_value_compares_with_a_number.nika tests/compiler/tests/a_pattern_binding_of_a_map_value_compares_with_a_number.stdout
Commit: check: a match over a name a get handed back past a jump copies its number parts out, so `own == buffer` compares values
Body: Traced: check_core_flow_arm bound the arms of `match keep` by reference when `keep` is in got_past_a_jump (D30, line by_reference) but recorded no copied_bindings for it, so `own` stayed `&i64`; it now copies parts out as through a lent parameter. Checked shapes: ==, >, reversed ==, String payload, `list.get(0) ?? return`, all fixed. Removes the `.clone()` workaround in buffers.nika. The fixpoint also adds `let id = *id;` in check_function.rs and emit_stmt.rs (same shape, harmless).
Fixes: #2844
Tests: new a_pattern_binding_of_a_map_value_compares_with_a_number (--both-settings) prints true; failed before on $NIKAIA_OLD with NK1343 "can't compare `&i64` with `i64`"; tests/compiler filters past_a_jump, match, got, map_read, lent_part: 90 passed, 0 failed; cargo fmt --check, clippy -D warnings and pre-push green; lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A pattern binding over a value a `get` handed back past a jump (`let v = map.get(k) ?? return ...; match v { E::A(n) => n == x }`) compares as a value; it drew NK1343 before.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none deleted; cache 2.0G, disk 11G free of 252G, no new entry over 100 MB
Reviewed: 3d5e3132eb94d1ff273bc566cf129062037b9246bea0822587c5b4e84a1f82f2
Pushed: local 5b37e67ed044774685ccb455f819aecfdc28b437
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
