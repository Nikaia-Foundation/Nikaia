Result: done
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs tests/compiler/tests/a_part_of_a_let_mut_view_through_coalesce_returned.stderr tests/compiler/tests/an_option_element_of_a_lent_list_handed_back_is_refused.stderr tests/compiler/tests/known/an_option_element_of_a_lent_list_bound_and_handed_back_is_refused.nika tests/compiler/tests/known/an_option_element_of_a_lent_list_bound_and_handed_back_is_refused.stderr tests/compiler/tests/an_option_element_of_a_lent_list_bound_and_handed_back_is_refused.nika tests/compiler/tests/an_option_element_of_a_lent_list_bound_and_handed_back_is_refused.stderr tests/compiler/tests/an_option_element_of_a_lent_list_copied_with_a_word.nika tests/compiler/tests/an_option_element_of_a_lent_list_copied_with_a_word.stdout
Commit: An option element of a lent list bound by a let and handed back is refused with NK1104, not NK1343
Body: Cause traced: check_core_a_lent_tuple (check_core_leaves.nika) read a name bound through the reference by a let over a place (lent_lets) as handed back by view only for a tuple or tuple option; `let n = v[j]; return n` (and as the last value) over `ref Vec[String?]`, `ref Vec[S?]` or a local `Vec[String?]` reached rustc as `&Option<_>` for `Option<_>` (NK1343). Every option that does not copy now counts, text of its own by takes_away as #3741's `return v[j]` does (ADR-views-v5 D5, ADR-text-representation-v2 D7: a copy is written, never inserted). The `.clone()` help of NK1104 and NK1131 says `?.clone()` on an option, since `n.clone()` on a `String?` is NK1125; two expectations re-recorded for that help line. An option parameter handed back, `Vec[i64?]` and `?.clone()` still run (new test an_option_element_of_a_lent_list_copied_with_a_word).
Fixes: #3742
Tests: known test an_option_element_of_a_lent_list_bound_and_handed_back_is_refused failed on $NIKAIA_OLD (NK1343 rustc mismatched types), moved by `nikaia test --known`; --filter an_option_element_of_a_lent_list 4 passed; pre-push expectations green (990 tests) after re-recording a_part_of_a_let_mut_view_through_coalesce_returned.stderr (help line only); clippy -p nikaia-compiler clean; lower-std fixpoint stable (lowered.rs digest unchanged by the second run)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An option element of a lent list bound by a `let` and handed back (`let n = v[j]; return n` out of `ref Vec[String?]`) is refused with NK1104 instead of an internal compiler error, and the copy offered on an option is `?.clone()`.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.1G, / 14G free, no new cache entry over 100 MB)
Reviewed: 3fd9f8c6b163ce0925c7fda66aaed2a9413f097387fd5cc0e38469f03a695fa3
Pushed: local dd6cb2a390cb24a434598b302eba1b0437df84d9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
