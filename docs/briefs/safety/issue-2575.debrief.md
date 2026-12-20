1. **Most turns:** working out the view walk in `view_changes.nika` (VcWalk, `vc_pointer_of`, `vc_block_from`) well enough to hook NK2307 in. After that, looking for a way to get a dependency's pointer operations to `project_check`, which ended in "needs Rust". The two build cycles cost little: the first `lower-std` refused three small slips.
2. **Looked up that the brief could have handed me:** where pointer views live (`vc_pointer_of`, VcView.pointer); where NK1308 becomes NK1309 for a dependency (`project_check_let_raw_sinks_through`, `manifest_allow`); that ProjectCheckHost has no way to pass checker facts; and how the ledger writes `touches`/`locks` (`ledger_text.nika`, `locks.nika`).
3. **Checks run:** the probe matrix on the old and new binaries; the `--filter` runs for pointer, raw_, extern, c_function, unsafe and address; clippy; pre-push; the commit dry run. Wasted: the first `NIKAIA_OLD` loop, which counted lines and was ambiguous until I ran it once more; and the D8 `nikaia build` probe, which only showed that the ledger records no `touches` line for any of its functions.
4. **One change that would have saved the most:** the brief should name, per *To build* item, the function to extend and the channel it reports through. For D10 that is "the checker does not know the package; project_check does". That would have shown at the start that item 10 needs a decision.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not say that D10 needs a channel from the checker to `project_check_check` that does not exist in Nikaia.
   - `knowledge: Ledger and bounds proofs | an extern declared in the program gets no locks line, which reads back as Lock::No, so ADR-c-boundary-v1 D4's fail-closed entry is not built and D8 has no model to copy.`
   - `broke I9`: item 11 (Miri in CI) is a CI workflow change on Actions.
6. **Traps for the next builder:**
   - `Fact: Core | ask.own.functions[k] ?? ask.library.functions[k]` without a terminal `?? return/continue` draws NK1185/NK1102 (a map read is a view); put it in a helper that ends `?? return false`.
   - `Fact: Core | let mut s = ""` later assigned owned text draws NK1105; write `let mut s: String = ""`.
   - `Fact: Lowering | nikaia fmt reindents the multi-line if conditions already in view_changes.nika, so a commit there carries reindent hunks that are not yours to review.`
7. **For the next builder in this work area:**
   - `Fact: Ledger and bounds proofs | locks derivation is locks.nika (callee_lock, resolved_into), the ledger text is ledger_text.nika:245, an extern's entry is ledger_items.nika declared_extern; D8 hooks there (2026-12-14, e7694d0ec5).`
   - `Fact: Ledger and bounds proofs | the d8 probe (raw::alloc fill, its caller, extern puts), built with nikaia build on 2026-12-14 at e7694d0ec5, writes no touches line for any function and locks only for main (println).`
