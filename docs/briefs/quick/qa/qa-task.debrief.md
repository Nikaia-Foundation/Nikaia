1. The cost was the cargo build at HEAD (the one long call). Everything else was short: reading the input, the report and the diffs, then two perfgate runs. About 8 turns in all.
2. I had to find three things myself:
   - The qa-input path was wrong. The brief says `docs/briefs/quick/qa-input.txt`, which is correct here, but the Core facts mention `priority/qa/`.
   - Which commit could move `check.gate`. I had to read the diffs of the unpushed commits.
   - How perfgate is invoked. The failing step line printed the command, so that was fine.
3. Checks run:
   - `perfgate --only check.gate`, on the old binary. It was useful but not conclusive, because that binary predated HEAD by one commit.
   - `perfgate --only check.gate,check.chain` after the rebuild. This was the decisive one.
   - Nothing was wasted. I ran no pre-push, because I committed nothing.
4. One change: when the red step is a perfgate line, have the driver rerun that step once on the unchanged HEAD and put the result in qa-input. A step that doesn't reproduce could then be closed without QA. A second change: say that `target/fast/nikaia` should be rebuilt first, because the driver's binary may differ from the checkout's.
5. The issue is `complete`. The one thing it lacked was the driver's own measurement context: which binary and which cache state it ran under. No rule asks for that, so it is a `rules-gap`.
6. Fact: Core | A perfgate red that does not reproduce on a rebuilt HEAD is likely a cold kept-walk cache after a `WALK_VERSION` bump, but I did not check this. Rerun the step before hunting a regression.
7. Fact: Ledger and bounds proofs | On 2026-12-21 at HEAD b51c0cef0, `perfgate --only check.gate,check.chain` gave `check.gate` 1029812367 (baseline 1029607107, +0.02%) and `check.chain` 547811584 (baseline 595717325, -8.04%). It takes about 20 s once the binary is built. I did not raise the baseline.
