Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_fixed_array_parameter_handed_back_whole_is_a_copy.nika tests/compiler/tests/known/a_fixed_array_parameter_handed_back_whole_is_a_copy.stdout tests/compiler/tests/a_fixed_array_parameter_handed_back_whole_is_a_copy.nika tests/compiler/tests/a_fixed_array_parameter_handed_back_whole_is_a_copy.stdout
Commit: compiler: a fixed array of copied elements handed back whole is a copy, not a view
Body: `hb_type_may_be_a_view` (text_tiers.nika, ADR-views-v5 D12) took `Array[u8, 8]` for a type that may be a view because the length sits on its second argument (ADR-152 D1), not on the type. Now a fixed array of numbers, `bool`, `char`, a plain enum or arrays of these copies (ADR-152 D2), so `back(t)` hands back `[u8; 8]`, not `&[u8; 8]`. The known test (89a6ec68, Part of #3767) was moved into tests/ by `nikaia test --known`. The nikaia.proofs change is 7 entries pruned by lower-std.
Fixes: #3767
Reviewed: 82e13b2f00269b4ad89afb48ec134ef74532380eca7826ed8db37f14fba25d37
Pushed: local b028c301ec564a5ef3239faba631e04cde637980
Tests: issue probe prints 6 (before: NK1343). The new test (Array[u8,8], a t-or-u pick of Array[u8,2], Array[i64,40], Array[Array[u8,2],2]) failed with NK1343 on the unfixed compiler and now prints 6 9 13 13. --both-settings filters fixed_array 3, handed_back 69, hands_back 35, array 21: all pass. pre-push is green (expectations: 990). clippy is clean. The lowering is at its fixpoint.
Gate: green
Deviation: none
Found: a struct of copied fields returned whole, `struct P { a: i64, b: i64 }` with `fn back(p: P) -> P { return p }`, `let mut y = back(p); y.a = 5`, lowers as `fn back(p: &P) -> &P` and draws NK1343 (HEAD 70bd51be1 + this fix). ADR-views-v5 D12 may mean this, so it needs checking; suspected: text_tiers.nika `hb_type_may_be_a_view`, which treats every declared type as a possible view. No decision yet.
Needs: none
Changelog: Fixed: a function that returns its fixed-array parameter whole hands back a copy of it, and changing that copy now builds (#3767).
Issue: complete; the suspected cause ("result-view inference that writes `from t`") was right in kind; it lives in text_tiers.nika hb_* (D12), not in views.nika
Friction: `scripts/probe.nika --file` refuses a path outside the working directory, so the scratch probes ran with `nikaia run`. `nikaia fmt` on text_tiers.nika rewrites 536 lines that are not mine (the file is not fmt-clean on develop), so I kept my unformatted copy; pre-push fmt is green.
Disk freed: none; target/nikaia-project-tests is 1.5G, / has 8.8G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
