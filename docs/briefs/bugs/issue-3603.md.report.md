Result: done
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs tests/compiler/tests/a_let_over_a_held_text_field_is_kept_with_its_struct.nika tests/compiler/tests/a_let_over_a_held_text_field_is_kept_with_its_struct.stdout tests/compiler/tests/known/a_let_over_a_held_text_field_is_kept_with_its_struct.nika tests/compiler/tests/known/a_let_over_a_held_text_field_is_kept_with_its_struct.stdout
Commit: A view of a text field first bound to a local keeps its struct
Body: Traced in buffers.nika let_statement: origins_of reads a field taken whole as moved, but a plain `let x = d.tag` is a view (ADR-views-v5 D5) and lowers `&d.tag`, so `return x.strip_prefix("<")` drew NK1343 "cannot return value referencing local data `d.tag`"; the let now takes the held field's origin (lent_text_field), and `d` goes in the caller's keep. `let s = d.tag ?? return null` and `let mut x = d.tag` move the text out, so made_here (new text_moved_out_of_a_holder) makes the name a buffer of its own instead (both drew NK1343 "referencing local variable"). The known test (committed first in "Known defect: a view of a struct field first bound to a local is not kept") was moved by `nikaia test --known`; it prints !a> !a> !a> !a>! !bbb> ... as `return d.tag.strip_prefix("<")` does.
Fixes: #3603
Tests: new a_let_over_a_held_text_field_is_kept_with_its_struct fails on $NIKAIA_OLD (NK1343 cannot return value referencing local data `d.tag`), passes --both-settings; nikaia test --filter kept_/field/keep/holder/struct_of all pass except a_batched_test_program_keeps_a_rustc_warning, which fails on $NIKAIA_OLD too (red on develop); lower-std fixpoint stable; clippy -p nikaia-compiler clean; pre-push green (expectations 942)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A view of a struct's text field bound to a local first (`let x = d.tag`, `let s = d.tag ?? return null`, `let mut x = d.tag`) can now be handed back; it was an internal compiler error.
Issue: complete
Owner: none
Comment: none
Friction: target/fast/nikaia fmt reformats 17 untouched hunks of buffers.nika (the file is not in the current fmt style), so my hunks were split out by hand
Disk freed: none (target/nikaia-project-tests 559M, disk 46G free, no new entry over 100 MB)
Reviewed: 3df9ef2fb6c7516cde023a049bd6effb877b96d4a824347aa6ae94418e2623b4
Pushed: local d156240033054ed606dd384a26a0dbe7dc31e7e1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
