1. **Most cost:** the run fixed two more defects that the probe matrix turned up, and each had to be traced. One was range-literal `filter` getting `|x|` where rustc wants `&i64`. The other was a pausing lambda in an f-string hole that did not make its function async. Splitting the work into three commits took a few extra turns, and so did the shared `lowered.rs` digest, which `commit.nika` handles. The context also ran out once, and picking up again cost turns.
2. **Looked up:**
   - The emit path for pausing seq steps: `emit_call_pausing_entry` kind 1 → `emit_core_receiver` → `emit_core_postfix_base`.
   - ADR-231 D2 `filter_patterns` (`|&x|` for copied items).
   - The sync-inference walk in `foreign.nika` (`expression_blocks` / `holes_of`).

   The issue named the first one; the other two I found by tracing.
3. **Checks:**
   - Ran: the issue's probe, the three tests against the old binary (each failed) and against the new one (`--both-settings`), and the `it` filters filter, paus, lambda, lock, interpol, sync and range, all ok.
   - Also ran: the `lower-std` fixpoint, `cargo fmt --check`, clippy, and `pre-push` (I staged my files, ran it, then unstaged them).
   - Wasted: clippy probably was, since only lowered Rust changed and the fixpoint build already compiled it.
4. **Change that would save the most:** in builder.md, say that each step commit gets its own `lowered.rs` digest from `commit.nika`, so splitting the work into several commits needs no hand work on `lowered.rs`.
5. **What the issue lacked:**
   - The I7 cause held (`emit_core_postfix_base` parenthesises a Range or Binary receiver in argument position); otherwise `complete`.
   - `knowledge: Lowering | a pausing seq step's receiver is emitted through the postfix base (parenthesised), so any warning or shape bug in argument position starts in emit_core_receiver.`
6. **Traps for the next builder:**
   - `Fact: Lowering | open_items_of returns null for an Expr::Range receiver, so range-literal item facts (copies, filter |&x|) must be checked by the Range shape itself.`
   - `Fact: Lowering | foreign.nika's sync walk (expression_blocks) must visit holes_of(expr); a new expression part holding lambdas that the walk skips leaves the function sync while its body awaits.`
   - `Fact: Core | lowered/logic/* can change in the tree from another agent's logic source after lower-std; never stage it with a compiler fix.`
7. `Fact: none`
