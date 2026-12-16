Result: done
Gate: green
Tests: probe of #3966 draws NK1397 with help `s` (before: NK1343 `cannot find value x`); new grammar_a_label_on_a_sequence_is_refused (.stderr) failed on the unfixed binary with NK1343 for both rules and passes; new grammar_a_label_on_one_value_of_a_group_binds passes before and after; tests/compiler --both-settings --filter grammar_a_ 26 passed; --filter grammar 140 passed; test --std --filter grammar_ 21 passed; lower-std fixpoint; cargo fmt, clippy -D warnings clean; pre-push green (expectations 906)
Deviation: the issue's second test asks that `x:( "[" p "]" )` still binds, but it drew NK1343 before too and is a sequence by Part II 10.8, so it is refused now; the allowed shapes tested are `x:( a | b )`, `x:( p )` and `x:[ p ]` (which the parser builds as `"[" x:p "]"`)
Found: 
Needs: 
Changelog: Grammar: a label on a group of a sequence, `x:( "[" s:raw_ident "]" )`, is refused with NK1397, whose help names the labels inside, instead of failing in the generated Rust (NK1343)
Issue: meets I1-I13; the suspected cause held (pattern_type accepted the label over a grouped Seq, the emitter bound nothing)
Friction: `target/fast/nikaia fmt crates/nikaia-compiler/src/check_grammar.nika` reflows 30 lines outside the change (multi-line `if` conditions' bodies), so the file is not in fmt's style on develop; only my hunks were kept
Body: check_grammar.nika `grammar_values` refuses a label whose pattern is, through groups, a sequence of two or more elements (new `grammar_a_sequence`), with NK1397 (reserved by the supervisor); the help lists the labels inside (new `grammar_labels_inside`, through groups, labels and `text(..)`), or asks for a label inside or `x:text(…)`. Part III's code table and Part II 10.8's `x:p` row name NK1397.
Files: crates/nikaia-compiler/src/check_grammar.nika crates/nikaia-compiler/src/lowered/check_grammar.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs docs/specification/20-nikaia-advance.md docs/specification/30-nikaia-tooling.md tests/compiler/tests/grammar_a_label_on_a_sequence_is_refused.nika tests/compiler/tests/grammar_a_label_on_a_sequence_is_refused.stderr tests/compiler/tests/grammar_a_label_on_one_value_of_a_group_binds.nika tests/compiler/tests/grammar_a_label_on_one_value_of_a_group_binds.stdout
Commit: A label on a group of a sequence in a grammar is refused with NK1397
Fixes: #3966
Reviewed: 4ec1293a8a028adfa71a70bc6cd70a3b201c11b2ab0f10a44083ee17a08e5b5f
Pushed: local 3d8886d02fa7b7e8e162b79d824df2515e9fab98
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
