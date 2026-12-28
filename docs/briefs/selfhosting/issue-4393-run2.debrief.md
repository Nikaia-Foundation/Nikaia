1. **What cost the most:** the two build cycles (old binary's `lower-std`, build, new binary's `lower-std`, then the fixpoint build). After those, `nikaia fmt`: it rewrote the old broken-`if` heads in `check_core_expr.nika` and `check_core_flow.nika`, so I restored the pre-fmt copies and re-applied my own lines in fmt style.
2. **What I looked up:** where `if`/`match` are checked (`check_core_value_of` → `check_core_flow_if`/`check_core_flow_match`), how `copied_views` is keyed (`node_key`/`id_of`, read by the emitter in `emit_expr_variable`), and where `CheckFlow` is built. The first run's comment named the design but not these places.
3. **Checks:** the known test on the old and new binaries, two cycles, `--known`, the `cop` and `arm` filters, clippy on `nikaia-compiler`, pre-push. None was wasted. The fixpoint round only confirmed what was already stable, but the rules require it.
4. **Change that would save the most:** when a run is blocked after tracing a fix, it should leave the fix as a diff that is kept (a `wip/*` branch or a patch in the issue comment). The next run could then apply it instead of rewriting it from a prose comment.
5. **What the issue lacked:**
   - `wrong I7: the Found suspected emit_expr.nika's arm emission; the cause was in the checker: no copied_views fact was recorded for a lent copy-parameter leaf beside a value arm; the emitter already writes `*name` for copied_views.`
   - `broke I13: the comment saying #4476's fix "has landed locally" did not name the commit (10d18d0ac).`
6. Fact: Lowering and lower-std | `nikaia fmt` on `check_core_expr.nika` and `check_core_flow.nika` also reflows their pre-#2976 broken-`if` heads, so copy the file before formatting and keep only your own hunks.
   Fact: Checker and views | A lent parameter's read is `Ty::Named` (the value's type) in the checker but `&T` below; for the emitter to write `*name` at a leaf, put its `id_of` into `facts.copied_views`.
7. Fact: none
