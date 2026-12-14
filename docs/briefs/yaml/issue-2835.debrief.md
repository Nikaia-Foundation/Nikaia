1. **What cost the most:** building a probe that reaches the defect at all. My first try (`emit Item { word: w }`) drew NK1106. The second, a view-returning helper, raised the engine's `'static` error on top of this one. The shape that works was a helper `fn view(w: String) -> Item` to make `Item` hold views, with the emits passing only literals. The cycle itself took one round.
2. **What I looked up:** the "defect above" the Found line points to. It is only in the #2417 run reports (winnow-grammar forcing emitted items to `'static`), not in the issue.
3. **Checks:** a probe on `$NIKAIA_OLD`, one cycle, a fixpoint build (0.08 s), the new test both ways, the `grammar_stream` and `grammar_emit` filters, pre-push and the commit dry run. Wasted: one `sleep 0` call and the pre-push `lowered-digest` red, which came from another agent's `buffers.rs`.
4. **One change:** builder.md should say that pre-push's `lowered-digest` turns red when another agent's lowered file is dirty, and that `commit.nika` rewrites the digest anyway.
5. **What the issue lacked:**
   - `broke I5`: no probe. "Only shows once the defect above lets such an item be emitted" points at a Found the issue doesn't contain, and the issue doesn't say a literal-only emit of a view-holding type reaches the defect today.
   - `rules-gap`: a Found that depends on a sibling Found ("the defect above") should carry that sibling's text or issue number.
6. **Traps:**
   - Fact: Probes | To make an emitted `@stream` item type hold views without the engine's `'static` rejection, give it a view-returning helper (`fn view(w: String) -> Item`) and emit only literal-filled items.
   - Fact: Lowering and lower-std | Pre-push `lowered-digest` is red whenever another agent's lowered file is dirty in the tree; `commit.nika` stages the digest of the committed set, so it is no failure of yours.
7. **Work area:**
   - Fact: Grammar emit | `emit_stream_rule` in `crates/nikaia-std/src/compiler/emit_grammar.nika` writes the entry's fold, whose closure uses `'_` (`folded`), and the item rule `__wg_<entry>_item`, which uses `'a` (`item`), since d1dc1205 (2026-11-28).
   - Fact: Grammar emit | An emitted item that views the input still fails, because winnow-grammar a310181's `emitted_type` forces it to `'static`; this is the open #2417 finding (seen 2026-11-28 on 7e55fa065).
