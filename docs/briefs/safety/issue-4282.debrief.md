1. **Most time:** three `lower-std`/build cycles of about 8–10 minutes each. The first refusal design reported a pointer taken *after* the move into the keep, and it also reported NK2306 a second time where `view_changes` already does. I found both only after a build, because those two shapes were not in my probe matrix before the first cycle.
2. **Looked up:**
   - ADR-pointers-v1 D4 and D5, and ADR-tether-v1 D23.
   - That `buffers.nika` runs after `view_changes` and reads its give-ups.
   - That the plan's refusals reach the checker through `contracts/tether.rs` (`refusals_of`).
   - How the late put is emitted (`__keep.put(xs)` right after the last change).
   - That a "1 other error" summary line is normal for an NK2306 `.stderr`.
3. **Checks:**
   - Useful: the probe on the old binary, the fails-before run with `$NIKAIA_OLD`, the probe matrix after each build, the touched `tests/compiler` filters, and pre-push `expectations`.
   - Wasted: running `pre-push` twice for the same two failures that are already red on `develop`, and one `tail --pid` wait that returned at once.
4. **One change:** builder.md should say to put "a later change by another way" and "a pointer taken after the move" in the probe matrix of any new refusal, so a double report or a false refusal shows before the first build.
5. **What the issue lacked or got wrong:**
   - `wrong I5`: the probe's expected output (`7`, `7`) contradicts To build item 2 and ADR-pointers-v1 D4, because `p.read()` comes after the inserted move.
   - `wrong I7`: "view_changes.nika learns where the put lands" is an unmarked cause, and it is false. The put is decided in `buffers.nika`, which runs after `view_changes`.
   - `knowledge: Self-hosting, views and tether | buffers.nika's BufferPlan.refusals are reported by the checker (contracts/tether.rs refusals_of), so a refusal that needs to know where a put lands belongs there.`
6. **Traps the next builder will meet:**
   - `Fact: Self-hosting, views and tether | A returned view's escape can be filed straight into plan.escapes (the untethered_returns path) and not into walk.escapes, so read Source::Buffer entries from plan.escapes.`
   - `Fact: Self-hosting, views and tether | The late put lands right after the statement of the buffer's own block that holds its last change (BufferWalk.mutated), and it is a move: ADR-pointers-v1 D4 ends a pointer into it there.`
   - `Fact: Tests and the gate | let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it fail on develop c2ddcb876 (2026-12-20), so pre-push expectations is red for everyone until they are fixed.`
7. **Work area:**
   - `Fact: Self-hosting, views and tether | Pointer tracking for keeps is in buffers.nika (note_pointer_let, note_pointer_uses, pointers_past_puts); NK2306 for other moves and changes is in view_changes.nika (vc_refuse_pointer, vc_refuse_ended), as of 09845a42, 2026-12-20.`
