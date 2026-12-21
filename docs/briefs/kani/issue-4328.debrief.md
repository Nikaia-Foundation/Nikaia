1. **What cost the most:** almost nothing. It took three tool calls. The last comment on the issue already said it waits for #4414, and the prompt's state list shows #4414 open. The only extra step was reading the previous run's report, to confirm that steps 1-3 had landed and only step 4 was left.
2. **What I looked up:** nothing about ADRs, the language or file locations. I read `issue-4328-block.md.report.md` to learn what #4414 is. The prompt gives only its number and state, not its title.
3. **Checks:** I ran `git log -400 --grep='Fixes #4414'` (no fix found) and a grep for 4414 under the brief's directory. Neither was wasted, though the prompt's state line alone would have been enough.
4. **One change that would save the most:** the driver should not queue an issue while its newest "waits for #N" comment names an open issue. This whole run was spent re-confirming a block the driver had already recorded.
5. **What the issue lacked:**
   - `rules-gap`: the issue body still lists step 4 as open work but does not say that steps 1-3 landed in 73ba188fd. A "State" line updated after a partial run would show at a glance what is left.
   - `broke I13`: the `Needs #4414` lives only in a comment, not in the issue's own *State* section.
6. **Trap:** Fact: Core | Before reading code, check the last comment of the issue and the `Needs:` line of the previous run's report: a driver re-queue can come while that dependency is still open.
7. **Work area:** Fact: none (nothing measured in this run; the previous run's figure, 29.2 s and 0/7150 failed checks under `cargo kani` at 1024, stands in its report).
