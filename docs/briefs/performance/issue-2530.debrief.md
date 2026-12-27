1. **Most time:** waiting for the bench, about 1.5 minutes, which was cheap. The real cost was realising early that the work was already built. #860's comment said so, and the commit log confirmed it: #2421, commit 4f2c15cf4. I also broke a rule: I started a second background call with a `sleep 20` until-loop to wait for the bench. That is polling, which builder.md forbids, and it gained nothing.
2. **Looked up:** where the run record lives (`run/<stem>-<hash>/ran/<hash>`, `project_drive_ran_record`) and how `bench.nika` removes cache entries. The brief could have named both files.
3. **Checks:** the existing test with `--filter` (useful), the whole bench once (needed for the table) and pre-push (needed). Nothing was wasted except the polling call. I did not check why row 2' (44.7 M) costs far less than row 3a (268.8 M). The README says 2' "takes the file through the front end", but a front-end cache may answer it. That claim is unverified.
4. **Change:** the driver should check whether an issue's *To build* already landed in a commit it does not cite, and say so in the brief, before it queues the issue. The #860 comment held the fact, but the brief did not raise it.
5. **The issue:**
   - `wrong I7`: it says check and lowering run before the cache lookup on a warm run. #2421 had already removed that before the issue was queued.
   - `rules-gap`: "the table re-measured shows the drop" needs a baseline. The only table was measured after the fix, so the issue should have named the row to compare against.
   - `knowledge: Measuring | removing only the run record (run/<entry>/ran) leaves the slot, so the run that follows counts the warm path without the record.`
6. Traps:
   - Fact: Measuring | `benches/hello/bench.nika` prints about 20 NK1308 warnings to stderr on every run; they come from the bench itself, not the program under count, and fail nothing.
   - Fact: Core | a run whose issue was built by an earlier commit still needs something to commit to carry its `Fixes #N` line, so plan a re-measure or a test pin.
7. Work area:
   - Fact: Hello start | files `benches/hello/bench.nika` and `README.md`; measure with `NIKAIA=$NIKAIA_OLD $NIKAIA_OLD run benches/hello/bench.nika` (about 1.5 minutes).
   - Fact: Hello start | 2026-11-21 at 12d353d1c: warm run 50.26 M (nikaia 9.33 M); warm without its run record 85.66 M (nikaia 44.73 M); Python 40.28 M.
   - Fact: Hello start | 2026-11-21 at 12d353d1c: scenario 4 (a new file) nikaia 268.8 M, up from 156.7 M at c5c2c38a5; cause not looked into.
