1. **Cost:** three build and `lower-std` cycles (1:45 to 3 min per lowering, up to 5:25 per build) plus a fixpoint each. The third cycle was needed because the fixpoint showed my slot rule also catching `m[a] ?? m2[a] ?? return` in `check_calls.nika`. Lowering HEAD plus one hunk of a file holding another run's edits needed a script of my own.
2. **Looked up:** the pending-`??` mechanism (`CheckPendingCoalesce`, `a_pending_coalesce_is_lent`), the slot emission (`slot_fallbacks`, `emit_flow_new_slot`, `emit_stmt_declare_slots`), `lending_let` also being set for arguments, and ADR-279 D5, D7, D10 and D12.
3. **Checks:** about 60 probes, nine `nikaia test` filters, the known-defect run, `it` filters, clippy, and pre-push (1,295 expectations). Wasted: the first probe run (a syntax slip in my shared header), the first clippy run (cut off by `head`), and a first bless without empty `.stderr` files. I did not run `scripts/unproved.nika`.
4. **One change:** let `lower_mine.nika` take a file's staged version, and say so in builder.md.
5. **Issue lacked:**
   - `wrong I5`: the comment says a named local as the fallback gives `NK1343`; on HEAD 79f5203b it gave `NK1131`.
   - `rules-gap`: whether a plain `let` counts as "only read" had to be inferred from "as here" and the expected output 1; ADR-279 D5 lists `let` under kept.
   - `knowledge: Checker and views | A ?? that may lend is pushed to flow.pending_coalesces and settled later, by a_pending_coalesce_is_lent at a read or a_pending_coalesce_is_taken at the statement's end.`
6. **Traps:**
   - `Fact: Checker and views | flow.lending_let is true for call arguments as well as for an immutable let, so it cannot tell the two apart; compare flow.let_value with the node's id for a plain untyped let.`
   - `Fact: Lowering and lower-std | A lambda's body statements go through emit_stmt, so a slot from emit_flow_new_slot is declared inside the lambda.`
   - `Fact: Probes | nikaia test --bless records a refusal only when an empty NAME.stderr already exists.`
7. **Next builder:**
   - `Fact: Checker and views | ?? is decided in check_core_ops_coalesce (check_core_ops.nika), written by emit_core_coalesce (emit_core_flow.nika), and its views are followed in vc_view_of (view_changes.nika); a new lending form touches all three.`
   - `Fact: Checker and views | nikaia test --filter fallback, element, slot, coalesc, view, lent, map_, lambda and jump cover ??; with a 45 s build they took about 7 minutes together (2026-12-27, before 18aea07b).`
