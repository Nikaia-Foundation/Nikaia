Result: done
Gate: green
Tests: tests/compiler/tests/known/contains_on_a_list_of_literals_takes_a_formatted_text moved into tests/ and widened (f"{x}" true, f"{x}x" false, `x + ""` and `x + "x"` on a named list, f"{x}" and `"c" + ""` on a Vec[String]), --both-settings ok; on the unfixed binary the issue's probe drew NK1343 (lowered `vec!["a", "b"].contains(&format!("{}", x))`) and `names.contains(x + "")` NK1343 too; --filter contains 11 ok, list 356, text 352, view 414, task 165, spawn 5, throws 32, error 50, pub 40; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (a third build left lowered.rs unchanged); cargo fmt, clippy -D warnings, pre-push green (expectations 916)
Deviation: none
Found: none
Needs: none
Changelog: `contains` on a list of text takes text made in the call, `f"{x}"` or `x + "s"`, and compares it as text, as it does a local
Issue: fits I1-I13; I7 unmarked cause settled: not the emitter but the checker, check_core_method_text_searched recorded no `text_in_lists` for an interpolated or `+` argument, so the emitter took the slice's own `contains(&T)`
Friction: none
Body: check_core_method_text_searched (check_core_method.nika) asks an `Expr::LitInterpolated` and an `Expr::Binary` argument as text where the list holds text, so the call lowers to nikaia_std::list::contains. The compiler's own sources lower the same way now (check_walks, project_features, prover_loops, sysroot_package, views: `x.contains(&format!(..))` becomes `list::contains(&x, &format!(..))`). No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_walks.rs crates/nikaia-compiler/src/lowered/project_features.rs crates/nikaia-compiler/src/lowered/prover_loops.rs crates/nikaia-compiler/src/lowered/sysroot_package.rs crates/nikaia-compiler/src/lowered/views.rs tests/compiler/tests/contains_on_a_list_of_literals_takes_a_formatted_text.nika tests/compiler/tests/contains_on_a_list_of_literals_takes_a_formatted_text.stdout tests/compiler/tests/known/contains_on_a_list_of_literals_takes_a_formatted_text.nika tests/compiler/tests/known/contains_on_a_list_of_literals_takes_a_formatted_text.stdout
Commit: contains on a list of text takes text made in the call, an f-string or a sum
Fixes: #2896
Reviewed: 12c8715683037d5cfda0aa7741f3b2bbb2544ae14af4976487a7aeef97e9b805
Pushed: local cb4c1796ae4454ded5204a6c58f29cff575a10a5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
