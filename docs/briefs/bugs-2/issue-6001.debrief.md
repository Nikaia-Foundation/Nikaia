Fact: Core | A call of a field of code returns a boxed error below, so wherever its failure leaves a function with one named error the emitter must push `box_into_channel(world, scope)` before the `?`, as `emit_call_kept` does (2026-12-28, ec307a3c)
Fact: Core | `nikaia.contracts` does not record `code_throws`, so what a consumer must know of another package's field of code is filled in by `absorb_into` in `ledger_ops.nika` (2026-12-28, ec307a3c)
Fact: Core | `nikaia test --known` moves every known defect that passes, other issues' too, so check `git status` after it (2026-12-28, ec307a3c)
