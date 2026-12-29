Result: done
Tests: the three new tests of the view check, `warnings_census_holds_the_count`, `warnings_red_where_a_file_does_not_compile` and the `clone_` filter pass; full suite not run
Gate: green, after one of 1557 expectation tests (`views_trait_ref_result_is_not_warned`) failed on a missing `libnikaia_run_plain_bundle` library and passed twice when run again alone
Deviation: none
Found: `benches/yaml/bench.nika` has one `NK1350` above its census, the same with the compiler before this change
Needs: none
Changelog: A call that takes a value as its own while another argument is a view into that value is refused with `NK2305`, and the warning about a needless `.clone()` no longer advises removing one such a call needs.
Issue: complete
Owner: none
Comment: none
Friction: the builder's run reached its 150 minutes in a comparison of two compilers over 6395 files; the main session finished the checks and the commits
Pushed: local 0a07347ca81469046e6788435cccd49401f2dfbe
Commit: scripts/warnings.nika is red where a file does not compile (Fixes #6244)
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_takes.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/view_changes.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/view_changes.nika scripts/warnings.nika tests/compiler/tests/a_clone_beside_a_kept_value_is_needless_where_it_views_nothing_of_it.nika tests/compiler/tests/a_clone_beside_a_kept_value_is_needless_where_it_views_nothing_of_it.stderr tests/compiler/tests/a_value_beside_the_one_a_call_keeps_is_lent.nika tests/compiler/tests/a_value_beside_the_one_a_call_keeps_is_lent.stdout tests/compiler/tests/a_view_beside_the_value_a_call_keeps_is_refused.nika tests/compiler/tests/a_view_beside_the_value_a_call_keeps_is_refused.stderr tests/compiler/tests/warnings_census_holds_the_count.nika tests/compiler/tests/warnings_red_where_a_file_does_not_compile.nika tests/compiler/tests/warnings_red_where_a_file_does_not_compile.stdout 
Fixes: #6244
