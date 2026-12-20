1. **Most cost:** the pre-push expectations step. Run with nothing staged, it skips the check and its output gives no sign of that. Staged, it went red on two move-check programs (`let_moved_read_again`, `a_moving_field_taken_out_of_a_parameter_still_keeps_it`). Both are already red on the 949079a17 binary, so I spent three runs proving they weren't mine. Before that, one lower-std cycle was lost to NK1102: a `for` over a string array literal pushes views into a `Vec[String]`.
2. **Looked up:** where `$Scope`, `$done` and `$callAsync` live in `cexport_wasm_js_text.nika`; that `c_boundary::put` is null-safe; that `__nikaia_c_*` records derive Copy; and that `CxOut` has no `?`-buffer variant, so the decision's "?-flagged result" clause has nothing to apply to. The brief could have named all four.
3. **Checks:**
   - Useful: the old-binary run of the new test (fails-before), one full cycle plus the fixpoint lower-std, `--both-settings` on the wasm, bind_js and c_library filters, clippy, `fmt --check`, and a scratch leak check with `_free` skipped.
   - Wasted: the first pre-push with only the test staged (expectations skipped) and the old-binary re-run of the two unrelated reds.
4. **One change that saves the most:** builder.md could say that pre-push expectations runs only when compiler sources are staged, and that the driver keeps a list of programs red on develop to compare against.
5. **What the issue lacked:**
   - `knowledge: Core | the .js runtime (`$Scope`, `$done`, `free`) is text in cexport_wasm_js_text.nika, and the generated Rust per library is in cexport.nika's cx_hosted.`
   - `wrong I3`: the decision names a "?-flagged result", but `CxOut` has no such variant.
   - `rules-gap`: no rule asks an issue to list the expectations already red on develop.
   - Otherwise the issue was complete.
6. **Traps:**
   - `Fact: Self-hosting syntax gaps | `for s in ["a","b"] { v.push(s) }` draws NK1102 (views of literals), so push String literals one by one or `.to_string()` them.`
   - `Fact: Core | pre-push --only expectations prints "expectations skipped" unless compiler sources are staged; stage your files first.`
   - `Fact: Core | a lower-std that re-lowers a compiler .nika also rewrites crates/nikaia-compiler/src/nikaia.proofs, which belongs in Files:.`
7. **Work area (wasm):**
   - `Fact: WebAssembly | a pausing buffer or list result goes through `__nikaia_hand_over` (cx_hosted, cexport.nika) and `$Scope.over/readOwned/readOwnedMany` (cexport_wasm_js_text.nika); test wasm_library_hands_back_a_buffer_after_a_pause, 2026-12-20, b4cdf9c1.`
   - `Fact: WebAssembly | leak check: 100 calls of pairs(1000) leave memory.buffer.byteLength unchanged after the 10th call; with _free skipped it grows (2026-12-20, b4cdf9c1).`
