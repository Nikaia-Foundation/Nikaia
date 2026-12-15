1. **Cost.** Three knock-on defects took most of the time. Each showed up only after a full `lower-std` and build cycle:
   - The `Some(self.left)` lowering error, fixed by not binding a bare value to a new name.
   - The false NK1300 after a `throw` that a type rule's check wraps: the prover did not count that block as leaving its branch.
   - A rule placed before a `sized resumes` `len` broke the #3847 proof.

   The tests that re-run on a cold cache added to it: a rustc warning shows in only one setting, so they fail as "settings differ" and pass on a rerun.
2. **Looked up.** How `tr_expand` wraps the exits (`tr_leaving`, `tr_walk_block` spans). How `prover_expr_stmt` and `prover_if` decide that a branch leaves. Where `prover_len_value` reads `len`. The brief could have named `type_rules.nika` and `prover_walk.nika` (resumable/len) as the two files.
3. **Checks.**
   - Useful: the `t2.sh` filters (sized, resumes, rule, throw, prove, assert, return, catch, iterator), the old-binary run of the new test, and pre-push.
   - Wasted:
     - The failures in the first runs that came from a cold cache.
     - A step-2 commit report that `commit.nika` refused: a file in `lowered/` needs `lowered.rs`, whose digest covers the whole lowered set.
4. **Change.** Builder.md should say that a defect fix in a lowered compiler file cannot be its own commit next to other lowered changes without lowering an intermediate tree again. So name the defect fixes in `Body:` of one commit instead.
5. **Issue lacked:**
   - The prover cannot read a comparison with `null`, so claim 3 holds only for a `next` that hands back `null` or a plain value. This is `rules-gap`.
   - The rule's checks change the shape of a `throw` (ADR-369 D3), which the prover must still see as leaving. This is `knowledge: Lowering | a type rule wraps a throw as { assert…; throw }, and the prover must treat that block as leaving`.
6. Facts for the next builder:
   - `Fact: Core | commit.nika refuses a commit that touches crates/nikaia-compiler/src/lowered/ without lowered.rs, so lowered changes from several fixes go in one commit unless the tree is lowered again between them.`
   - `Fact: Core | after a change to the lowered set, the first --both-settings run fails "settings differ" on rustc dead-code warnings from a cold cache; rerun the program before taking it as a failure.`
   - `Fact: Lowering | nikaia fmt is not idempotent on type_rules.nika (a second run changed 116 lines on 2026-12-15).`
7. Facts for the type-rule and prover area:
   - `Fact: Ledger and bounds proofs | the type-rule checks are made in type_rules.nika (tr_expand, the TrJob arms); whether a statement leaves is decided by prover_expr_stmt and prover_block_leaves in prover_walk.nika (commit 193b1837, 2026-12-15).`
   - `Fact: Ledger and bounds proofs | the prove filter is 207 programs, all passing at 193b1837 (2026-12-15), and is the regression check for any prover_walk change.`
