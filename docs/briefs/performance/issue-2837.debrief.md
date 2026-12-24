1. **What cost the most:** not much, about 7 turns. One turn went to learning that `std.contracts` sits at `crates/nikaia-std/std.contracts`, not under `src/`. Two more went to finding that a42aa1c9 is on no `develop` branch.
2. **What I looked up:** that the commit the issue names is on `develop` at all. The brief could say on which branch each named commit lives.
3. **Checks run:** the binary-staleness check, the probe, `git log`/`git grep` for the twins, and `merge-base --is-ancestor`. The grep in the wrong `std.contracts` path was wasted.
4. **Change that would save the most:** the driver could check that every commit an issue names is an ancestor of `origin/develop`. If one is not, it holds the issue back or adds `Needs #N` for the issue whose work that commit is.
5. **What the issue lacked:**
   - `broke I2`: it rests on the unlanded #2823 work and does not say `Needs #2823`.
   - `wrong I5`: its probe shows a result ("no error with a42aa1c9") that happens only on a branch that is not on `develop`. On `develop` the probe already draws NK1171.
6. Fact: Core | Before building on a commit an issue names, run `git merge-base --is-ancestor <sha> origin/develop`. A QA fix made on an unlanded perf branch (here `perf-bigint-unlanded`, `origin/ci/performance`) may never have reached `develop`, and the issue is then blocked on the issue whose work that branch holds.
   Fact: Core | The std ledger is `crates/nikaia-std/std.contracts`, at the crate root, not under `src/`.
7. Fact: Ledger and bounds proofs | The BigInt `*_own` twins (#2823) and their ledger entries (a42aa1c9) exist only on `perf-bigint-unlanded` and `origin/ci/performance`, 6 commits past `origin/develop`. On `develop` 5dbc5405e (2026-12-05), `a.add_own(b)` draws NK1171.
