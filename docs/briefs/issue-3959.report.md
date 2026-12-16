Result: done
Gate: green
Tests: new tests/compiler/tests/a_let_mut_over_a_static_text_field_assigns_the_place.nika printed `x` on every line on the unfixed compiler (target/fast at fd1ef6898) and passes with --both-settings after; tests/compiler --both-settings --filter text 343 passed, view 407, let_mut 35, tier 5; root `test --std --filter grammar_` 21 passed; cargo test -p nikaia --test it -- text_tiers:: 56 passed; lower-std fixpoint (third run: already what this compiler lowers to, build a no-op); cargo fmt, clippy -D warnings clean; pre-push green
Deviation: none
Found: none
Needs: none
Changelog: A let mut over a text field that only literals fill assigns the field | `let mut s = t.s` followed by `s = "yz"` over a `String` field only literals reach now changes `t.s` (ADR-views-v5 D18): the tier pass held the field as static text and `s` as a copy of it, so the assignment was lost; a whole assignment through such a name now makes the field text of its own, as a change in place (`push_str`, `+=`) already did. Fields no `let mut` assigns through stay static text.
Issue: meets docs/issues.md (probe, governing ADR, suspected cause, To build, Done when); the suspected cause held in part: the checker skips the view because the field is a view of static text, and the fix is the issue's second option, in the tier pass (`tier_assign` in text_tiers.nika), not in check_core_stmt.nika
Friction: none
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_let_mut_over_a_static_text_field_assigns_the_place.nika tests/compiler/tests/a_let_mut_over_a_static_text_field_assigns_the_place.stdout
Commit: A let mut over a text field that only literals fill assigns the field
Fixes: #3959
Reviewed: 08c8906af894c1508b0f48909d57c9dbdbfcfdf5f759f4398d810e7e6dcf6f5c
Pushed: local 83cf4fab509e0fc9f42a174ae18b472e2de803e1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
