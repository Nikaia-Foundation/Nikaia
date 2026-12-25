Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/emit_out.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/emit_out.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_field_of_a_narrowed_option_is_lent_whole.nika tests/compiler/tests/a_field_of_a_narrowed_option_is_lent_whole.stdout tests/compiler/tests/known/a_field_of_a_narrowed_option_is_lent_whole.nika tests/compiler/tests/known/a_field_of_a_narrowed_option_is_lent_whole.stdout
Commit: A field, element or method result of a proved T? is lent and wrapped as a whole (NK1343)
Body: The cause was not the proven read: emit_expr_narrowed (emit_expr.nika) took back a & or a Some( written just before a narrowed name even where the name was only the base of b.xs, b[i] or b.m(), so every form that lends such a part lost its &. The buffer now records where a field read, index or call begins (EmitOut::postfix_at), and a base written from there leaves what stands before it to the whole.
Fixes: #3815
Pushed: local fdabbf5dc844205bfdd178d50b9d9b3bc52c46bd
Tests: a_field_of_a_narrowed_option_is_lent_whole fails on $NIKAIA_OLD (20 NK1343), passes with the fix
Gate: green
Changelog: A field, an element or a method's result reached through a `T?` a test proved not `null` (`h.b.xs[0]`, `count(h.b.xs)`, `return b.n` into an `i64?`) is lent and wrapped as a whole; it was an internal compiler error.
Reviewed: 072e8186f62be83f4ad95b718f3f15e06a4a22b83e163d7cb120f12500c4f468
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
