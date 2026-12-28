Result: done
Tests: six new test programs pass at both settings, and the three that run their probes fail on the old compiler; `nikaia test` over 19 name filters 3059 passed, 0 failed, 1324 taken from their last run, before a last small fix (no false "does not need to be mutable" warning on a `let mut` over a choice); after that fix 291 passed (`choice`, `let_mut`, `mut_`), 351 selected `it` tests passed, `nikaia test --std` 336 passed, clippy without errors
Gate: green
Deviation: one commit (8f57d1d0) instead of one per cause, because the causes share the same source files and the same lowered output; the known-defect test of #3741, which expected the text copied (`a`), was removed and its probe is now expected to be refused with NK1104, because ADR-text-representation-v2 D7 inserts no copy and the issue allowed a refusal; #4517 needed no fix, it was fixed with #3742, and its probe is in a new test
Found: growing text bound from a list element is an internal error: `let v = [txt("a"), txt("b")]; let mut x = v[1]; x.push_str("z"); println(x)` (`txt` returns a `String`) gives "error[NK1343]: Internal compiler error." with "Rustc output: cannot borrow `*x` as mutable, as it is behind a `&` reference."
Found: a `keep self` method called on an element of a lent list is an internal error: `impl Q { fn eat(keep self) -> String { return self.s } }` and `fn go(v: ref Vec[Q]) { let r = v[0].eat(); println(r) catch {} }` gives "error[NK1343]: Internal compiler error." with "Rustc output: cannot move out of a shared reference."
Found: a field read off a choice of owned fields moves them unseen: `let p = two(); let n = (if yes() { p.a } else { p.b }).s.bytes.len(); println(n); println(p.a.s)` gives "error[NK1343]: Internal compiler error." with "Rustc output: borrow of moved value: `p.a`."
Needs: none
Changelog: An `if` or a `match` that picks between places, such as `let b = if c { v[1] } else { v[0] }` or `(if c { self.a } else { self.b }).get(k)`, is a view of the place it comes to instead of an internal compiler error, and `let mut` over one changes that place.
Issue: complete
Owner: none
Comment: #5496, a `let` over a choice of fields of an owned value still moves them where every arm can be moved out; `chosen_arms` in check_arm_leaves.nika now sorts such arms as `Stands`, and `lent_choice_bound` returns null for them on purpose, so that is the place to change
Friction: five rounds of `lower-std` and build, two of them for the walk of changes (NK2305), where a first fix in `vc_view_of` also changed call arguments and struct literals and turned three existing tests red; `pre-push.nika` took 13 minutes
Pushed: local 8f57d1d06ddf6500c12d9b06d79b6a170b250c8c
Commit: An `if` or `match` that picks a place of a lent value is a view of it, not a move (#5761)
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_core_flow.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_flow.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_check_euf.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_check_tests.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/view_changes.nika tests/compiler/tests/a_choice_bound_and_handed_back_is_refused.nika tests/compiler/tests/a_choice_bound_and_handed_back_is_refused.stderr tests/compiler/tests/a_choice_of_places_bound_is_watched.nika tests/compiler/tests/a_choice_of_places_bound_is_watched.stderr tests/compiler/tests/a_choice_of_places_read_in_place_is_lent.nika tests/compiler/tests/a_choice_of_places_read_in_place_is_lent.stdout tests/compiler/tests/a_let_mut_over_a_choice_of_lent_places_is_refused.nika tests/compiler/tests/a_let_mut_over_a_choice_of_lent_places_is_refused.stderr tests/compiler/tests/a_let_mut_over_a_choice_of_places_changes_one.nika tests/compiler/tests/a_let_mut_over_a_choice_of_places_changes_one.stdout tests/compiler/tests/a_let_over_a_choice_of_places_is_a_view_of_one.nika tests/compiler/tests/a_let_over_a_choice_of_places_is_a_view_of_one.stdout tests/compiler/tests/known/a_text_option_of_a_lent_list_chosen_in_an_arm_is_copied.nika tests/compiler/tests/known/a_text_option_of_a_lent_list_chosen_in_an_arm_is_copied.stdout
Fixes: #5513, #5514, #5228, #4080, #3741, #4566, #4336, #4516, #4517, #5092, #5761

> All ten members of #5761 are fixed or refused with a proper code, in commit 8f57d1d0. Its `Fixes` line names the ten and #5761. I have not pushed it.
> 
> ## What works now
> - **`let` over a choice of places** (#5228, #4080, #4566, #4336, #5514): the name is a view of the place the choice comes to. This also holds beside values an arm makes itself, views, text literals and `null`.
> - **A choice that is only read** (#5513): it is lent as a method's receiver, as a `for` head, and before `??` with a jump or a text literal. The same applies to a field or index read, a `match` subject, an operand and a string hole.
> - **`let mut` over a choice** (#5092): it changes the place it comes to. If that place has no `mut`, it is NK1138 or NK1139.
> - **Handed back by value** (#3741, #4516): refused with NK1104 and the `.clone()` or `?.clone()` help.
> - **#4517** was already fixed on `develop` with #3742; its probe is now in a test.
> - **Changing a place while the view is still used** is now NK2305. An arm of a `let` that no rule can lend is NK1131.
> 
> ## How I checked it
> - There are six new test programs, passing at both settings. The three that run their probes fail on the old compiler.
> - About 4,400 compiler tests, 351 Rust tests, the compiler's own tests, clippy and pre-push were green. The 4,400 ran just before a last one-line fix; after it I reran the `choice` and `mut` tests and pre-push's 1,407.
> 
> ## Different from the issue
> - It is one commit, not one per cause: the causes share the same files and the same generated output.
> - I removed the known-defect test for #3741, which expected the text to be copied and print `a`. A copy is never inserted (ADR-text-representation-v2 D7), and `let n = v[j]; return n` is already refused the same way. The issue allowed either outcome.
> 
> ## Still broken, not touched
> Each of these gives NK1343:
> - **Growing text taken from a list:** `let v = [txt("a"), txt("b")]; let mut x = v[1]; x.push_str("z")`, where `txt` returns a `String`.
> - **A `keep self` method on an element:** `let r = v[0].eat()` with `fn eat(keep self)` and `v: ref Vec[Q]`.
> - **A field read off a choice of owned fields:** `let n = (if c { p.a } else { p.b }).s.bytes.len()` followed by a use of `p.a`. This is close to #5496.
> 
> Two smaller limits:
> - `(if c { t.o } else { t.p }) ?? t.d` on a lent `t` is still refused with NK2106, as `t.o ?? t.d` is.
> - A `let mut` whose arms mix a whole `mut` parameter with an element is refused with NK1131.
