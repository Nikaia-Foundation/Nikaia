Result: done
Files: crates/nikaia-std/src/compiler/check_places.nika crates/nikaia-std/src/compiler/lowered/check_places.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_nested_match_on_a_generic_element_got_past_a_jump_binds_by_reference.nika tests/compiler/tests/a_nested_match_on_a_generic_element_got_past_a_jump_binds_by_reference.stdout
Commit: A match on a field of a generic element got past a jump binds its parts by reference
Body: `an_owned_place` (check_places.nika) took a field of a name `get` handed back past a jump (D30) for an owned place when the element type is generic (`Vec[Spanned[Out]]`: the binding is not typed as a view there), so the arm parts stayed unviewed and an inner `match` on one wrote `ref func` under the outer `match &got.node`; rustc refuses that (NK1343). It now leaves out names in `got_past_a_jump`, as `check_core_flow_through_a_view` does. Found while fixing #2240 (its fix makes `stmts.last() ?? return` such a name in prover_calls.nika).
Changelog: A `match` inside a `match` on a field of a generic list element that `get` handed back past a jump no longer stops at rustc's "cannot explicitly borrow within an implicitly-borrowing pattern"
Part: #2240
Reviewed: cabff0ef4cc623d4b7d3e250dd04d3ff4ac8644260a39d105aefc50ae6318c55
Pushed: local 6a4d25ed0192985a655b377786944b89eee888a4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
