1. **Most turns:** finding why the variant part stayed owned. I read about 12k lines of `text_tiers.nika` (`method_kinds`, `tie_stored`, `flow_value`) before I saw that `tier_struct_field` has the walked-element, lent-field and handed-back rules and `flow_payload` has none. After that, each layer (tiers, then NK2106 in the checker, then the missing `&` in the emitter) cost a full 10-minute build cycle.
2. **Looked up:** ADR-views-v5 D16 and D5, and the struct/variant twins across files: `tier_struct_field` vs `flow_payload` (tiers), `!want.is_a_view()` around `hands_over` (check_core_places vs check_core_call), and `lent_fields` vs `lent_reads` for the `&`.
3. **Checks:** the probe matrix on the old binary (useful: it showed the struct shape already passed), `--tethers` (the fastest way to see which tier a part got), three build cycles, the touched filters, and `pre-push` with `expectations`. Wasted: a standalone `nikaia check` of `text_tiers.nika` (killed after 10 minutes), and one cycle spent on the handed-back (`back`) plumbing that I then reverted.
4. **One change:** a facts line saying each place where the struct form handles views has a variant twin to keep in step, listing the three sites by name. That would have saved about 30 turns.
5. **What the issue lacked:**
   - broke I5: no expected output, and the struct shape it names already passed on develop.
   - broke I7: no traced or suspected cause.
   - wrong I7: "D16 could make them views ... a decision" — D16 already decides variants, so no decision was needed.
   - knowledge: Probes | `nikaia check --tethers F.nika` prints the text tier of each field and variant part, even when the program is refused.
6. Traps:
   - Fact: Lowering | A struct field and a tuple variant part are handled separately in three passes (`text_tiers.nika` `tier_struct_field`/`flow_payload`, `check_core_places`/`check_core_call_variant_parts` hand-over guard, `lent_fields`/`lent_reads` for the `&`); a view rule added to one needs its twin.
   - Fact: Core | Never run `nikaia check` on a compiler `.nika` file alone; it runs past 10 minutes, and `lower-std` is the check for those files.
   - Fact: Lowering | A cycle whose `lower-std` re-lowers a compiler file also rewrites `crates/nikaia-std/src/compiler/nikaia.proofs`, and that file goes in the commit.
7. Fact: none
