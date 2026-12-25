1. **Time:** the `warnings.nika` run cost the most, 178 s of waiting; the fix itself took a few turns.
2. **Lookups:**
   - Which side of the merge `fa1b3902` added the second row (`git show` on both parents).
   - Which short checks were green, since `suite.log` held only the red one and I read `drive.log`.
   - How the driver calls `warnings.nika` (`drive_warnings` in `scripts/drive.nika`).
3. **Checks:** I ran `check-adr-refs`, `pre-push` with the file staged, and `warnings.nika` on the lane's changed `.nika` files. The `warnings` run was probably unneeded for a one-line docs fix. I ran it because the driver log showed it started but printed no verdict.
4. **Best change:** `qa-input.txt` should list each short check's verdict, including any that never reported one, so QA needn't read `drive.log` or rerun a check.
5. **What the input lacked:**
   - `rules-gap`: the red step did not say which commit introduced the duplicate row (the merge itself).
   - `knowledge: Core | A merge of develop can keep both sides' copy of an ADR index row that one side moved, with no conflict, and check-adr-refs then reports "2 index rows".`
6. Fact: Core | After merging `develop`, run `nikaia run scripts/check-adr-refs.nika`: a row one side moved in `docs/specification/adr/README.md` can merge cleanly into two rows (2026-12-25, merge fa1b3902, fixed in b5c7bad1).
7. Fact: none
