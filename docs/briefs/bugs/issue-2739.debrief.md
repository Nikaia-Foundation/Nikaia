1. **What cost the most:** very little did; the run took about 10 tool calls. The one real cost was proving the test fails before the fix. No binary in `target/bins` predates 954ca2134, so I skipped that run, and the test's fails-before is unshown.
2. **What I looked up:** the fixing commit, which took one `git log` on `emit_core_wide.nika`. The driver could have run the issue's probe on HEAD before queuing the issue, and seen it was already fixed by the commit that says `Fixes #2668`.
3. **Checks run:** the probe with `$NIKAIA_OLD`, `nikaia lower` to read the cast, the new test under `--both-settings`, pre-push, and the commit dry-run. None were wasted. One gap: I did not confirm that the test harness's empty `.stderr` really catches a rustc warning. I relied on the precedent of `wide_makers_need_no_parentheses`.
4. **One change:** the driver should run a Found's probe on HEAD before filing it as `ready`. A probe that already passes becomes a "pin it" order that names the fixing commit.
5. **What the issue lacked:**
   - `broke I7`: the Found suspected a cause but named no check that settles it. The driver's "Check missing" note already pointed this out.
   - `rules-gap`: no rule asks the driver to check a new Found against fixes that landed between its run and filing. #2668 was fixed one day before #2739 was filed for the same defect.
   - `knowledge: Probes | nikaia run shows rustc warnings of the lowered program on stderr, and a test's empty .stderr pins that there are none.` I assumed this and did not check it.
6. `Fact: Core | target/bins may hold only binaries that already contain a recent fix, so a fails-before run for a duplicate issue needs the commit before the fix built, or a written reason why it was skipped.`
7. `Fact: none`
