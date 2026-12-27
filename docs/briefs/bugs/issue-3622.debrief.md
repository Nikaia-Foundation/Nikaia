1. **What cost the most.** Most of the wall time was the build cycle: `lower-std`, the build, then `lower-std` again. In turns, the most went to finding where the emitter writes `raw::alloc::<T>`. I grepped for the AST shape and for `::<{`, and the four greps before that one found nothing.

2. **What I looked up.** That `p.read()` as a statement drops the value (ADR-pointers-v1 D13). How to allocate raw memory in a test (`raw_memory_moves_a_struct_with_text_in_and_out.nika`). How to write a `Cleanup` impl. That a generic impl is written `impl Slots[T]` and not `impl[T]`: I wrote `impl[T]` and lost one turn to the parse error. A link to the raw-memory test would have covered the first two.

3. **Checks run.**
   - Useful: the issue's probe on `$NIKAIA_OLD`, the probes of other shapes, the fails-before run, the two tests under `--both-settings`, `pre-push`, and the fixpoint check.
   - Partly wasted: the generic, method and `sync` probes. They confirmed the issue was already fixed, but the first probe had already shown that.
   - Wasted: one no-op `sleep` call while the cycle ran.

4. **One change that would save the most.** The driver could run the issue's probe on HEAD before it starts a builder, and pass the result into the brief. An issue already fixed then becomes "pin it with a test" up front, with no confirming probes.

5. **What the issue lacked.**
   - My `wrong I5` in the report is the wrong label. The probe was right when filed, at 4ad6aa9bfc; it has since gone stale. `rules-gap`: no rule asks an issue's probe to be re-run before it is queued.
   - `knowledge: Core | A probe of a function nobody calls still compiles and runs it, so the issue's snippet needs a call from main to be proof.`

6. **Traps for the next builder.**
   - `Fact: Lowering | A call's type argument written as a bare name (f[T], raw::alloc[T]) is emitted by emit_core_args.nika (emit_call_path_types and the plain call beside it), not by emit_core_ty; a wrapping emit_core_ty adds must be added there too (type_argument_named).`
   - `Fact: Core | A type with a Cleanup lowers as CleanedSend<T> wherever emit_core_ty writes it, so a mismatch of CleanedSend<T> against T in NK1343 means a site that wrote the name as plain text.`

7. **Work area.** `Fact: none`. The brief named no topic section, and I measured nothing.
