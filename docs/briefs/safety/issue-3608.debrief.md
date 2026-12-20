1. **What cost the most:** almost nothing. The first probe with `$NIKAIA_OLD` already printed `?.clone()`. After that, `git log --grep` found that the commit "NK2106's help copies an optional part as `p.b?.clone()`" (Fixes #2598) had fixed it a day earlier. The run took about 8 tool calls.
2. **What I had to look up:** that #2598 is the same defect. A duplicate check by the driver before the brief was written (`git log --grep` on the help text) would have handed me that.
3. **Checks:**
   - Run: the probe on `$NIKAIA_OLD`, the help with the fix applied, `nikaia test --filter` on the two new tests with `--bless-stderr`, `pre-push` on the staged tests, and the disk check.
   - Wasted: none.
   - Not run: a fails-before run (no binary from before the earlier fix exists) and `--both-settings`.
4. **Change that would have saved the most:** before starting a builder on a bug issue, the driver runs the issue's probe on HEAD. If the expected output already appears, it sends a "tests only / possible duplicate" brief instead.
5. **What the issue lacked:**
   - `wrong I7`: it suspected `check_values.nika` 482/494 or `check_core_stmt.nika`. The help is built in `a_part_of_a_loan_handed_over` (`check_values.nika`), which was already fixed under #2598 when this issue was filed.
   - `rules-gap`: no rule asks the person filing an issue to run the probe on a binary built from current `develop` and to search closed issues for the same NK code and help text. That would have caught that this repeats #2598.
6. Fact: Core | Before building a bug fix, run the issue's probe with `$NIKAIA_OLD` and `git log -400 --grep` the help or message text: an issue filed from an older binary may already be fixed on `develop`, leaving only its tests to add.
7. Fact: none
