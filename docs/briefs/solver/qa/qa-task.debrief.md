1. **Cost:** Few turns, and nothing slow. The one real delay was seeing that the red state came from the driver's open merge (`.git/MERGE_HEAD`, `UU` files) and not from a commit. Then I had to recompute the digest by hand to prove HEAD was fine.
2. **Lookups:**
   - How `LOWERED_DIGEST` is computed. The test source showed it, and I rewrote it in Python.
   - Whether QA may touch `UU` files. Core says no.
   - The brief gave the wrong qa-input path (`qa/…` instead of `docs/briefs/solver/qa-input.txt`).
3. **Checks:** I ran no tests, because the merge was open. I did two digest recomputations, one on a `git archive` of HEAD and one on the working tree. Neither was wasted. The 60 s wait for the merge to end was wasted, since the merge was still open afterwards.
4. **Change:** Have `drive_qa_copy` refuse to start QA, or print a first line "merge open, `MERGE_HEAD` present", when `.git/MERGE_HEAD` exists. QA would then end at once as "not a commit's fault".
5. **Issue:** The QA input should have said whether the red run was taken on HEAD or on the merged working tree. That would have saved the digest recomputation. No I-rule asks for it: `rules-gap`.
6. **Traps:**
   - Fact: Core | A red `lowered_digest_names_its_set` with `MERGE_HEAD` present is the driver's unfinished merge. Check `git archive HEAD` recomputation first; if HEAD matches, commit nothing.
   - Fact: Core | `lowered.rs` digest is SHA-256 of the index above the marker line, then each `lowered/**/*.rs` path plus its own SHA-256, sorted by path (C locale). Python reproduces it in about 6 lines.
7. Fact: none
