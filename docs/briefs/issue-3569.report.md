Result: done
Gate: green
Tests: probe of #3569 prints `e1` (before: NK1343 `mismatched types`, `Some(ref line) => { return line; }`); known defect a_match_binding_of_an_optional_text_is_returned moved into tests/ by `nikaia test --known` and passes --both-settings; new a_match_binding_taken_with_a_coalesce_is_the_arms_value (the arm's tail form, `return match coded { null => "none", line => line ?? "" }`) drew the same NK1343 on the unfixed binary and passes --both-settings; tests/compiler --filter text, --filter view and test --std --filter grammar_ green (346, 407 and 21 passed, run after both fixes); lower-std fixpoint; cargo fmt, clippy -D warnings clean; pre-push green
Deviation: none
Found: 
Needs: 
Changelog: A `match` arm that returns or ends in its binding taken with `??` (`line => return line ?? ""`) binds it by value, so the text is handed on instead of a reference to it
Issue: meets I1-I13; the suspected cause held in the checker, not the emitter: `check_gives_back_tail` (check_references.nika) did not see a name through a `??`, so `parts_lent` recorded the binding as lent and the arm wrote `ref line`
Friction: none
Body: `check_gives_back_tail` now reads both sides of an `Expr::Coalesce`, so a binding that a `return`ed or tail `??` hands on counts as given back and the arm binds it by value; the lowered check_references.rs and the LOWERED_DIGEST follow from lower-std
Files: crates/nikaia-compiler/src/check_references.nika crates/nikaia-compiler/src/lowered/check_references.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/known/a_match_binding_of_an_optional_text_is_returned.nika tests/compiler/tests/known/a_match_binding_of_an_optional_text_is_returned.stdout tests/compiler/tests/a_match_binding_of_an_optional_text_is_returned.nika tests/compiler/tests/a_match_binding_of_an_optional_text_is_returned.stdout tests/compiler/tests/a_match_binding_taken_with_a_coalesce_is_the_arms_value.nika tests/compiler/tests/a_match_binding_taken_with_a_coalesce_is_the_arms_value.stdout
Commit: A match binding taken with ?? and handed on is bound by value
Fixes: #3569
Reviewed: 437542836dd53de50e84531c446d4a17807e6526ebf47ea49862b347e55e2f80
Pushed: local df4d99b0d909ae1e33b5394ee2a28c1388fcdec8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
