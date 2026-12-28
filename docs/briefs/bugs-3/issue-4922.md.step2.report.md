Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/view_changes.nika tests/compiler/tests/a_lambda_beside_the_list_its_method_changes_may_read_what_is_apart.nika tests/compiler/tests/a_lambda_beside_the_list_its_method_changes_may_read_what_is_apart.stdout tests/compiler/tests/a_lambda_reading_the_list_its_method_changes_is_refused.nika tests/compiler/tests/a_lambda_reading_the_list_its_method_changes_is_refused.stderr tests/compiler/tests/known/a_lambda_reading_the_list_its_method_changes_is_refused.nika tests/compiler/tests/known/a_lambda_reading_the_list_its_method_changes_is_refused.stderr 
Commit: A lambda that reads the list its method changes is NK2305
Body: `w.retain fn(x) { x != w[0] }` is refused by the checker (ADR-views-v5 D11) and no longer by rustc (NK1343). `vc_receiver_lent` asked whether the method lends its argument, which is false for a library method's parameter of code; a lambda is now judged by whether the callee runs it and does not keep it (`vc_runs`), for methods and for functions with a `mut` parameter, before or after that argument. A view into the list the lambda captures counts too (`x.len() != v.len()` after `let v = w[1]`), and so does a step on a map's entry (`m.entry(3).or_insert_with fn() { m.len() }`). A name the lambda binds itself, a parameter, a `let`, a loop's or an arm's name, is another place, which ends the false refusals of `s.each fn(s) { s + 1 }` and `bump(w, fn(w) { w + 5 })`.
Changelog: A lambda that reads the list its method changes is refused by the checker - `w.retain fn(x) { x != w[0] }`, the same on an element, in `sort_by_key`, on a map's entry and through a view the lambda captures are NK2305 instead of an internal error; a lambda whose own parameter is called as the list is no longer refused.
Fixes: #4922
Gate: green
Reviewed: 16a0ba4dc51f8e0ab681d81754fc201746b1e038af53c333bee7c0f644d04ea3
Pushed: local 3c2e05ea24834700f9304c65ffc8a60705b72a24
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDsuoz7TVfFyq5Gg8UE
