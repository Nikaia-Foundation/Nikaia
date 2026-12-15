1. **What cost the most:** four trace build cycles of about 5 minutes each, plus one more wasted on a trace that didn't compile (NK1125 on `ty?.generics`). I built the issue's suggested fix in `rules_typed_lets` before checking its cause. Like the earlier attempt, it had no effect.
2. **What I had to look up:** that a ruled literal is rewritten after parsing into a block (`tr_checked_literal` in `type_rules.nika`), and that `shape_of` counts that block's inner `let` as a second binding. Neither the brief nor the facts say either.
3. **Checks:** useful were the variant probes with `check --asserts` (noG, noH, v1–v6), the traces, the 55 filtered tests, the fails-before run on `$NIKAIA_OLD`, pre-push and the fixpoint. Wasted were the first build of the issue's fix, the broken trace build, and my grep for failures, which matched `failed` in passing summaries too.
4. **One change:** builder.md could say to bisect a probe by deleting items and calls first (about one minute on the old binary) before tracing. Doing that first would have shown at once that the dropping write is in `main`.
5. **What the issue lacked:**
   - `wrong I7`: the cause named (`G`'s method writes `grown.mask`) was false. The write was `g.mask` in `main`, untyped because a checked literal is a block.
   - `knowledge: Ledger and bounds proofs | A literal of a type with a rule reaches the bounds passes as { let t = T {…}; assert(…); t }, not as Expr::StructLit.`
6. Traps the next builder will meet:
   - `Fact: Ledger and bounds proofs | shape_of counts a checked literal's inner binding (named by tr_binding_of: the type's name with its first letter small), so let g = G {…} makes g bound twice in shape.twice.`
   - `Fact: Core | A grep for "error|failed" over nikaia test output also matches "0 failed"; grep "FAILED" instead.`
7. For the next builder in Ledger and bounds proofs:
   - `Fact: Ledger and bounds proofs | The rule report is probed fastest with target/fast/nikaia check --asserts F.nika on a scratch copy, grepping "not looked|not found"; deleting items finds the dropping body without a build.`
   - `Fact: Ledger and bounds proofs | rules_typed (bounds_rules.nika) types locals by shape_bound_counts and rules_checked_literal since faf891e1 (2026-12-13); an untyped receiver's write drops the field in every type (rules_outside).`
