Result: done
Gate: green
Tests: new tests/compiler/tests/a_held_line_read_after_it_is_assigned_to_another_held_line.nika (the issue's probe, .stdin `a b c`, .stdout `/`, `b/b`, `b c`), --both-settings ok; on the binary before the change (2d578b6e4) the same file failed at both settings with NK1343 "borrow of moved value: `prev`"; --filter text 348 ok, view 410 ok, line 105 ok, held 25 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (second build no change); cargo fmt, clippy -D warnings clean
Deviation: the probe's names are `Held<Rc<Keep>>` (the loop's Plain counting), not `Held<Turn>`, so the target gets a duplicated handle (`prev.clone()`, a count step) rather than a copy of the text; a `Held<Turn>` source is never read after such an assignment, since names_in_order (buffers.nika) gives Cursor only to a chain of consecutive assignments, and it still moves (checked: `before = prev; prev = line` lowers to `before = prev;` with `Held<Turn>`)
Found: none
Needs: none
Changelog: A line of `io::lines()` held by a `String` name, assigned to another such name and read again afterwards, compiles: the handle on its text is duplicated, and moved at its last read (was NK1343)
Issue: wrong I7: the probe's `before` and `prev` lower to `Held<std::rc::Rc<Keep>>` (stream counting Plain, the names are not assigned in a chain), not `Held<Turn>`; the move is the same, the fix a clone of the Rc handle
Friction: none
Body: The checker follows a text name assigned whole to another name (`before = prev`, check_core_stmt.nika) as a handle handed on is: CheckState::a_text_assigned_on (check_takes.nika) puts the read into the new fact texts_read_again (check_facts.nika) and a pending entry (CheckPendingHandle.text, check_state.nika); handles_read_again takes it out where nothing reads the name afterwards. emit_stmt.nika: an assignment `a = b` of two names of the same counted `Held` type (emit_stmt_held_type_of, from the fix for #3499), not a Turn, whose read is in texts_read_again emits `b.clone()`. No new Rust: the .rs changes are lower-std output (lowered/*.rs, lowered.rs digest, nikaia.proofs cache).
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_held_line_read_after_it_is_assigned_to_another_held_line.nika tests/compiler/tests/a_held_line_read_after_it_is_assigned_to_another_held_line.stdin tests/compiler/tests/a_held_line_read_after_it_is_assigned_to_another_held_line.stdout
Commit: A held line read after it is assigned to another held line compiles
Fixes: #3983
Reviewed: 641647c3ab6aabfe13d034c9114d6cb746f27e7483c42d946bec7257eebc87a7
Pushed: local 9321d87153eea4f9afc0a316eb00286ad5b8d567
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
