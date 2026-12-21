Result: done
Files: crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs tests/compiler/tests/std_method_named_fn_lent_text.nika tests/compiler/tests/std_method_named_fn_lent_text.stdout
Commit: A named function whose String or Vec parameter is lent runs through a std method over a list of them
Body: Reproduced on HEAD c2934241: `v.iter().map(eat)` with `fn eat(a: String)` lowered to `.map(eat)` with eat as `fn(&str)` while the items are `&Text` (NK1343 type mismatch); the same for `Vec[i64]` (`&[i64]` vs `&List<i64>`), `filter(long)` and `any(long)`; a struct parameter worked. Cause traced: emit_core_args.nika emit_arg_lent_params returned 0 where both the slot and the function lend, so emit_arg_value handed the function bare. Fix: code 3 there where the parameter is a `String`, `Vec` or `Array` (emit_arg_lent_unsized), which writes the closure `|a| eat(a)` so rustc coerces; check_core_args_other records generic_fn_slots (#2018's closure typing) only for a slot this program declared, since a std slot's variable is bound by the receiver (`&String` would not fit `&Text`). No lowered std file changes its output.
Fixes: #2674
Tests: new std_method_named_fn_lent_text failed on the unfixed binary (NK1343 x5), green after both settings; 17 named-fn/function-type tests incl. generic_fn_value_lent_text green both settings; lower-std fixpoint (build fresh after the new binary's lower-std); clippy nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a named function whose `String` or `Vec` parameter is lent, handed to a `std` method over a list of them (`v.iter().map(eat)`, `filter`, `any`), no longer fails in rustc with "type mismatch in function arguments"
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 556M, / 12G free, no new entry over 100 MB)
Reviewed: 131263a1998d5aabc821b288cb3406bdc844a717e27a496eceb97fa2e30125e3
Pushed: local 9ad2638da3ecf5f228bc96e2cc613a08935d033a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
