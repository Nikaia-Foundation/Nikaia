1. **Most cost:** the pre-push expectations step. It went red on two tests, and I had to run them again on `$NIKAIA_OLD` to see they were already red on `develop`. Reading the long `let` decision in `check_core_stmt.nika` (lines 1660–2220, all one function) came second.
2. **Looked up:** where a plain `let` over a place gets lent (`check_core_stmt_a_place`, then `lent_lets`, then the `&` in `emit_stmt.nika`). Also the per-arm borrow fact `lent_reads` that the emitter honours, and the helpers `rooted_at` and `binding`. The brief could have named `lent_reads` and `lend_choice_beside_null` as the nearest existing case to copy.
3. **Checks run:** the issue's probe and its variants on the old binary (useful: the whole-element shape failed too), the known-defect test, the cycle (one round was enough), program tests by filter, the `text_tiers::` it tests, clippy and pre-push. The only waste was the second expectations run, which only showed the two failing names again.
4. **One change:** builder.md could say that `pre-push --only expectations` must be compared against a run on `$NIKAIA_OLD`, or the step could print which failures `develop` already has.
5. **The issue:**
   - `wrong I7`: it suspected the emitter's `if`-as-value branch, but the cause was the checker, which never marked the choice lent.
   - `knowledge: Checker and views | lent_reads is the per-node fact that makes the emitter write & at a single arm of a choice; a let over a choice reuses it (lend_choice_beside_null, lent_choice_of_places).`
6. **Traps:**
   - `Fact: Core | pre-push's expectations step on 2026-12-20 (HEAD dfb9cefc2) is red on a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again with HEAD's before binary too; check a red there with $NIKAIA_OLD before you fix it.`
   - `Fact: Checker and views | the let decision in check_core_stmt.nika (about lines 1660-2220) is one function in the pre-#2976 shape, so a new multi-line if head there gets re-indented by fmt; bind the condition to a let first.`
7. **Next builder in this area:**
   - `Fact: Checker and views | a let over a choice whose arm builds its own local next to a place read through a ref is still NK1343 at fee9d78c (2026-12-20); lent_choice_of_places declines it, and the fix is the Arm wrapping of lent_arms_view_and_new or a refusal, not decided yet.`
