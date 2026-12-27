1. **Most time:** waiting for the driver's open merge. `.git/MERGE_HEAD` was there from 00:42 to past 01:40 UTC, about an hour, and `commit.nika` refused the whole time. The work itself took about 10 turns.
2. **Looked up:** which commit fixed the bug. I found the likely one, "A write to a field in a mut self method is learned by the walk" (Fixes #3652), by grepping commit subjects. A brief for a probe that may already pass could name the candidate commits since the issue's filing date.
3. **Checks run:**
   - The probe and its variants with `nikaia run` in the scratchpad.
   - `check --asserts` on the probe and on the test.
   - The new test with `--both-settings`.
   - `nikaia fmt` on a scratch copy of the test.
   - `commit.nika --dry-run`.

   Wasted: `scripts/probe.nika --file` on a scratchpad path (refused) and three wait calls on the merge.
4. **One change:** builder.md should say what to do when a merge stays open past N minutes. For example: "write the report with `Result: done`, `Pushed: none`, and the driver commits it." Without that I spent an hour waiting.
5. **What the issue lacked:**
   - `rules-gap`: the issue was filed 2026-12-06, and fixes in the same area landed on 2026-12-12. The issue could have said what to check for that.
   - `knowledge: Probes | the "self is not a whole number the prover reads" NK1300 in mut self methods went away with the commit that made mut self fields prover names (Fixes #3652).`
6. **Facts for the next builder:**
   - Fact: Core | `scripts/probe.nika --file` refuses a path outside the working directory, so run a scratchpad probe with `nikaia run` there, or copy it under `target/`.
   - Fact: Core | `commit.nika` refuses while `.git/MERGE_HEAD` exists, and the driver's merge can stay open for over an hour, so plan the report so the commit can be made later.
   - Fact: Core | No binary from before a week-old fix is kept in `target/bins/` (only the last 3 merges), so a fails-before run for a test that only pins an old fix is not possible.
7. **Fact: Ledger and bounds proofs** | Type-rule claims at early returns in `mut self` methods are proved since the commit "A write to a field in a mut self method is learned by the walk" (2026-12-12); tests that already cover this are `a_field_a_mut_self_method_writes_is_followed` and the new `an_early_return_in_a_mut_self_method_keeps_the_type_rule` (12 asserts proved, 2026-12-15, HEAD 6595925bf).
