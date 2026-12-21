1. **Most cost:** seeing that #4553 and #4561 block each other. I had to read the old run reports for both issues to see it. It took about 4 turns and no build.
2. **Looked up:** the earlier run reports (`issue-4553-write-error.md.run4.report.md`, `issue-4561-no-trace.md.run1.report.md`). They show that items 1-3 are on develop and that #4561's run stopped on "Needs: #4553". The prompt gave #4561's state but not the reason it was blocked.
3. **Checks:** `git log --grep` for both issues and the disk figures. None were wasted. I ran no build, probe or Kani run, because the open dependency ends the run before any of that.
4. **Change that would save the most:** when an issue waits on another one, the driver should check the other's `Needs:` for a cycle (A waits for B, B waits for A). It should send the cycle to the supervisor instead of starting a builder.
5. **What the issue lacked:**
   - `wrong I7`: the *Done when* assumed amendment 9 alone gives the verdict. Run 4 ran out of memory after 567 s in memchr/memcmp, so the issue needs #4561 as a dependency.
   - `rules-gap`: no rule makes the supervisor's "does not wait" override cover every dependency. It covered #4558 but not #4561.
6. `Fact: Core | Before reporting blocked on an open #N, read #N's last run report in docs/briefs/; if it is blocked on your own issue and what it needs is already committed, say so in a Comment on #N.`
7. `Fact: Kani mode | The shown.nika probe (println of an asserted i64, run with `nikaia test --kani` under ulimit -v 7812500) ran out of memory after 567 s at ed507bf35 + 6f28283a9 (run 4 of #4553, 2026-12-21), with the cost in core memchr/memcmp; the next step is #4561's cfg(kani) arm for error.rs's NIKAIA_TRACE read.`
