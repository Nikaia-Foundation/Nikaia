Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_core_method.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_method.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs tests/compiler/tests/a_list_literal_takes_text_pushed_later.nika tests/compiler/tests/a_list_literal_takes_text_pushed_later.stderr tests/compiler/tests/a_list_literal_takes_text_pushed_later.stdout tests/compiler/tests/cloned_over_a_walk_of_tuples_hands_owned_tuples.nika tests/compiler/tests/cloned_over_a_walk_of_tuples_hands_owned_tuples.stderr tests/compiler/tests/cloned_over_a_walk_of_tuples_hands_owned_tuples.stdout
Commit: A list literal's text literals are built as String where text of its own is pushed in later
Body: check_core_stmt records, per untyped let of a list literal, the text-literal items and tuple parts (listed_texts in check_flow); check_core_call_on, at a push or insert of plain String there, marks those literals owned (ADR-282 D4) and retypes the binding. Also fixes cloned over a lent walk of tuples (check_core_method_cloned): the tuple item carries no view, so cloned was dropped and rustc got List<&(_, _)>; it now reads lent_walks.
Fixes: #1303
Tests: new a_list_literal_takes_text_pushed_later and cloned_over_a_walk_of_tuples_hands_owned_tuples pass (--both-settings), and both failed on the unfixed compiler (NK1343 in rustc); 87 related tests (list-text, cloned, tuple) pass --both-settings; lower-std fixpoint clean; cargo fmt; pre-push green
Gate: green
Deviation: the tuple fix for cloned shares this commit because LOWERED_DIGEST covers every lowered file, and the new helper in check_core_stmt needs it to build; one bootstrap line of lowered/check_core_stmt.rs was patched by hand once, and the fixed binary's lower-std writes it the same
Found: none
Needs: none
Changelog: A list literal of text, or of tuples starting with text, whose binding is pushed a String later builds those literals as String, with no annotation (#1303); cloned over a walk of a list of tuples hands owned tuples instead of reaching rustc as List<&(_, _)>
Issue: wrong I7: the issue says a plain list of texts works, but `let mut l = ["x"]; l.push(f"s{n}")` failed in rustc the same way; the fix covers both
Owner: none
Comment: none
Friction: nikaia lower of a file in tests/compiler/tests wrote a .rs, nikaia.contracts and nikaia.derived into that folder beside the tests (removed by hand)
Disk freed: none (target/nikaia-project-tests 3.0G; / 8.2G free; no new cache entry over 100 MB)
Reviewed: b9d123d0b91afb3fb492b99188ed2f4d7e52f1bb434648eae6bfb83f885790c2
Pushed: local 7dafa13155da62d5c4526e972fd67e3e3fa44d80
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-23: auto-accepted (Result/Deviation as written)
