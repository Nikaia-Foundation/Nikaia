Result: done
Files: crates/nikaia-compiler/src/keeps.nika crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_nested_match_handing_on_a_copied_part_keeps_nothing.nika tests/compiler/tests/a_nested_match_handing_on_a_copied_part_keeps_nothing.stdout tests/compiler/tests/known/a_nested_match_handing_on_a_copied_part_keeps_nothing.nika tests/compiler/tests/known/a_nested_match_handing_on_a_copied_part_keeps_nothing.stdout
Commit: keeps: an arm handing on a copied part of a variant keeps nothing of the parameter it takes apart
Body: ADR-views-v5 D1: `an_arm_hands_on_what_it_binds` (keeps.nika) counted `F::On(flag, _) => flag` over a `bool` as moving out of the subject, so the #1158 rule (an inner match on a name an outer arm bound) put the parameter in `uses.kept` and `counted(off); plain(off)` drew NK2105. Where the cheap question says yes, the names are asked again without those a variant or struct of the file binds at a part declared a copied scalar (`names_a_pattern_moves`, `a_part_that_copies`; `KeepsBody.view` added). A `String` part still keeps (probe: same shape over `On(String, i64)` still NK2105). Known defect committed first, moved by `nikaia test --known`.
Fixes: #3716
Pushed: local bcc9bdcb81cbcc088384463b5d0e64316e34ac61
Tests: probe of the issue prints false false (NK2105 before); new test a_nested_match_handing_on_a_copied_part_keeps_nothing (3 NK2105 on HEAD eac2dc6f9 binary, green now, both settings); inner_match_takes_arm_bound_part and a_nested_match_* green both settings; pre-push green incl. expectations (970 tests); clippy -p nikaia-compiler clean; lower-std fixpoint stable
Gate: green
Deviation: none
Found: returning an element of a list a `match` arm bound from a `ref` parameter as a `ref T?` result is refused: `struct T { s: String }` `enum V { Unit, Tuple(Vec[T]) }` `fn pick(v: ref V, at: i64) -> ref T? { match v { V::Tuple(ts) => { for k in 0..<ts.len() { if k == at { return ts[k] } } }, else => {} }; return null }` main `let mut a = String(); a.push_str("x"); let v = V::Tuple([T { s: a }]); println(pick(v, 0)?.s ?? "none")` gives NK1104 "You're returning `T`, but the function is declared to return a `T?` whose content is a view" (also with `if at == 0 { return ts[0] }`); it should print x, as it does with `ts: ref Vec[T]` a parameter and with `let one = ts[k]; return one`; traced: check_boundary.nika `a_place_of_a_lent_parameter` accepts only a root of kind Parameter or a `for` over one, not a name an arm bound (`arm_bound`, `lent` set in check_core_flow_frame) out of a lent parameter
Needs: none
Changelog: A nested `match` whose inner arm hands on a copied part (a `bool`, a number) of a by-value enum parameter no longer counts as keeping the parameter, so the caller can use its value again (it was refused with NK2105).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache target/nikaia-project-tests 765M, / 42G free)
Reviewed: f720f7b52f394c316c22044600ad920f9aeb9b030fced0cd58cf8ed443a799f0
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
