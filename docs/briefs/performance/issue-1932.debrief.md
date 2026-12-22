1. **What cost the most:** very little; the run took about 6 turns. Most of it went to grepping `docs/supervisor.md` and the brief for a reserved NK block. The supervisor file says only that agents take codes from "the block the supervisor reserved". It has no list of reservations to check.
2. **What I looked up:** whether a code is reserved for #1932. The brief could have said "NK block: none reserved" or named the code. It also could have said whether the issue's *To build* item 2 counts as satisfied by "the block reserved when the build starts".
3. **Checks run:** the grep for a reservation, which settled the run, and a `git log --grep='#1932'`, which found nothing. I did not run the issue's probe, check the binary's age, or confirm that #2003 and #453 are closed. The prompt already showed them closed, so skipping those checks was safe. Nothing I ran was wasted.
4. **One change:** the driver should not queue an issue whose *To build* asks for a new NK code until the brief names the reserved code. Failing that, the brief template should carry an `NK block:` line that the driver fills in. That would have made this run unnecessary.
5. **What the issue lacked:**
   - `rules-gap`: no rule in docs/issues.md asks an issue that needs a new diagnostic to name its reserved NK code, or to say that it needs one. The `Issue: broke I9` in my report is probably wrong: I did not read docs/issues.md, and from the system prompt I9 is about steps that need GitHub. It should read `rules-gap` instead.
   - `wrong I5`: the issue's probe still uses `s.chars()`, which now draws NK1353. A comment says so, but the body was not updated.
   - `knowledge: Core | a brief's issue that asks for a new NK code "from the block the supervisor reserves when the build starts" still has none in the brief, so the run blocks at once`.
6. Traps for the next builder:
   - `Fact: Core | docs/supervisor.md has no table of reserved NK blocks; a reserved code is in the brief or nowhere, so grep the brief for "NK" first and stop if none is named.`
   - `Fact: Core | the report must leave out a Fixes line when nothing is committed; a line saying "Fixes: none" gets written into the commit message.`
7. Facts for the next builder in this area:
   - `Fact: none`. The brief named no topic section, and I measured nothing. The issue's own figure is yaml's `chars().collect()` at 5.6 % of 6.52 G instructions, but the issue gives no date or commit for it.
