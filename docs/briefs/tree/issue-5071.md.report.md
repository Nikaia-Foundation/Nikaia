Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/views.nika tests/compiler/tests/a_local_struct_of_views_lent_through_a_loop_variable_is_not_kept.nika tests/compiler/tests/a_local_struct_of_views_lent_through_a_loop_variable_is_not_kept.stdout tests/compiler/tests/known/a_local_struct_of_views_lent_through_a_loop_variable_is_not_kept.nika tests/compiler/tests/known/a_local_struct_of_views_lent_through_a_loop_variable_is_not_kept.stdout tests/compiler/tests/a_shadowed_receiver_that_keeps_a_struct_of_views_is_refused.nika tests/compiler/tests/a_shadowed_receiver_that_keeps_a_struct_of_views_is_refused.stderr
Commit: A struct of views lent to a method of a loop variable is not kept
Body: Cause as the issue traced it: `read_by_the_method` (`views.nika`) knew a receiver's type only for `self`, a parameter and a `let` with a written type or a struct literal, and otherwise asked every method of that name. `Here.made` is now the scoped list of locals with their types, and `type_made` says what a value is from names, fields, elements, literals and the callee's ledger entry, so a `for` variable (tuple heads and maps too), `let t = make()`, `let t = xs[0]`, a `let` inside a loop, a `match` arm's single name and a lambda's parameter find their own method (ADR-views-v5 D2, the probe prints 1 and 1). Same place, fixed with it: a local shadowing a parameter or an outer local of another type was read as the outer one, so a struct handed to a method that keeps it passed the check and rustc refused the code (NK1343 for `for mut t in shelves` beside a parameter `t`); it is NK2302 now. A shadowing `let` that slipped through this way and did build is refused as well, as the same program with another name already was.
Fixes: #5071
Pushed: local 0279b08ffee4cc37b40b76153f88f460c5996fd8
Tests: known defect committed alone first (44770fc8), nine NK2302 on the before binary, now moved into `tests/` by `nikaia test --known`; the shadowing test was not refused with NK2302 on the before binary (its loop gave NK1343, its `let` passed) and is now; `nikaia test --both-settings` filtered on view, kept, lent, struct_of, keeps, ref_field: 1141 passed, 0 failed (the filters overlap); `lower-std` fixpoint holds; clippy exit 0; `it` filter `views`: 86 passed; pre-push green (expectations 1119); callgrind of `check` on a copy of libraries.nika 518.9 M to 519.3 M instructions
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A struct of views can be lent to a method of a loop variable. The check for kept views (NK2302) now knows what a `for` variable, a call's result, a list element, a `match` arm's name and a lambda's parameter are, so another type's method of the same name that keeps its argument no longer causes a refusal. A local that hides a parameter or an outer local of the same name is read as itself: a method of it that keeps the struct is refused with NK2302, where the check passed it before.
Issue: complete
Friction: none
Disk freed: none; test cache 2.2G, disk 34G free, no new entry over 100 MB
Reviewed: 13b6f48611be4c773ee6c2afeb6e616d12b54a24578eb9a8cb4cb60fa25d2ccc
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
