1. **Most cost:** almost none, two tool calls in all. The one real decision was whether "issue-3905-lines" was a deliberate order to build only the `lines()` item while the issue's last supervisor comment says the issue waits for #3913. I followed the dependency rule and stopped.
2. **Looked up:** nothing. Everything needed was in the prompt: the issue states, the comments and the blocked rule.
3. **Checks:** I ran `git log -400 --grep='#3913'` (no fix found) and the disk figures. None was wasted. I did not run a probe; the issue names none, and the rule ends the run once a dependency is open.
4. **One change:** when the driver queues an issue whose own comment says it "waits for #N" (still open), it should not start a builder. Or, if the supervisor meant one item to run now (the `-lines` suffix), the brief should say "item 1 does not wait for #3913". Either would avoid an ambiguous run.
5. **What the issue lacked:**
   - `broke I13`: the issue is labelled blocked on #3913, but the brief points at an item that doesn't need it. I put this in the report's `Issue:` field without opening `docs/issues.md`, so I don't know whether rule I13 covers it. `rules-gap` may be the right label.
   - `rules-gap`: no rule asks a blocked issue to say which of its items still wait and which are free to build.
   - `knowledge: Core | a comment saying an issue "waits for #N" counts as a dependency even when the brief's name points at a sub-item that is free.`
6. `Fact: Core | Before the first edit, read the issue's last supervisor comment for "waits for #N" or "(blocked)": it overrides the brief's file name, and an open #N ends the run at once.`
7. `Fact: none` — I measured nothing. The figures in the issue and its comments (text keys still above hashbrown: brc +1.4 %, 1brc +2.8 %, naive +1.9 %, at d1bbddd4b, 2026-12-15) stay the current state.
