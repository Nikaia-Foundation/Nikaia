Result: done
Files: crates/nikaia-std/src/text_pos.rs crates/nikaia-std/std.contracts tests/compiler/tests/a_task_that_only_moves_a_position_cannot_panic.nika tests/compiler/tests/a_task_that_only_moves_a_position_cannot_panic.stdout
Commit: A move of a text position cannot panic in any unit: text::Pos::forward and back are panics = false (ADR-text-positions-v3 D5, D8, D9)
Body: Supervisor's check settled: check_pos_move (check_core_places.nika) refuses any forward/back whose text it cannot follow (NK1214) and view_changes refuses a change of that text while the position is used (NK2305, probed today), so the text[p.0..] / text[..p.0] cut in forward_/back_scalars and _graphemes (text_pos.rs) is always at a boundary and cannot panic; the bytes forms never sliced. One ledger entry per method stays; std.contracts sets panics = false on forward and back, text_pos.rs comment updated. Probe `pub fn pb_a(t: String, a: i64) -> i64 sync { let p = t.start().forward(bytes: a) ?? return 0 \n return 1 }` through `nikaia lower`: panics = true before, panics = false now (scalars: form too). No lowered file changed; yaml's committed contracts unchanged.
Fixes: #2663
Pushed: local bf1b7a4bdeb729464669f49334100dbcf0bcc177
Tests: new a_task_that_only_moves_a_position_cannot_panic (both settings) green, failed on $NIKAIA_OLD with NK2605 x2; --filter text_pos 14 ok; yaml_and_lowering_from_no_book_give_the_committed_contracts ok; pre-push green incl. expectations (893); lower-std twice, no lowered change
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A move of a text position, `forward` or `back` in any unit, can no longer panic by its ledger, so a task that only moves positions needs no `throws` (ADR-text-positions-v3 D5, D8)
Issue: wrong I7: the Found's premise that the scalars:/graphemes: slice can panic is false since D5/D9 are enforced (NK1214, NK2305); no per-form claims were needed
Comment: #1995 text::Pos::forward and back are panics = false now (fix for #2663); yaml push_between still reaches str::between, whose q-before-p stop keeps panics = true
Friction: none
Disk freed: none
Reviewed: 7ce440acf94485fe24f974e0e980cfcc2a1df8d6840914c5e4f571d4da35b705
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
