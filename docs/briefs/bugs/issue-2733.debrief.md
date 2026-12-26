1. **Most cost:** two `lower-std` and build cycles. My new field first clashed with the existing `EmitWalk.uncopied` field (NK1172). Then pre-push refused the archived ADR-342 citation in my comments, which forced a second cycle of about 6 minutes.
2. **Lookups:** I had to find out myself that ADR-342 is archived and that its live successor is ADR-chain-loop-v2 D6. I also had to find where the `.copied()` gets written: the postfix site and `emit_list_root` in `emit_core_calls.nika`, and `emit_stmt_for_walked` in `emit_stmt.nika`.
3. **Checks run:**
   - The new test, run on the old and the new binary.
   - `nikaia test --filter` with `kani`, `chain` and `walk`.
   - The `copied_items` tests in `it`.
   - clippy, `cargo fmt`, pre-push with expectations, and the `lower-std` fixpoint.

   Wasted: the first `walk` run, whose failure was flaky and passed when rerun. Partly wasted: the cycle redone only to change a citation in comments.
4. **Change that would save the most:** a brief should cite only live ADR ids. The driver could map archived ids through `docs/history/adr/README.md` before it writes the brief.
5. **What the issue lacked:**
   - `wrong I7`: the Found's shape `for x in xs` already lowered to `.iter()` plus `num::value` on develop. Only `xs.iter()` walks, the chains and `join` still wrote `.copied()`.
   - `broke I5`: the issue gave no form that Kani is shown to accept. Kani is not installed locally, so the check could only be on the lowered text.
   - `knowledge: Core | ADR-342 is archived; cite ADR-chain-loop-v2 D6, or pre-push's adr-refs check refuses it.`
6. Fact: Core | Before you add a field to `EmitWalk` (`emit_state.nika`), grep for its name, because a clash only shows up as NK1172/NK1105 in a `lower-std` run.
   Fact: Lowering | `.copied()` is written in three places: the postfix site gated by `copied_walks`, `emit_list_root` for chains, and `emit_stmt_for_walked` for plain `for` loops; `join` goes through the postfix site.
7. Fact: none
