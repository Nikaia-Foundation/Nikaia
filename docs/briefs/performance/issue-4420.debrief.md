1. **Most cost:** working out where items 1, 3 and 4 actually were. The comment said they were built, but `grep` found nothing on `develop`, so it took 7 calls (grep, `git log -S`, fetch, every ref, then the queue refs) to find them on `queue/prover`.
2. **Looked up:** where the comment's commits lived (`queue/prover`, not `develop`). I read no ADR, language rule or file beyond `fold_bound.nika`.
3. **Checks:**
   - Useful: `git log --grep` across refs, and fetching the queue refs.
   - Wasted: the first `git log -S` on `lowered/` and the scan of the `ccr-*` and `claude/*` branches.
   - Not run (the dependency check stopped the run first): probes, builds and tests.
4. **One change:** the driver should not hand out an issue while a comment says its earlier items or a dependency are "built" but those commits are on a `queue/<lane>` ref and not yet integrated. Short of that, the brief could name the ref those commits wait on.
5. **What the issue lacked:**
   - broke I3: it does not say that items 1, 3 and 4 and #4510's fix were on `queue/prover` only, so "built" read as "on `develop`".
   - rules-gap: no rule asks that a dependency named in a comment ("only once #4510 is built") be written as `Needs #4510`, so the driver did not hold the issue back.
6. Fact: Core | A comment saying "built" can mean committed to a `queue/<lane>` ref that is not yet on `develop`; `git fetch origin 'refs/heads/queue/*:refs/remotes/origin/queue/*'` then `git log --grep=#N` on each queue ref shows where it waits.
7. Fact: Ledger and bounds proofs | ADR-367 D4 items 1, 3 and 4 (`fold_bound`'s "proved below L", `check --bounds` naming L) are in commit 3c56e97b0 on `queue/prover`, and #4510's D3 widening in a26acdd00 on the same ref (2026-12-21); neither is on `develop` 5a48607da.
