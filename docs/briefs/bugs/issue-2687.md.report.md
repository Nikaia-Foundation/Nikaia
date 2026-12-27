Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_for_over_a_view_a_call_or_a_fallback_hands_lends_text.nika tests/compiler/tests/a_for_over_a_view_a_call_or_a_fallback_hands_lends_text.stdout
Commit: A for over a view a call or a ?? hands back binds its text elements as views
Body: Reproduced on HEAD 364e3185c: `for name in t ?? []` (t: ref Vec[String]?) and `for name in names(t)` (names returns ref Vec[String]) lowered `m.contains_key(&name)` over a `&[Text]` walk, NK1343 `Text: Borrow<&Text>`; expected `1` as with `let all = t ?? []` / `for name in all`. Cause traced, not the emitter the Found suspected: the checker's `for` (check_core_stmt.nika, binding loop) made the bound type a view only when the walk lent a place (`lent`); `lent_by_a_call` (#2062: a non-place iter whose type is a view) only covered copies, so a String element stayed owned and the call argument took `&`. Now `bound = view_of_type(element)` under `lent || lent_by_a_call` too.
Fixes: #2687
Tests: new a_for_over_a_view_a_call_or_a_fallback_hands_lends_text failed on $NIKAIA_OLD (NK1343, rustc failed) and passes --both-settings; --filter a_for_over --both-settings 11 passed; --filter loop 69 passed; issue probe, call form and the let form print 1; lower-std fixpoint stable (second build+lower-std, lowered diff unchanged); pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a `for` over a view a call or a `??` hands back (`for name in t ?? []`, `for name in names(t)`) binds each text as a view, so handing it to a method taking a view no longer fails in rustc (NK1343).
Issue: wrong I7: the cause is the checker's for-binding type in check_core_stmt.nika (element bound owned when the walk is not a place), not emit_stmt_for; the call-returning-a-view form fails the same way and is fixed too
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 556M, / 11G free, no new entry over 100 MB)
Reviewed: 5b0e4aa3df518a947f70674cb31242670ccf7051b8987d721d9ed78073c5cfb7
Pushed: local b0a4bbf3846905dec3ba6c84e897f9f8e6827b43
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
