Result: done
Gate: green
Tests: a_task_takes_settings_that_view_a_buffer_and_carries_its_keep and a_task_takes_a_map_of_views get an empty .stderr, --both-settings ok; lowered probe now reads `load("app.conf", &root, &*__keep_task).await?` (was `(&*__keep_task)`); the test cannot fail before: rustc's warning no longer shows on a6c7fe311 since #3558 allowed unused_parens crate-wide (EMIT_PROGRAM_GLOB_SHADOWING, project_batch_header); --filter task 165 ok, spawn 5, throws 32, error 50, pub 40, contains 11, list 356, text 352, view 414; test --std --filter grammar_ 21 ok; lower-std fixpoint holds; cargo fmt, clippy -D warnings clean
Deviation: the empty .stderr pins only "no warning"; it passed on the unfixed tree too, because #3558's crate-level allow(unused_parens) already hid the warning; the brackets are dropped anyway, as To build asks, so the allow no longer covers this site
Found: none
Needs: none
Changelog: A task's keep handed to a call is written bare, `&*__keep_task`, without the brackets rustc called unneeded
Issue: fits I1-I13; I7 traced cause confirmed (emit_keep_expr), but the symptom was already hidden by #3558 before this run
Friction: none
Body: emit_keep_expr (emit_keeps.nika): the task keep lent (an argument, or inside the caller's own brackets `({keep}).put(`) is `&*__keep_task`; owned, where emit_stmt puts a method after it, it keeps `(&*__keep_task)`. No new Rust: the .rs change is lower-std output.
Files: crates/nikaia-compiler/src/emit_keeps.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_keeps.rs tests/compiler/tests/a_task_takes_settings_that_view_a_buffer_and_carries_its_keep.nika tests/compiler/tests/a_task_takes_settings_that_view_a_buffer_and_carries_its_keep.stderr tests/compiler/tests/a_task_takes_a_map_of_views.stderr
Commit: A task's keep handed to a call is written without brackets rustc calls unneeded
Fixes: #2861
Reviewed: 985988c34d6b4e198607781e21417175adbce7a3ca44a7e572ec9a2b99e5a067
Pushed: local 3157b63e1eea165dca4f4eb5955b865b214517a6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
