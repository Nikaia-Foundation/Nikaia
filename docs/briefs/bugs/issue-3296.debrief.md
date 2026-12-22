1. **Most time:** waiting on the cold `lower-std` and build cycle (about 10 minutes). Next was reading `check_core_stmt_for` (about 500 lines) to find where the head's names become `CheckLocal`s. The fix itself was small.
2. **Looked up:** I had to find the mechanism of the two earlier NK1153 fixes (the commit for #3005 and `350f905f6`). That took one `git log --grep`. The issue's suspicion named only `check_core_expr_variable`. It did not name the `for` check (`check_core_stmt_for`), the f-string holes (`check_core_holes`), or where NK1153 is reported at the end of a function (`check_function.nika`). None of those would have taken me more than one grep.
3. **Checks run:**
   - A probe matrix of 11 shapes on `$NIKAIA_OLD`, then on the new binary. Worth it: it caught the `.iter()` and `(a, b)` forms, and the typed-`let` shape that became the `Found:`.
   - One cycle, then a fixpoint check, which was a 0.1 s no-op.
   - The two new tests with `--both-settings`, plus `--filter empty` and `--filter for_`.
   - clippy on `nikaia-std`, and `pre-push`.
   - Wasted: the first `--bless`, which wrote no `.stderr` for the new test.
4. **One change:** builder.md should say that a new refusal test needs an empty `NAME.stderr` before `nikaia test --bless` will fill it.
5. **What the issue lacked:**
   - `knowledge: Core | NK1153 marks live in flow.empty_lists, keyed by the let's span start, are cleared on any name read in check_core_expr_variable, and are reported at function end in check_function.nika.`
   - Otherwise complete. The probe, the expected code and the suspected cause were all there, and the suspicion held.
6. Fact: Core | `nikaia test --bless` records no `.stderr` for a new test that is refused; `touch NAME.stderr` first, then bless.
   Fact: Lowering and lower-std | An f-string hole is checked in `check_core_holes` (`check_core_leaves.nika`), and its read of a name goes through `check_core_expr_variable` like any other read, so a check that says "printing does not count as a use" goes there.
7. Fact: Checker and NK1153 (new topic) | An empty-list mark that has to survive a read is saved before `check_core_expr` and put back after it (`check_core_expr_another_part`, `check_core_stmt_an_empty_list_walked`, `check_core_holes_an_empty_element`); passing it on to a new local is `local.empty_list = at` (commit `f86a3a1d`, 2026-12-07).
