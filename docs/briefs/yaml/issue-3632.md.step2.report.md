Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia/src/contracts/keep.rs crates/nikaia/src/parser/mod.rs crates/nikaia/src/text_tiers.rs tests/compiler/tests/known/a_grown_lent_view_is_handed_back_from_the_keep.nika tests/compiler/tests/known/a_grown_lent_view_is_handed_back_from_the_keep.stdout tests/compiler/tests/a_grown_lent_view_is_handed_back_from_the_keep.nika tests/compiler/tests/a_grown_lent_view_is_handed_back_from_the_keep.stdout
Commit: A grown view copied by a let mut is a buffer of its frame, kept in the caller's keep (#3632)
Body: The text tiers copy a view a let mut grows into text of its own (#3135), but the buffer plan (buffers.nika made_here) did not count that local as a buffer of the frame, so a view of it handed back pointed into a local (rustc NK1343 "cannot return value referencing local variable"). The tier pass now records those lets' values (TextTiers.grown_lets, both the grown-cut and the grown-view branch), handed through Parsed.grown_lets to BufferAsk.grown; made_here makes such a let a String buffer, and emit_stmt's keep put copies the view into a String (the type its later puts, put_viewed(format!(..)), have). The known defect moves into tests/.
Fixes: #3632
Changelog: Fixed: a let mut bound to a view of text, grown (f-string, +, a trim cut) and then handed back as a view, now lives in the caller's keep, where rustc used to refuse it (NK1343).
Reviewed: 1a1e616483c1849991fce73d7a2a3e93b3baff17207bf7fe83a65cd4d61a3e21
Pushed: local 460fde84e0b70535126bf36395a26c9a81102cc6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
