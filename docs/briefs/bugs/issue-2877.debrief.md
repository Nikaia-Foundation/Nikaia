1. **Most time:** the two build cycles and the clippy round. The second cycle came only because clippy found `a_failing_cleanup_undeclared` dead after my change; a grep for its callers before the first cycle would have saved it. Turns went to tracing the pending-cleanup machinery (`check_takes.nika`, `check_crossings.nika`, `check_function.nika`).
2. **Looked up:** ADR-297 D2–D4 (whether a returned value dies in the function, and the failure channel). I also read the emitter's `settle_lets` use to see whether dropping NK2605 would leave rustc a failing settle with no channel. Neither the brief nor the issue named the ADR sections beyond "D2" or the emitter side.
3. **Checks:** the issue's probe; neighbour shapes on new vs old binary (branch return, close, list hand-on, holders); the new test both settings plus fails-before on `$NIKAIA_OLD`; the 34 cleanup/NK2202/NK2605 programs; the fixpoint; clippy; pre-push. Wasted: my cleanup-test loop ran each test twice (once to count, once to list failures). The first "left to die" test drew NK1334 because the parameter was never really kept.
4. **One change:** builder.md could say: "when a change drops the last caller of a `.nika` function, delete it before the first cycle: clippy's dead-code lint on the lowered file costs a whole extra cycle."
5. **The issue:**
   - `wrong I7`: it said `a_pausing_cleanup_returned` drops a held `a_failing_cleanup_held`. It dropped only held NK2202s (`handed_on`), so the `let` twin was refused too.
   - `broke I7`: the traced cause was not run in its other forms (`let r; r`, `return r`, close by hand).
   - `knowledge: Probes | scripts/probe.nika --file refuses a path outside the working directory, so a scratchpad file must be run with nikaia run from the scratchpad.`
6. Traps for the next builder:
   - `Fact: Core | scripts/probe.nika --file takes only a path below the working directory; run a scratchpad probe with target/fast/nikaia run from the scratchpad instead.`
   - `Fact: Probes | A keep parameter that is neither returned nor stored draws NK1334 and is left out of check_function_keeps, so a probe of a kept parameter's cleanup must return or store it.`
   - `Fact: Lowering and lower-std | A .nika helper left with no caller passes lower-std and the build but fails clippy (dead code in the lowered file); grep its callers before the cycle.`
7. Facts for the cleanup-checking area:
   - `Fact: Cleanups (ADR-297) | Waiting cleanup refusals live in check_takes.nika (cleanups_pending, a_failing_cleanup_held, a_pausing_cleanup_held, a_held_cleanup_returned, closed_by_hand, failing_cleanups_settled/said); they are raised from check_crossings.nika and check_pauses.nika, and the emitter reads facts.settle_lets (emit_stmt.nika, emit_below.nika); as of 5798f8e37, 2026-12-01.`
