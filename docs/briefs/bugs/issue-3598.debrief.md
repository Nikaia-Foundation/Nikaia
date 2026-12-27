1. **What cost the most:** the first fix only counted `T?` in `is_a_buffer`. That wrongly kept values in about 15 lowered compiler files, so I needed extra cycles to recognise `x ?? lit/return` as moving the buffer. After that, pre-push's expectations step showed my change had broken an NK2302 refusal, which meant tracing `own_buffer` from views.nika back to `a_call_buffer`.
2. **Looked up:**
   - The views check (`rsrc_*` in views.nika) takes its "buffer of its own" from buffers.nika's `made_here`, through the `own_buffer` callback.
   - `FnContract.borrows` lists the parameters a callee's result is a view of.
   - How the emitter writes `EmitStmtKept` and the hulled-nullable rebinding.
3. **Checks:**
   - Run: the issue probe on HEAD and on my build, the lower-std fixpoint (three cycles), the filter runs (buffer, kept, keep, tether, nullable), `--known`, the unsafe-crates script with Miri, clippy, fmt, and pre-push twice.
   - Wasted: the filter runs did not catch the NK2302 regression; only pre-push's full expectations run did. Running expectations right after the first green fixpoint would have saved one cycle.
4. **Change that would save the most:** builder.md should say that any change to `makes_a_buffer`/`is_a_buffer` also changes the views check (`own_buffer`), so the builder should run pre-push's `expectations` step before writing the report.
5. **What the issue lacked:**
   - `wrong I5`: the expected output `<bbb>` is wrong; the probe correctly prints `<!bbb>`.
   - `rules-gap`: the decision named `Option<&B>` for `put_viewed`, but `impl Viewed for Option<B>` plus a `.as_deref()` rebinding was enough. A decision that fixes a signature before anyone has tried it can mislead.
   - `knowledge: Lowering | a call result is a buffer of its own only when the callee's contract has empty borrows; otherwise it views the argument`.
6. **Traps for the next builder:**
   - `Fact: Lowering | buffers.nika's made_here also feeds views.nika's NK2302 check through own_buffer, so widening what counts as a buffer can silence a refusal; run pre-push --only expectations after such a change.`
   - `Fact: Core | after a nightly update, check-unsafe-crates fails until you run rustup component add miri rust-src.`
7. **Facts for this work area:**
   - `Fact: Tether and keeps | key files: tether.nika (makes_a_buffer, a_call_buffer, is_a_buffer), buffers.nika (made_here, is_the_buffer, KeepPlan), emit_stmt.nika (EmitStmtKept), crates/unsafe/tether/src/lib.rs (Viewed).`
   - `Fact: Tether and keeps | on 2026-12-20 at c02cd766, tests/compiler expectations stand at 980 of 982 green; a_moving_field_taken_out_of_a_parameter_still_keeps_it and let_moved_read_again were already red at 9832c489.`
