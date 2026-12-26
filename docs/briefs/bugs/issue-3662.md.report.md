Result: done
Files: crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_fallback_that_hands_back_nothing_is_refused.nika tests/compiler/tests/a_fallback_that_hands_back_nothing_is_refused.stderr tests/compiler/tests/known/a_fallback_that_hands_back_nothing_is_refused.nika tests/compiler/tests/known/a_fallback_that_hands_back_nothing_is_refused.stderr
Commit: A `??` whose fallback hands back nothing is refused as NK1103
Body: `x ?? stop("no")` with `fn stop(said: String) {}` was accepted and rustc refused the lowering (NK1343 `i64: From<()>`, and for `split_once` `(&str, &str): From<()>`); check_core_ops.nika's `??` check now refuses a fallback of type `()` where the left side holds another type, unless it never comes back (a jump, `panic`, a `-> never` call, a block that leaves), Part I 3.5. Cause traced: no `??` check handled a `Ty::Tuple([])` fallback (check_core_ops_kind / check_core_ops_own_type give nothing for it). The known test moved into tests/ by `nikaia test --known`.
Fixes: #3662
Pushed: local 75f164b653f458ac367a42dde05997b3641d0c25
Tests: probe of #3662 on the unfixed binary gave NK1343 (i64: From<()>) in all three shapes (typed let, split_once tuple let, statement); after the fix NK1103 in each; `?? stop()` with `-> never`, `?? panic(..)`, `?? { ...; return }` still run (1 1 1); `nikaia test --known` moved a_fallback_that_hands_back_nothing_is_refused into tests/; pre-push green incl. expectations (967 tests); clippy --all-targets clean; lower-std fixpoint stable
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `??` whose fallback is a call that hands back nothing is refused as NK1103 at check time, instead of an internal compiler error from rustc.
Issue: complete
Friction: none
Disk freed: none
Reviewed: 8b500b77665b1cc137db2ba9c208d447e37581ba698a061db8aa3047e37fee4e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
