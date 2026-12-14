Result: done
Files: crates/nikaia-std/src/compiler/keeps.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/keeps.rs tests/compiler/tests/known/a_struct_over_let_bound_bytes_of_a_lent_parameter_does_not_keep_it.nika tests/compiler/tests/known/a_struct_over_let_bound_bytes_of_a_lent_parameter_does_not_keep_it.stdout tests/compiler/tests/a_struct_over_let_bound_bytes_of_a_lent_parameter_does_not_keep_it.nika tests/compiler/tests/a_struct_over_let_bound_bytes_of_a_lent_parameter_does_not_keep_it.stdout tests/compiler/tests/a_struct_over_let_bound_bytes_of_a_text_parameter_that_leaves_lends_it.nika tests/compiler/tests/a_struct_over_let_bound_bytes_of_a_text_parameter_that_leaves_lends_it.stdout tests/compiler/tests/a_struct_over_let_bound_bytes_of_a_text_parameter_that_leaves_lends_it.stderr
Commit: keeps: a struct over a local bound to the bytes of a text parameter lends it
Body: The suspected cause held: `keeps_bytes_of_text` in keeps.nika matched `t.bytes` only as the field's own expression. A new walk map `bytes_of` (local -> text parameter) records a non-`mut`, single-name `let bs = t.bytes`; `keeps_bytes_text_of` answers the text parameter for `t.bytes` or such a local, and both `classify`'s struct-literal rule and `keeps_lent_into_views` (root of the field, where the struct leaves) use it. A cut bound first (`let bs = t.bytes[1..<3]`) is a view and draws NK1106 by design, so it is not covered. The known defect moves into tests/; a new test returns such a struct (made in place, and through a `let`), lent as #3822 decided.
Fixes: #3831
Tests: new a_struct_over_let_bound_bytes_of_a_text_parameter_that_leaves_lends_it and the moved known defect fail on $NIKAIA_OLD (NK2105 at f, made, bound) and pass now; `nikaia test --both-settings --filter a_struct_over --filter views_beside --filter keep` 246 passed; `nikaia test --known` says #3831 may be fixed; pre-push green (expectations 862)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A struct over a local bound to the bytes of a text parameter (`let bs = t.bytes; L { bs: bs }`) lends the parameter as `L { bs: t.bytes }` does: the caller keeps its value without a `.clone()` (#3831).
Issue: complete
Friction: none
Reviewed: de7eb484151b46492d0dc6f615711e304eb2067d770916de6bca50a243591f8c
Pushed: local 26a19fe1ace7bc5c194e24cf540dee15d5ac88d6
Disk freed: none (target/nikaia-project-tests 2.6G, 44G free on /, no new cache entry over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx9Wc6qsxoFp3VVcFG
