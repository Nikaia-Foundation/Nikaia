1. **Time:** mostly waiting on the first `lower-std` (about 30 min) and two pre-push runs with their tests (about 20 min each). The diagnosis cost less.
2. **Lookups:** how `drive_merge_check` orders its steps (so which ones never ran), and that an `unknown` proof entry is re-recorded word for word while certificates and traces may not be.
3. **Checks:** everything listed in the report was useful except the first pre-push, whose four 300 s timeouts told me nothing. `--lib` and `test --std` passed and found nothing. I skipped `ledgers --check`, workgate, unproved, the bounds tests and perfgate.
4. **One change:** `qa-task.md` should say which short-check steps did not run after the first red one, so QA runs them up front.
5. The QA input lacked:
   - `rules-gap`: the list of steps not reached; two more red programs were hiding there.
   - `rules-gap`: that `queue/bugs-2` had already repaired `proofs_file.rs` (`afcb90c19`), which would have avoided a duplicate fix.
6. `Fact: Core | A .nika and its recorded .stdout can come from different sides of a merge, so compare both blobs with origin/develop before re-blessing (ef7860739, 2026-12-23).`
   `Fact: Core | Two fixes that are each green alone can fail once merged (#4393 copies a lent parameter out, #4427 borrows the made arm), so for a red test added by a "fix" commit, look for a second fix of the same shape.`
7. `Fact: Ledger and bounds proofs | What the cheap tier settles is neither written to nikaia.proofs nor dumped, so a test that needs a solver question needs one past it; "n + 1" and "a + b" differ here (70b7fe7d1..d5e492459, 2026-12-23).`
   `Fact: Ledger and bounds proofs | The unguarded "a + b" overflow claim is still dumped as a two-variable question that no solver answers (d5e492459, 2026-12-23).`
