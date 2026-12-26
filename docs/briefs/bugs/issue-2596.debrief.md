Committed `ae6ddeadb` locally: only the two regression tests. `develop` fixed both shapes while my run was paused, so my two compiler fixes were redundant and I took them out again.

1. **Most cost:** I built and traced two fixes over about ten build cycles: the single-reader case and the diamond's missing `&`. The run was then interrupted. When it resumed, HEAD (`0624ad789`) already passed both tests, so all that work was thrown away. On resume I had not re-run the issue's probe on HEAD; doing that first would have shown it at once. Lesser cost: the commands I first tried were `nikaia run FILE` and `nikaia test` with a bare filter name. Both are refused; the working ones are `nikaia test --filter` and copying the file to a scratch directory to run it.
2. **Looked up:**
   - ADR-async-5 was renamed ADR-async-v6, so the citations in my test comments had to change.
   - ADR-282 D7: a name read again later is read as a view (`lent_reads`).
   - Where the emitter's shared-read shortcut sits: `emit_core_args.nika`, around line 1033.
3. **Checks:**
   - Useful: the `async` test filter (143 passed), the new tests on the stored binaries in `target/bins`, `pre-push.nika`, and the commit dry run.
   - Wasted: the trace rebuilds in `check_references.nika` and `check_arguments.nika` (the argument type was not the cause), and every cycle after the first merge from `develop`.
4. **Change that would save most:** builder.md should say that a resumed or interrupted run first re-runs the issue's probe on HEAD's binary (`$NIKAIA_OLD`), before it continues any uncommitted work.
5. **What the issue lacked:**
   - `knowledge: Core | $NIKAIA_OLD is HEAD's build, and target/bins/<sha> holds older builds, so a "failed before the fix" test is checked against an older sha when HEAD already passes.`
   - Otherwise `complete`.
6. Traps the next builder will meet too:
   - Fact: Core | `nikaia lower FILE` inside `tests/compiler/tests/` leaves `nikaia.contracts` and `nikaia.derived` there; lower in a scratch directory instead.
   - Fact: Core | `Ty.shown()` drops the view flag of text (`ref String` prints `String`), so trace with `is_a_view()`.
   - Fact: Lowering | `emit_arg_a_shared_read`'s shortcut in `emit_core_args.nika` bypasses `emit_expr_written`, so a `&` that `lent_reads` asks for is not written there.
7. Fact: none
