Result: done
Files: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/text_tiers.nika crates/nikaia-std/src/compiler/check_function.nika crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/lowered/text_tiers.rs crates/nikaia-std/src/compiler/lowered/check_function.rs crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/compiler/lowered/toml.rs tests/compiler/tests/grammar_members_text_without_escapes_views_the_input.nika tests/compiler/tests/grammar_members_text_without_escapes_views_the_input.stdout
Commit: grammar: a typed read keeps text without escapes as a view of the input (ADR-grammar-typed-read-v1 D5, Part II 10.6)
Body: Three parts. (1) text_tiers.nika: walk_grammar flows what each members[S] field's value rule hands back into the field of S (flow_members), so a field only views reach is a view, one an escape decodes beside them is mixed (EitherText), a published one stays owned; tier_write marks each GrammarMember's type with its field's tier (tw_mark_members). (2) A rule whose String result is mixed (a view arm beside a decoding arm) drew NK1104 at the view arm; check_function now sets flow.expected_either from the rule's result and lets a view in, as a function's tail does, and emit_grammar hands each action's value through either_text::either. (3) member_into: an either field takes either(v); an owned (published) field fed by an either rule takes Into::into. The compiler's own toml.nika reads with members[S], so its lowered structs now view the manifest text (lowered/toml.rs).
Fixes: #2496
Changelog: A typed grammar read keeps a string without escapes as a view of the input and decodes one with escapes into text of its own (ADR-grammar-typed-read-v1 D5): a struct field read by `members[S]` is a view, or either per value where a decoding arm stands beside the view; a rule whose `String` result has both a view arm and a decoding arm builds instead of drawing NK1104.
Tests: new grammar_members_text_without_escapes_views_the_input (NK1104 on $NIKAIA_OLD, passes now; lowered Rec fields are EitherText<'a>) and grammar_entry_input_made_in_the_call_is_kept (NK1343 rustc temporary dropped on $NIKAIA_OLD, passes now); nikaia test --filter grammar/toml/manifest/tether/keep/kept/views 384 passed; it dsl_grammar grammar_* keeps tethers tether_keep 133 passed; clippy clean; lower-std fixpoint reached
Gate: green
Deviation: none
Found: none
Needs: none
Issue: rules-gap: the issue did not say that a rule mixing a view arm and a decoding arm drew NK1104, nor that an entry's input made in the call was never tethered; both had to be found by probing
Friction: none
Disk freed: none (target/nikaia-project-tests 3.3G, / 9.7G free; new cache entry over 100 MB: rlib/df8bcfe6 451 MB); one earlier commit of this run: tether: a grammar entry's input made in the call is kept beside it (step1 report)
Comment: #1019 step 3e (typed read keeps text without escapes as a view, #2496) is built: members[S] fields are views, or EitherText per value beside a decoding arm
Reviewed: 94d575b1b6154ee4f8dc4acf603c044e10a112a188efebd7221f39bc3b7a241c
Pushed: local a1163f1e6df195f882629de7154e1818511fadd2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
