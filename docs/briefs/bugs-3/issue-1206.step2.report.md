Result: done
Files: crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/emit_state.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/emit_core_leaves.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/emit_core_leaves.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/emit_state.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs tests/compiler/tests/a_value_or_insert_hands_back_is_a_copy.nika tests/compiler/tests/a_value_or_insert_hands_back_is_a_copy.stdout
Commit: What an entry's `or_insert` hands back is a value where it copies
Body: `let id = m.entry(k).or_insert(v)` of a number, a `bool`, a `char`, a word by its kind or a tuple of copies is the value (`*m.entry(k).or_insert(v)`), wherever it is read, so the map is free again at once; `or_insert_with` and `or_default` alike. A `let mut` over it stays a view of the entry, and a type that does not copy is lent as before.
Fixes: #1207
Changelog: What `or_insert`, `or_insert_with` and `or_default` hand back is a value of its own where its type copies, so the map can be used while the name lives, and it can be returned, passed on and calculated with. A `let mut` over it still changes the entry.
Reviewed: 015a11b458a2f3aca588926048c03d82a77132dff8fdc6d52fba6c60bbc5a77c
Pushed: local f4d7a11185d2d72b7bb55d1a344ab1d5611340c3
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
