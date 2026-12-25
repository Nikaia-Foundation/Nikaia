1. **Most turns:** few were spent. The run needed about 6 tool calls: reading the brief, run 1's commit and report, and the check on #604.
2. **Looked up:** run 1's report, to learn what was left and that it waited for #604. I also ran `git log --grep` to see whether #604 was closed. The brief could have said "run 1 left only level 2, which needs #604; #604 is open (or closed)."
3. **Checks run:** `git log -400 --grep='Fixes #604'` and `grep 'fn read' packages/json/src`. Both were needed and none was wasted. I built and tested nothing, which was right.
4. **Biggest saving:** the driver should not start a run while the earlier run's `Needs: #N` is still open. Run 1 said `Needs: #604`, and this run still started.
5. **What the issue lacked:**
   - broke I4: no `Needs #604` for item 2's level into a struct, which needs `json::read[T]` (ADR-344 D3), so the driver queued the issue again.
   - wrong I3: *Done when* names `benches/game/game.sh`; the harness is `benches/game/game.nika`.
   - broke I4: item 5 wants "each loss names its issue", but the issue does not list the issues filed from run 1's three `Found:` lines, so a later run cannot fill in the README.
6. **Traps:**
   - Fact: Core | Before planning a re-run, read the earlier run's `.report.md` in `docs/briefs/<lane>/`: its `Needs:` and the supervisor's note on it often show at once that the run is blocked.
   - Fact: Core | A dependency missing from the prompt counts as open when `git log -400 --grep='Fixes #N'` is empty; also grep for the code it would add (here `fn read` in `packages/json/src`) to confirm.
