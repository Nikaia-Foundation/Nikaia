1. **Most time:** the one build cycle (`lower-std`, build, `lower-std`) and the run of the 62 `stream` tests. Finding the cause took about 15 turns: I followed `__wg_one` from the emitter back to the checker's `copied` rule.
2. **Looked up:** where `stream_read_loops` and `lent_stream_loops` get filled and where `copied_loop_bindings` is set (`check_core_stmt.nika`). I also had to find that winnow-grammar's `_reader_each` callback hands `&T` (`examples/held_profile.rs`), and that the `String` path writes `let v = *v;` but the reader path does not.
3. **Checks:**
   - Run: the probe matrix of 8 item types on the old and the new binary, the fails-before run on a copy, the `stream` filter run (62 passed), `pre-push` and the `fmt` diff.
   - Wasted: the first fails-before run of the test file in place under `tests/compiler/tests`, which printed nothing.
4. **Change that would save the most:** builder.md could say: "compare the lowered `.rs` of the working shape with the failing one before reading the emitter". `nikaia lower` on both probes showed the missing `let v = *v;` at once.
5. **What the issue lacked:**
   - `wrong I7: the cause was the checker's copied rule in check_core_stmt.nika, which skipped read stream loops, not emit_grammar.nika or emit_core_leaves.nika`
   - `broke I5: To build item 1 says the known test was filed with the issue, but it was not in the tree`
   - `knowledge: Checker and views | a for over a @stream entry reading an io::Stream is marked read (stream_read_loops), not lent, so any rule gated on lent skips it`
6. Fact: Checker and views | The engine's `_reader_each` and `_str_each` callbacks both hand the item as `&T`; the loop gets a copied value only through `copied_loop_bindings` (`let v = *v;`), so a stream-loop kind left out of that rule gives rustc a `&i64`.
   Fact: Core | `nikaia run` on a file inside `tests/compiler/tests/` can print nothing; copy it to the scratchpad for a fails-before run.
7. Fact: none
