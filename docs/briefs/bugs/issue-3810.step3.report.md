Result: done
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_lent_value_put_into_a_variant_is_refused.nika tests/compiler/tests/a_lent_value_put_into_a_variant_is_refused.stderr tests/compiler/tests/known/a_lent_value_put_into_a_variant_is_refused.nika tests/compiler/tests/known/a_lent_value_put_into_a_variant_is_refused.stderr
Commit: A lent value put whole into a variant is refused as a struct's field refuses it (NK1106)
Body: `out.push(Node::Leaf(one))` over an element a `for` lends passed the checker and was NK1343 in rustc. Cause traced: `check_core_call_variant_parts` (check_core_call.nika) asked a part only about views of text; it now asks every view of exactly the part's own type, unless it copies, with the field's code and help. Found beside #3810.
Part: #3810
Changelog: A value that is only lent, put whole into an enum's variant (`Node::Leaf(one)`), is refused with `NK1106` and its `.clone()`, as into a struct's field; it was an internal compiler error.
Tests: a_lent_value_put_into_a_variant_is_refused fails on $NIKAIA_OLD (NK1343)
Gate: green
Reviewed: 132afebd5cf2d885a20bbf7e8881090101930c9c5114b72d00a32110b2afb34f
Pushed: local e3d4df06e3b9a637a2cf669584dfd42b1a90d714
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
