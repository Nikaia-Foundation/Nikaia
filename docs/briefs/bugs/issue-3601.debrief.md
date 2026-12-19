1. **Most cost:** almost nothing. Running the probe and then `git log -S'?.clone()'` / `--grep NK2106` found both the fix and the test that already pins the probe within a few turns.
2. **Lookups the brief could have handed me:** that #3608 is the same Found filed a second time and was already closed with tests. The driver's filing step could cross-check a new Found against issues closed in the last few days.
3. **Checks:** I ran the probe (needed), the two `git log` searches (needed) and `nikaia test --filter` on the two pinning tests (needed for *Done when*). None were wasted. I skipped build and lower-std because nothing changed and the binary was newer than HEAD.
4. **Change that would save the most:** before it starts a builder on a driver-filed Found, the driver should run the Found's probe against HEAD. If HEAD already gives the expected output, it should close the issue as a duplicate or already fixed, with no builder run.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks the driver to check a new Found against duplicates (#3608 holds this exact probe).
   - `broke I7`: the suspected lines (check_values.nika 482/494, check_core_stmt.nika 1297/1343) were stale. The fix lives in `a_part_of_a_loan_handed_over` → `a_copy_said`, so it should have been marked unchecked.
   - `knowledge: Probes | a Found filed from an older report may repeat a probe already filed and fixed under another number; git log -S on the expected help text finds it in one call.`
6. Fact: Core | A driver-filed Found whose expected text is a compiler message can be checked in one call: `git log -400 -S'<expected text>' -- crates/nikaia-compiler/src/` names the fixing commit if one exists.
7. Fact: none
