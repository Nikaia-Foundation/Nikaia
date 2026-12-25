1. **Most time:** four build cycles. The first held the fix. The second and third closed a hole it opened: a slot view leaving its block went from NK1102 to NK1343. The fourth only took out `nikaia fmt`'s reflow of old code.
2. **Looked up:** ADR-text-representation-v2 D13/D14 (both kinds of text, nothing copied), the slot mechanism of #1256 in `check_core_ops_coalesce` and `emit_core_coalesce`, and `comptime` as the word for a constant.
3. **Checks:** about 70 small probes on the old and new binary, `lower-std` to its fixpoint, 14 test filters, clippy, pre-push (`expectations`, 1141 tests). Wasted: `cargo test -p nikaia-compiler --lib` (0 tests), and the `view`, `text` and `list_` filters largely overlap.
4. **One change:** builder.md should say to probe where a new view can escape (`push`, assignment, `return`, last value, struct field) before the first build; that would have saved two cycles.
5. **Issue:**
   - `rules-gap`: it named one shape; `list.first()`, `get`, `map[k]`, the reversed order and a made fallback failed for the same cause.
   - `knowledge: Lowering and lower-std | A ?? that makes text beside a view puts it into a slot declared before the statement (slot_fallbacks, jump_lefts), so its answer is a &str that ends with that block.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A block's names are out of scope when check_function_tail_checks asks the last value, so record what a name is at its read in check_core_expr.nika, not by state.binding there.`
   - `Fact: Lowering and lower-std | The checker types list.first(), set.first() and map.get(k) as String? although each is a view below; ask lent_ends, std_gets or from_a_map, never is_a_view() alone.`
   - `Fact: Core | nikaia test --bless writes nothing for a program that is refused; write its .stderr with nikaia check tests/NAME.nika from tests/compiler.`
   - `Fact: Core | A compiler .nika constant is written comptime NAME: i64 = 0; const does not parse.`
7. **Same area (views and `??`):**
   - `Fact: Views and ?? | Key files: check_core_ops.nika (check_core_ops_coalesce, check_core_ops_a_mixed_chain, check_core_ops_past_its_slot), emit_core_flow.nika (emit_core_coalesce), check_arm_leaves.nika (choice_of_views_and_text), view_changes.nika (vc_got_view).`
   - `Fact: Views and ?? | nikaia test --filter coalesce and --filter fallback in tests/compiler cover the area: 53 and 68 programs, all green (2026-12-25, 04e65409).`
