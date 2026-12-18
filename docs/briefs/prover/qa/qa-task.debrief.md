1. The run was short (about 8 calls), so no step cost much. The longest was the `lower-std` plus `nikaia test` pair on the `git archive HEAD` copy. The checking that cost the most thought was working out whether the red came from HEAD or from another agent's uncommitted edits in the shared tree.
2. I looked up nothing in ADRs or the language. What the brief could have handed me:
   - whether the driver's short-check run uses the lane's clean copy or the shared checkout;
   - the qa-input path quirk (the brief says `prover/qa/…`, the file is `prover/qa-input.txt`).
3. The checks:
   - `git status`, plus a log of the commits touching `lowered.rs` and `prover_walk`, which showed the dirty tree.
   - `lower-std` and `nikaia test --filter lowered_digest_names_its_set` on a clean archive of HEAD, which settled it.
   - Nothing was wasted. I did not build or run the suite.
4. Have the driver put into `qa-input.txt` the commit SHA and the tree it tested (clean copy or shared checkout), and whether `git status` was dirty. Then "red at HEAD or red from a dirty tree" would be answered up front.
5. The issue is the QA brief.
   - `rules-gap`: it does not say which tree produced the red.
   - `rules-gap`: it does not say what to do when the failure does not reproduce on a clean HEAD. I reported `partial`, but `done` with no change may fit better.
6. Fact: Core | A QA red that vanishes on `git archive HEAD` plus `NIKAIA_SYSROOT=<copy>/crates nikaia lower-std` and `nikaia test --filter NAME` (run from the copy's `tests/compiler`) comes from other agents' uncommitted edits in the shared tree, not from a commit.
   Fact: Core | `lowered_digest_names_its_set` reads the working tree's `lowered/` and `lowered.rs`, so any uncommitted `.nika` or lowered edit by another agent makes it red.
7. Fact: none
