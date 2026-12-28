1. **Most time:** five build and `lower-std` cycles of 5-10+ minutes each. Two were avoidable: a `parts_changed` set I added and then removed, and a holder walk that looped forever when `for mut` names shadow each other. I found that one only when rereading my diff.
2. **Looked up:** how a literal's lending is spread over the checker (`lent_fields`, `lent_reads`), `view_changes.nika`, `buffers.nika` and the emitter; that the keep plan runs without checker facts; ADR-views-v5 D5, D9, D17 and ADR-tether-v1 D9, D23.
3. **Checks:** about 45 probes, `nikaia test --both-settings` with four broad filters, clippy, pre-push, unproved, the Rust `it` filter, warnings. Wasted: the first clippy run (`head` hid its result, so I ran it again), and probes with my own slips (`mut f`, `len()` on text, `ref String` warnings).
4. **One change:** have builder.md ask for a reread of the whole `.nika` diff, and a probe of the already working sibling form of every shape, before the first build.
5. **Issue lacked:**
   - `rules-gap`: the working sibling form (the struct literal) was named, but not which unsafe shapes must stay refused (a later change, an inner block, a `mut` parameter, `self`).
   - `knowledge: Lowering and lower-std | The keep plan (buffers.nika) runs on the parsed file and the ledger without checker facts, so a rule there that needs a type must derive it from declarations.`
6. **Traps:**
   - `Fact: Probes | A lambda that changes a capture, passed to a parameter written mut f: fn(i64), is NK1343 for any body (2026-12-26, 6eccf5b2), so write f: fn(i64) in lambda probes.`
   - `Fact: Lowering and lower-std | vc_stored_in's loops map can hold a cycle when nested for mut names shadow each other, so bound any walk along it.`
   - `Fact: Core | Redirect clippy to a file and print its exit code, since a grep piped to head can hide the errors.`
7. **Next builder, views:**
   - `Fact: Views and lending | A value lent into a view position needs four places to agree: lent_fields and lent_reads (checker), vc_lent_part (view_changes.nika, NK2305), owner_roots and flow_into (buffers.nika, keeps), and the emitter's & or opened_fields.`
   - `Fact: Views and lending | Measure with nikaia test --both-settings --filter view, then lent, keep, assign: 528, 266, 346 and 50 passed on 2026-12-26, on the tree committed as 6eccf5b2.`
