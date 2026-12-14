Result: done
Files: crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/types.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/keeps.rs crates/nikaia-std/src/compiler/lowered/types.rs tests/compiler/tests/ref_text_parameter_the_keep_depends_on_is_not_called_redundant.nika tests/compiler/tests/ref_text_parameter_the_keep_depends_on_is_not_called_redundant.stdout tests/compiler/tests/ref_text_parameter_the_keep_depends_on_is_not_called_redundant.stderr tests/compiler/tests/a_pub_function_hands_back_the_view_arm_of_a_let.stderr tests/compiler/tests/pub_hands_back_view_arm.stderr tests/compiler/tests/views_fn_type_from_is_accepted.stderr
Commit: NK1261 stays silent on a ref String parameter the function keeps or whose result points into it
Body: Built as decided on #3338 (2026-12-13), no new Rust. types.nika `item_types` now gets the own ledger and skips NK1261 for a `ref String` parameter when `ref_may_change_the_keep` holds: the function's own contract (`own.functions[key]`, the same key text_tiers uses, bare in module files too) names it in `keeps`, or its result points into it. The result test is keeps.nika's `points_into_at` split into a by-name `points_into` (borrows, or a `ref(p)` path of `returns`) that both use. Three expectations lose a parameter NK1261 of a function handing back a view of that parameter (a_pub_function_hands_back_the_view_arm_of_a_let, pub_hands_back_view_arm, views_fn_type_from_is_accepted), which the decision accepts: the lint now warns less often, never wrongly. yaml's `named_kind` takes `s: String` since 72cc516f1, so that item already held.
Fixes: #3338
Pushed: local 132b5c5fa5a44eaf1407d3c1ca97cfa80279cea0
Tests: new test ref_text_parameter_the_keep_depends_on_is_not_called_redundant (the issue's probe plus a read-only `ref String` control that still warns) fails on $NIKAIA_OLD (137435b84: NK1261 at 8:16 too) and passes on the build; pre-push green incl. expectations (825 tests, 3 re-blessed as above); lower-std fixpoint unchanged; cargo fmt --all --check clean; clippy -p nikaia-std --lib clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: NK1261 no longer calls `ref` redundant on a text parameter the function keeps or whose result points into it, where `ref` may change what is inferred to be kept (#3338).
Issue: broke I4: the body's probe is a fragment with `...`; the runnable probe lives only in a comment
Owner: none
Comment: none
Friction: `nikaia test --bless` writes no `.stderr` for a passing program whose warnings are new; a placeholder `.stderr` had to be created first for bless to record the warnings
Disk freed: none; target/nikaia-project-tests 4.2G, / 8.4G free of 252G, no new cache entries over 100 MB
Reviewed: 178faf3e660e55fa76af17cdf86f562ddf8a95a06dbffd105e6dd0261dcfe621
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
