1. **Most cost:** almost nothing. It took three tool calls. Only a careful read of the dependency comment cost anything: the driver's comment "waits for #4414" and the state list ("#4414: open") together decided the run.
2. **Looked up:** nothing beyond the brief and the prompt. I didn't read ADR-proof-kani-v1 or `worker.rs`, because the run stopped at the dependency check.
3. **Checks:** I read the brief and ran `git log` for the commit that names #4475. I ran no probe, build or test. Nothing was wasted, and nothing was checked that wasn't needed.
4. **Change that would save the most:** the driver shouldn't queue an issue whose own comment says it waits for an issue that is still open. Failing that, the brief could print "Blocked by open #4414" at its top. The dependency was easy to miss in the prompt, and the commits already on `develop` made the issue look nearly done.
5. **What the issue lacked:**
   - `broke I13`: the *Done when* asks for a verdict on #4414's `__nikaia_kani_in_task`, so this issue can't close before #4414. Its *To build* also still holds the generic "reproduce the Found" items, though the decision and commit 028f67749 had already built the change. I didn't check the wording of I13 against `docs/issues.md`, so the rule number is my guess. The point stands even if the number is wrong.
   - `rules-gap`: when a decision adds a *Done when* that leans on another issue, the dependency belongs in the issue body as `Needs #4414`, not only in a driver comment.
6. `Fact: Core | An issue whose decision already landed as a commit (listed under "Commits on develop that name #N") can still be blocked by a dependency named only in a driver comment; check the state list before reading the commit.`
   - Also on the report: I first wrote `Fixes: none` and then deleted it. The brief's field list includes `Fixes`, but builder.md forbids `Fixes: none`, and a blocked run should leave the line out.
   - `Fact: Core | In a blocked report, leave out the Fixes line rather than writing "Fixes: none".`
7. `Fact: none`. I didn't work in the Kani area, and I measured nothing.
