1. **Time:** re-running the stale red steps. The ledger check alone took about 11 minutes, and only the two specification baselines were still red.
2. **Lookups:** that the red input predated HEAD's repair (433371a5ab), how `workgate` gets its log (`NIKAIA_WORK_LOG` with `ledgers.nika -- --check`), and where `COMPILES.txt` is compared.
3. **Checks:** the 7 `it` tests, `specification::`, `unproved --check`, `ledgers --check`, `workgate` and `pre-push`. In hindsight, the full ledger check and `workgate` found nothing, but without them I could not have called the red step fixed.
4. **One change:** the driver should not hand QA a check result for a commit older than HEAD after a restart. It should re-run the check, or at least name both commits and the commits between them in the input.
5. **Missing from the brief:**
   - `rules-gap`: the input did not say that HEAD (2a5361c5) was ahead of the checked commit (d9051aac), or that a repair lay between them.
   - `knowledge: Core | The workgate step reads the log of the ledger check, so reproduce it with NIKAIA_WORK_LOG=$PWD/target/work.log on ledgers.nika -- --check, then workgate.nika -- --log target/work.log.`
6. **Traps:**
   - `Fact: Core | A QA input's check can be older than HEAD: compare the commit on its first line with git log before fixing, and re-run each red step on HEAD.`
   - `Fact: Core | A new code block in the specification renumbers every later block in tests/specification/EXPECTED.txt and COMPILES.txt, so regenerate both in the same commit (cargo test -p nikaia --test it -- specification::).`
7. `Fact: CI and caches | ledgers.nika -- --check with a work log took about 11 minutes locally, inside one background call, and was green with workgate green (2026-12-26, HEAD 2a5361c5).`
