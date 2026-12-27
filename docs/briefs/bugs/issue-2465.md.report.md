Result: done
Files: crates/nikaia-std/src/compiler/emit_function_body.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_function_body.rs tests/compiler/tests/a_buffer_changed_after_its_let_is_kept_after_the_change_in_a_throwing_body.nika tests/compiler/tests/a_buffer_changed_after_its_let_is_kept_after_the_change_in_a_throwing_body.stdout
Commit: emit: a throws body writes the late put of a buffer changed after its let
Body: The cause was the emitter, not the buffer plan: the loop that writes a `throws` body's statements (`emit_function_body.nika`) never called `emit_stmt_late_puts`, while the plain block loop in `emit_stmt.nika` does. The plan had the late put, so the put at the let was dropped and the put after the change was never written, whatever the initializer was. Fixed by calling it after each statement there too.
Fixes: #2465
Pushed: local 125b68e2369ae6637256dd8e4ee020a6f8e07f0c
Tests: new tests/compiler test a_buffer_changed_after_its_let_is_kept_after_the_change_in_a_throwing_body (a fallible initializer and a plain one, a view handed back bare and one in a struct field): failed on the unfixed compiler (NK1343 at all three returns), passes --both-settings with the old #1276 test; the issue's probe prints `hallo welt   end`; lower-std fixpoint clean; cargo fmt --check, clippy -p nikaia-std --lib, pre-push green
Gate: green
Deviation: To build item 1 (treat a call wrapped in `Expr::Try` in `makes_a_buffer`) was not built: the cause was elsewhere, and `makes_a_buffer` already classes the call as a buffer
Found: none
Needs: none
Changelog: A `throws` function that changes a local after its `let` and hands back a view of it now compiles; before, rustc refused it (NK1343, "cannot return value referencing local variable").
Issue: wrong I7: the parser builds no `Expr::Try` for a throwing call, and the fault is not the initializer: `fn f(p: String) -> String throws { let mut text = String(); text.push_str(p); text.push_str(" end"); return text.trim() }` drew NK1343 too; the same body without `throws` compiled. The real cause was that the `throws` body emitter in emit_function_body.nika skipped emit_stmt_late_puts; wrong I1: the issue said `String()` plus `push_str` and a non-throwing `src` both compile, but both failed inside a `throws` function
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 3.0G, 8.7G free on /, no new entry over 100 MB)
Reviewed: 884e45dff1d45e8c487da2997affabc3ec427727b0b14a9b95b235a9045747a0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-23: auto-accepted (Result/Deviation as written)
