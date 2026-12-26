1. **Most turns and time:** two cold `lower-std` runs in parallel, about 5 min each: the A/B with resume off and on, then a second pair with `NIKAIA_WORK_LOG` to find which files diverge. The first build cycle took about 7 min more. After that, reasoning by hand about whether resume was exact took about 10 turns. The walk counts settled it in one run.
2. **What I looked up that the brief could have handed me:**
   - which `BoundsWalk` fields `BoundsMark` does not restore;
   - that `NIKAIA_WORK_LOG` gives per-file walks and asks, with the worst function;
   - that `lower-std --sysroot COPY/crates` gives a cold run without touching the checkout;
   - that `nikaia.proofs` is output that changes when walk order changes.
3. **Checks run, and what was wasted:**
   - Useful: the cycle, the counted A/B, the per-file work A/B, and one cold HEAD run.
   - The cold HEAD run showed that the 41-line `nikaia.proofs` residue came from the warm cache, not from HEAD.
   - Wasted: the in-tree cycle's second `lower-std`, whose `nikaia.proofs` I then had to restore. The A/B alone, on copies, would have answered the question.
   - Not run: the bounds and prove test filters, since the walk figure already failed.
4. **Change that would have saved the most:** for a change meant to keep output exact, measure first. Build the draft with an env switch, and run one A/B (`--sysroot` copies, counter on) before any in-tree cycle or cleanup.
5. **What the issue lacked:**
   - `broke I7`: "resume is exact" was an unmarked hypothesis with no settling check named, such as an A/B of one function under `--bounds-trace`.
   - `rules-gap`: the issue did not list the walk state outside `BoundsMark` (entries, kept, axioms, `trial_settled`). The exactness argument rests on that state.
   - `knowledge: Ledger and bounds proofs | fresh x#N names come from walk.entries, which no mark restores, so any change in walk order can change question texts and nikaia.proofs.`
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | A warm lower-std after testing another binary leaves cached answers in nikaia.proofs; only a cold run (fresh NIKAIA_LOWER_CACHE_SALT) shows what HEAD writes.`
   - `Fact: Core | Two lower-std runs in parallel roughly double each panics lap, so time laps on one run alone.`
7. **First facts for the next builder in this area:**
   - `Fact: Ledger and bounds proofs | Cold A/B on one binary: copy git archive to X/crates, then NIKAIA_LOWER_CACHE_SALT=<fresh> NIKAIA_LOWER_TIMES=1 nikaia lower-std --sysroot X/crates, and diff -rq the two trees.`
   - `Fact: Ledger and bounds proofs | NIKAIA_WORK_LOG=FILE writes per-file walks, asks and worst function; at dbd1bb9a7 (2026-12-20), sv_array.nika sv_array_scan walks 268 asks 454, logic_lia lg_contradictory_at 539.`
   - `Fact: Ledger and bounds proofs | Loop-body walks at dbd1bb9a7 (2026-12-20, wip/4419-resume with the switch off): logic 20091, compiler 48079; cold HEAD lower-std alone, wall 121.6 s.`
