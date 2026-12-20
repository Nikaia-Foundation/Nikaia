Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_parameter_handed_back_beside_a_static_one_stays_lent.nika tests/compiler/tests/a_parameter_handed_back_beside_a_static_one_stays_lent.stdout tests/compiler/tests/known/a_parameter_handed_back_beside_a_static_one_stays_lent.nika tests/compiler/tests/known/a_parameter_handed_back_beside_a_static_one_stays_lent.stdout
Commit: text tiers: a parameter handed back beside one given only literals stays lent
Body: `fn longest(a: String, b: String) -> String { if .. { return a } return b }` called `longest(x, y)` with `x = "ab"` drew NK2105 at a later `y.push_str` (expected `short shorter`, ADR-views-v5 D12, D9). Traced cause: `lent_parameters` (text_tiers.nika) leaves `a` unlent because its callers give only literals (static, ADR-text-representation-v2 D29), then counts it as text of its own beside `b` in the result, so `b` was unlent too and became an owned, kept `String`. A static parameter now no longer unlends the others: `fn f<'r>(a: &'static str, b: &'r str) -> &'r str`. Shapes that already worked: the tail `if`, `return if`, both arguments owned, one parameter. Known-defect test committed first, moved by `nikaia test --known`.
Fixes: #3717
Pushed: local c2973b659d49abe98ae44fda53d550a87f77f10d
Tests: known test failed on $NIKAIA_OLD (NK2105 twice), passes now; `it` text_tiers:: views_handed_back:: 59 ok; tests/compiler --both-settings --filter handed_back/static/lent/literal 63+13+201+135 ok; lower-std fixpoint: only lowered/text_tiers.rs changed; clippy, cargo fmt, pre-push (expectations 970) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `String` parameter handed back by a `return` beside another one whose callers give only literals no longer keeps the caller's argument (NK2105 on a later change); both stay views (ADR-views-v5 D12).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 765M, 43G free, no new entry over 100 MB)
Reviewed: d95979f75f14e692726558ede1a464bf77bb79486b2bc9209db1cae21d9651f6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
