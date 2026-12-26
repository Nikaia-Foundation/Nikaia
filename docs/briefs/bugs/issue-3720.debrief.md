1. **What cost the most.** Two things. First, showing that the suspected cause was wrong: the `keep self` comes from text_tiers.nika `hands_back_a_piece_of_self`, which writes it on purpose, not from keeps.nika `hands_back_its_last`. Second, finding where NK2305 hands a value over. The check never looked at a method's receiver, so after the first build the shape still gave NK1343 and I had to fix a second place.
2. **What I looked up.** ADR-views-v5 D2, D9 and D12. That the checker fact `receiver_views` makes a `let` a view of the receiver. That `method_callees` maps a receiver node to its ledger key. That a contract shows `keep self` as `(self)` and a lent `self` as `(ref self)`.
3. **Checks run.**
   - Useful: probes on the old binary, two build cycles, `test --known`, filtered `--both-settings` tests (1453 passed), pre-push, and `--only expectations`.
   - Partly wasted: the second build, which a probe matrix including a keep-self receiver would have avoided. Also a turn ruling out the two failures that were already red on develop.
4. **One change to the brief or builder.md.** Name the two tests already red on develop (from the driver's last gate) in the brief, so a builder doesn't re-check them.
5. **What the issue lacked.**
   - `wrong I7`: it suspected keeps.nika `hands_back_its_last`; the writer is text_tiers.nika `hands_back_a_piece_of_self`, on purpose (D2).
   - `broke I5`: it gave no expected result for the migrated program. By D9 it is NK2305, not "the migration must not write `keep self`".
   - `knowledge: Lowering | NK2305 hand-over checks lived only in vc_changes_in's call arguments, never a method receiver.`
6. Fact: Core | `pre-push` expectations are red on develop at ddbdb0b39 with a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again; check against the old binary before blaming your change.
   Fact: Lowering | `x?.vec_field.contains(..) ?? false` is NK1125; use a helper fn with `let found = x ?? return false`.
7. Fact: Views and NK2305 | Key files: view_changes.nika (`vc_changes_in`, `vc_refuse_hand_over`, `vc_view_of`) and check_core_method.nika (`receiver_views` after `check_core_call_on`); views held only as temporaries inside one expression still give NK1343 (2026-12-20, ee5bde77).
