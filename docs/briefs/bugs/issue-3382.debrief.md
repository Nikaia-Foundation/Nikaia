1. **Most cost:** the rebuild cycle (lower-std, build, lower-std) took the most wall time. In turns, I spent about 5 tracing from the emitter's `settle_after` back to the checker's swallowed set.
2. **Looked up:** where `settle_fns` is filled (`check_arm_leaves.nika`, `a_settle_in_this_function`). Also how `flow.swallowed` marks a call as caught (`check_core_call_on_reached`). And the `scripts/probe.nika --file` rule that the file must lie under the working directory.
3. **Checks run:** the issue's probe, plus neighbours: a helper fn with `catch`, a task without `catch`, a caught block. Also the new test on `$NIKAIA_OLD`, one cycle, the filters `settle`, `cleanup` and `catch`, and pre-push. Wasted: the first `probe.nika --file` call (refused for a scratchpad path), the `t.nika` probe (NK2110, a task with nothing beside it) and one stray `sleep`.
4. **Change:** in builder.md, say that `probe.nika --file` needs a path under the checkout, and that otherwise you run `nikaia run F.nika` from the scratchpad.
5. **What the issue lacked:**
   - `wrong I7`: it suspected the emitter's error type for a task closure. The real cause is the checker filing the function's settle call as swallowed by the `catch`, task or not.
   - `rules-gap`: the Found named no smaller shape. A caught block without a task fails the same way, and that would have narrowed the search at once.
6. Traps for the next builder:
   - `Fact: Probes | scripts/probe.nika --file refuses a path outside the working directory; run a scratchpad probe with target/fast/nikaia run F.nika from inside the scratchpad instead.`
   - `Fact: Lowering and lower-std | A call filed through check_core_call_on_reached while state.flow.swallowed is set counts as caught for the function's error type, so a call made at the function's end (the settle point) must clear swallowed first, as check_core_call_on_joined and check_crossings_settle do.`
7. `Fact: none`
