1. **Most time:** two full build cycles (`lower-std` plus the compiler), about 15 minutes or more each. The second was needed only because `nikaia fmt` had rewritten lines I didn't touch in three `emit_core_*.nika` files. Pre-push `expectations` took over 10 minutes. My first probe matrix was wasted on wrong syntax (`ref a: T` for `a: ref T`).
2. **Looked up:** where a proved read is lowered (`emit_expr_narrowed` in `emit_expr.nika`), what the bits of `narrowed_reads` mean (`check_facts.nika`), and how null-test markers sit in the scope (`check_narrow.nika`).
3. **Checks:** a probe matrix of about 50 shapes on the old and new binary, seven `--filter` runs at both settings, clippy, `cargo fmt`, the `lower-std` fixpoint and pre-push. Wasted: one test round with `--skip`, which `nikaia test` refuses, and the empty `nikaia-compiler --lib` run (0 tests).
4. **One change:** `builder.md` should say to run `fmt` on a scratch copy and carry over only your own hunks before the first cycle. That would have saved the second build.
5. **Issue lacked:**
   - `wrong I7`: it blames the final `return`, but every slot that writes `Some(` around a field read failed.
   - `broke I7`: the cause carried no `traced` or `suspected` mark, and no file or function.
   - `knowledge: Lowering | emit_expr_narrowed decides by the text already written (`Some(`, `&`), so a proved read that is only the base of a `.` must be emitted into its own EmitOut.`
6. **Traps:**
   - `Fact: Core | nikaia fmt still rewraps long lines, not only if/while heads, in emit_core_calls.nika, emit_core_leaves.nika and emit_core_reads.nika, so put your edit on HEAD's text before the first lower-std.`
   - `Fact: Probes | A missing & on a proved optional's field shows only with a let-bound optional, since a read-only parameter is an Option<&T> below.`
   - `Fact: Probes | A struct whose fields all copy, such as { yes: bool }, copies itself and hides move errors, so give it a String field.`
7. **Next builder:**
   - `Fact: Null-test narrowing | Key files are check_narrow.nika (proofs and bits), check_arm_leaves.nika (given up or back) and emit_expr.nika (emit_expr_narrowed).`
   - `Fact: Null-test narrowing | A null test pushes the binding again under the same id, so compare binding ids, not frames; a_lent_parameter in check_fields.nika still compares frames (read, no failing probe found, 2026-12-23, 233538f5).`
   - `Fact: Null-test narrowing | nikaia test --both-settings --project tests/compiler --filter narrow ran 33 tests, all passing (2026-12-23, 233538f5).`
