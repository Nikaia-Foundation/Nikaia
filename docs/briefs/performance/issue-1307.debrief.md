1. **Cost:** almost nothing; the run took three tool calls. The one judgement call was what "open" means for #1909. It is not in the prompt, and no `Fixes #1909` commit exists. Yet four `Part of #1909` commits had landed, so I read one message to be sure the work was unfinished.
2. **Looked up:** #1909's state and how far it got. The brief could have given its state the way it gives #1307's, and noted that step C built a name-based key (`sysroot_named_key`).
3. **Checks:** `git log --grep='Fixes #1909'` settled the run; reading 8fefbcae's message was useful context. I did not run the issue's probe, because it has none, and once the dependency was open the rules stop the run before probes. Nothing was wasted.
4. **Change:** `agent.nika` should not start a run whose `Needs #N` / `waits for #N` issue is still open. The driver's own comment says #1307 waits for #1909, yet it still queued this run.
5. **Issue lacked:**
   - `wrong I2`: the "Decided" section (read-tracking) is outdated. #1909's step C built a key on the names a file reaches, so the goal and the To-build items no longer match the code.
   - `broke I9`: To-build item 1 does not name the function the reads go through. It cannot until #1909 decides.
   - `broke I5`: the before-figure (33.9 s) is from before #1909's named key and needs measuring again.
6. **Fact:** Core | An issue that a commit names only as `Part of #N` stays open, and its dependents are blocked, until a commit with `Fixes #N` lands, however much of it is built.
