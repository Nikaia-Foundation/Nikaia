Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs tests/compiler/tests/a_view_of_joined_text_of_an_untyped_list_is_kept.nika tests/compiler/tests/a_view_of_joined_text_of_an_untyped_list_is_kept.stdout
Commit: A let bound to the text join makes of a list built in place or of a struct's field is this frame's buffer
Body: Cause traced: buffers.nika receiver_written_type (#2961's narrowing) knew only a local with a written type, so `let xs = [" x", "y "]; let t = xs.join("+"); return t.trim()` and `let t = l.parts.join("+"); return t.trim()` (l: L, parts: Vec[String]) still judged every `join` (fs::Path, TaskHandle) and `t` was no buffer: NK1343 "cannot return value referencing local variable `t`". Now a one-name `let` of a list literal records `Local.shape` `Vec`, and a receiver `base.field` (base a typed local, or `self` by the impl's target) takes the field's declared type from the ledger (`field_type_name`). Fixed in Nikaia alone, without the Rust plumbing of checker facts into BufferAsk that the issue proposed: BufferAsk is also built on paths with no facts (tether.rs, contracts keep.rs), so the syntactic form stays the same across them. Probe (the test): before NK1343 at all three returns, now prints `x+y`, `a-b`, `a+b`.
Fixes: #3257
Pushed: local 3e5967f6f1c3666737192fb0cbb9aed695c8f2ba
Tests: a_view_of_joined_text_of_an_untyped_list_is_kept (new) failed on $NIKAIA_OLD (NK1343 x3), green on --both-settings; a_view_of_joined_text_is_kept green; --filter join 54 ok, --filter buffer 23 ok; lower-std fixpoint stable; clippy nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: the issue's suggested fix (hand checker's resolved method keys into BufferAsk from keep.rs) not built; the receiver's type is read from the source (list literal, declared struct field) instead, no Rust added
Found: none
Needs: none
Changelog: A view of the text `join` makes is returned also when the list is built in place (`let xs = [..]`) or is a struct's field (`l.parts.join("+")`, `self.parts`): before, Rust refused the program (NK1343).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.4G, 9.2G free, no new entry over 100 MB)
Reviewed: 53f10f0dfd7d67166c0eb2623e40afaac0af560ad09ca1edafc3cafb0b3ed4d3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
