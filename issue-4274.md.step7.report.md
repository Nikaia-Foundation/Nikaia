Result: partial
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs tests/compiler/tests/a_list_moved_into_a_receiver_of_a_call_is_not_dropped_again.nika tests/compiler/tests/a_list_moved_into_a_receiver_of_a_call_is_not_dropped_again.stdout tests/compiler/tests/a_list_moved_into_a_receiver_of_a_call_is_not_dropped_again.stderr
Commit: views: a list moved into the receiver of a method call is not dropped again after it (E0382)
Part: #4274
Body: #490's `view_list_drops` drops a list of views right after its last use unless that statement hands it on; `check_core_expr_hands_on` looked only at the outermost call's arguments, so `process::command("git", add).run()` or `held(list).count()` moved the list into the receiver and the lowering then wrote `::core::mem::drop(add)` after it, which rustc refused (E0382, NK1343). It now follows the receiver chain. Found moving scripts/drive.nika (drive_ledgers, drive_known) to process::command; test a_list_moved_into_a_receiver_of_a_call_is_not_dropped_again fails before (NK1343 use of moved value, both shapes).
Reviewed: 3244ffae848ae98824fc4147056e3503b893c8517830f1f19e40952795097ac3
Pushed: local 86fd4b49a40218b1db51a601ce055048975cba4b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
