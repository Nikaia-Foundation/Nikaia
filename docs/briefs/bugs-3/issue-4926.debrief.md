1. **Cost:** six `lower-std` and build cycles of roughly 10-20 minutes each. Three were for things found late: the `mut` method argument, the unproved ratchet, and a false refusal of a view held across two statements. The interrupted session also cost a repeat of the final checks.
2. **Looked up:** ADR-views-v5 D11's rule on copying values (read before the call), `walk.held` in `emit_expr.nika`, how `VcAsk` gets its sets without Rust changes, and `scripts/unproved.nika`.
3. **Checks:** probes on the old and new binaries, `test --known`, four test filters, pre-push with expectations, the ratchet, clippy, `it` filters. Wasted: the first `view` and pre-push runs (before the last fix), the `it` filter `view_changes` (matches 0 tests), one probe round on a set with a typo, and an uncached HEAD lowering that did not settle the `fmt.rs` question.
4. **One change:** put `nikaia run scripts/unproved.nika -- --check --package crates/nikaia-compiler/src` in builder.md's cheap checks, to run before the second cycle.
5. **Issue:**
   - `wrong I6`: *Done when* expects NK2305 for `ps[i].a.take(ps[j].b)`, but the probe's `C { n: i64 }` copies and is read before the call.
   - `knowledge: Lowering and lower-std | vc_methods_all judges a method by name alone, so take or next, which std has too, is never judged as changing its receiver.`
6. **Traps:**
   - Fact: Core | A change to a compiler `.nika` must pass `scripts/unproved.nika -- --check`; pre-push does not run it.
   - Fact: Lowering and lower-std | `walk.held` maps a node to the text `emit_expr` writes for it, but `emit_core_field` reads an index base directly, so it needs its own `held` check.
   - Fact: Lowering and lower-std | `mut_receivers` may refuse only within one call; across statements it falsely refuses views that outlive `self` (#3363).
7. **Work area:**
   - Fact: Ledger and bounds proofs | A field named like another type's method costs that type proofs: a small probe lists 7 unproved checks instead of 2 (2026-12-25, working tree of 8097fe8e).
   - Fact: Ledger and bounds proofs | The compiler package stands at index 972, overflow 963, division 3 (2026-12-25, 8097fe8e); one `--check` run took 3 min 19 s.
   - Fact: Views and NK2305 | Start in `view_changes.nika`: `vc_lent_path` (what Rust borrows), `vc_shared` (one element, two fields), and `emit_core_share_element` in `emit_core_calls.nika`.
