1. **What cost the most:** working out whether this was a bug on `develop` or #1628's unbuilt work. That took reading two ADR sections and a `git log --grep=1628` over 3000 commits. Only commit a1ca02097 says the `wip/issue-1628` draft builds this case.
2. **What I had to look up:** ADR-prover-refusals-v1 D6 (NK1302 at the call), found-facts-v1 D11 and its widening, the existing NK1302 test programs, and the fact that the `wip/issue-1628` branch no longer exists. The brief could have said that #1628 is open and owns this feature.
3. **Checks run:** the build (already fresh), and `check --bounds` on the probe plus three variants. The variants showed that the in-function and constant-bound cases are already refused. All of them were useful. The `where.nika` lookup of `prover_unstatable_index` found nothing (that name does not exist), so it was wasted.
4. **Change that would have saved the most:** when the driver files a `Found:` from a draft or `wip/*` run, it should add `Needs #<parent>` to the new issue. The run would then have ended as blocked at its first check of dependencies.
5. **What the issue lacked:**
   - `broke I5`: the probe is real, but it describes a draft branch that no longer exists. The issue never says the behaviour it expects is the unbuilt work of #1628, which is still open.
   - `rules-gap`: no rule says that a `Found:` filed from a draft run waits on the draft's parent issue.
   - `wrong I7`, unchecked: the cause it names, `prover_unstatable_index`, is a name `where.nika` does not find.
6. **Traps for the next builder:**
   - Fact: Core | An issue filed from a `wip/issue-N` draft's `Found:` describes that draft; when the branch is gone and #N is open, report blocked with `Needs: #N`.
   - Fact: Ledger and bounds proofs | `check --bounds` names the case that leaves an index checked (`a parameter whose callers do not prove a bound`) and prints `derived` lines, so it settles a D11 or D6 claim faster than reading the prover.
7. **For the next builder in this area (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | 2026-12-19, a0359e936: NK1302 at the call works for an index parameter bounded by a constant (`an_index_reached_by_outside_data_is_refused_at_the_call`), but not for `v[v.len() - 1]` on a parameter list filled from `process::run`, which stays checked under D11.
   - Fact: Ledger and bounds proofs | The files involved are `crates/nikaia-compiler/src/prover_state.nika` (`an_unwritten_check`, the `unstated` field) and `prover_walk.nika`.
