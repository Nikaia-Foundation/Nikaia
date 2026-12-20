1. **Most time:** two build cycles. The first one fixed only the no-rule case, because the rule pass wraps the call in a block. Writing the probe also took several tries: `List[i64]` and `[i64]` are not Nikaia; a list is `Vec[i64]`, and a cut is handed back as `ref Array[i64]`. `nikaia fmt` rewrote 258 lines of the pre-#2976 shapes, so I needed one extra `lower-std` after putting back HEAD's text.
2. **Looked up:** where a call is bound before a `let` (`emit_core_hold_indexed_call` in `emit_core_reads.nika`); how `type_rules.nika`'s `tr_leaving` wraps a call; that `index::get`'s `&'b T` impl ties the result to the inner reference; and how to write a list and a cut type in a probe.
3. **Checks:** probes on `$NIKAIA_OLD`, `nikaia lower` to read the Rust, two cycles, tests filtered by `cut`, `held` and `rule`, clippy, fmt and pre-push. The `nikaia fmt` of the whole file was wasted; running fmt on a scratch copy would have shown my hunks were already in style.
4. **One change:** in builder.md, "run `nikaia fmt` only on a scratch copy of a file still in the pre-#2976 shape (#4100)".
5. **The issue:**
   - `wrong I7`: it says the no-rule probe prints 1; it fails too, because the emitter never bound a method call's result before a cut, and the rule's block is a second shape of the same miss.
   - `broke I5`: the probe snippet is not written out whole; it gives only the one line, not its struct and methods.
6. `Fact: Probes | A list in a probe is Vec[T] (not List[T] or [T]), and a cut of it is returned as ref Array[T]; ref Vec[T] is NK1104.`
   `Fact: Lowering | A type rule's claim wraps a self-method call as { assert(...); call } (type_rules.nika tr_leaving), so an emitter check on the call's shape must also look through a Block's tail.`
7. `Fact: none` (no topic section named, nothing measured).
