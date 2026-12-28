Result: done
Files: crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/grammar_stream_emit_reads_a_bound_text.nika tests/compiler/tests/grammar_stream_emit_reads_a_bound_text.stdout
Commit: grammar: an action whose prelude reads a bound text(p) or span(p) takes `_state` again after the read, so an `emit` after it no longer fails rustc
Body: Reproduced on develop f419cbbb1: the issue's probe gave NK1343 "cannot borrow value as immutable because it is also borrowed as mutable"; the same for `s:span(k:alpha1 "=" v:alpha1)` in an emitting rule (grammar::matched). Cause traced: winnow-grammar-macros binds `let _state = &mut input.state;` before every action (codegen/fixed.rs:583, variants.rs:105/329), and emit_grammar.nika's action prelude (the loop over `as_texts` / `as_spans`) reads `covered(input, ..)` / `matched(input, ..)` while the later `_state.emit(..)` keeps that loan alive. Fix: after a prelude that reads `input`, the prelude takes `let _state = &mut input.state;` again, so the backend's loan ends before the read; no Rust change; the byte grammar's covered_bytes prelude gets the same re-take (that shape not run). Now prints `a a`, `bc bc`, `ab cd [ab=cd]`, `x y [x=y]` (Part II 10, text(p) and span(p)).
Fixes: #2254
Pushed: local 8fdcfce687d3399825478dee9ecadd3caf05148b
Tests: new grammar_stream_emit_reads_a_bound_text failed on $NIKAIA_OLD (4x NK1343), passes with --both-settings on the new binary; filters grammar_ (90), stream (20), bytes (41) green; lower-std fixpoint: the new binary's lower-std left the lowered files as the old one wrote them; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Grammar: an emitting rule of a `@stream` entry can read a bound `text(p)` or `span(p)` whose `p` binds names; this used to fail inside the compiler with NK1343 (#2254).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.5G, 9.5G free)
Reviewed: 0dc3dd310565077798653aee03afb94abe6f46eb327906445b9c5dc9690ed941
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
