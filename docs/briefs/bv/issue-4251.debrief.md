1. **What cost the most:** one extra pre-push round. I ran `nikaia fmt` after the test run had written the ledgers, so the hash in `nikaia.derived` went stale. pre-push showed `derived red`, and I had to run `nikaia build` in `packages/logic` and pre-push again.
2. **What I looked up:** how the package's tests run (`nikaia test --project packages/logic --filter`), the format of the earlier `a_bv_*` tests, and ADR-solver-bv-v1 D4. I also looked at how `sv_smtlib.nika` sends terms to `bv_operation` and where `bv_read` marks an assertion to keep. A pointer to the previous step's commit (dd724c800) would have handed me the first two.
3. **Checks:** the two new programs with `--bless`, the six agreement tests filtered from the package, `nikaia fmt` and pre-push twice. The only wasted one was the first pre-push, red for the stale ledger. No Rust changed, so no build, clippy or `lower-std` was needed.
4. **Change that would save the most:** builder.md should say that for a package, the order is `nikaia fmt`, then `nikaia build` in the package, then stage the ledgers it writes (`.contracts`, `.derived`, `.lock`, `.proofs`) with the change.
5. **What the issue lacked:**
   - `knowledge: Solver | the bit-vector steps put their exhaustive circuit-versus-words tests in sv_bv_eval.nika as package `test` blocks, run with `nikaia test --project packages/logic --filter "agree with the words"`.`
   - `rules-gap: the issue orders a commit per step, but steps that share one file and the package ledgers cannot sensibly be split; an issue should say whether one commit is acceptable.`
   - Otherwise complete.
6. **Traps for the next builder:**
   - `Fact: Solver | run `nikaia fmt` on packages/logic sources before `nikaia build`/tests there, since fmt changes the source hash and pre-push's `derived` step goes red until the package is rebuilt and its ledgers re-staged.`
   - `Fact: Solver | a test run or build in packages/logic regenerates nikaia.contracts, .derived, .lock and .proofs; they belong in the same commit as the source change.`
7. **For the next builder in this area:**
   - `Fact: Solver | bit-vector circuits are in packages/logic/src/sv_bv.nika (667 lines at 475b5437, 2026-12-20; a new file past 1 000), word semantics in sv_bv_eval.nika, and terms reach them from sv_smtlib.nika's bv_operation and bv_indexed_operation dispatch.`
   - `Fact: Solver | sv_bv.nika's bv_adder(a, b, carry) and bv_less(a, b) are ready for the bvmul (shift and add) and bvudiv/bvurem (r < b) steps of ADR-solver-bv-v1 D4 (475b5437, 2026-12-20).`
