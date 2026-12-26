1. **Most cost:** finding where to put the settle. Two failed attempts each cost a full cycle. In the first, the gate line shadowed `outer`, so the change did nothing. The second wrapped the whole group body in a closure, which drew rustc NK1343 "`__rest_N` does not live long enough". Only then did I settle at each `?` exit instead.
2. **Looked up:** the seven pause sites in `emit_core_calls.nika` and `emit_core_reads.nika` that write `emit_async_pause(walk)` before `?`. Also how the fix for #2981 (3da681b67) added `Waiting::settled` at joins only. The brief could have named that commit and those sites.
3. **Checks:**
   - Run: the issue's probe on develop, three cycles, the new test in both settings, the new test on the old binary (it fails there), the existing #2981 test, clippy, fmt, `nikaia-std --lib task::`, pre-push.
   - Wasted: the two failed cycles, and `task::` unit tests, of which there are none (0 tests ran).
4. **Change that would save most:** when a fix extends an earlier fix (here the one for #2981), the brief names that commit and the helper it added. Then the builder starts from the same pattern instead of rediscovering it.
5. **What the issue lacked:**
   - `knowledge: Lowering | Rest locals (`__rest_N`) in a gated group must outlive any settle, so a group-exit settle goes at each exit and never in a closure around the body.`
   - `rules-gap`: the issue did not say whether a synchronous throwing call's `?` counts as in scope. I left it as a `Found:`.
   - Otherwise complete. The suspected cause was right.
6. **Traps for the next builder:**
   - `Fact: Lowering | In the emitter, `emit_async_line(walk.async_gates)` is empty inside task bodies, so a main-line-only suffix built from it can be written at every pause site without its own check.`
   - `Fact: Lowering | A sync call's `?` site may sit inside a sync closure, so `.await` cannot be appended there without an "in async group body" marker on the walk.`
   - `Fact: Core | A `throw` written directly inside `async { }` is refused ("can't translate … yet"), so a probe throws from a called function instead.`
7. **Work area (async groups):**
   - `Fact: Async groups | Files: crates/nikaia-std/src/task/gate.rs (Waiting::settled, SettledOn), emit_core_args.nika (emit_async_pause, emit_async_settle), and the pause sites in emit_core_calls.nika and emit_core_reads.nika; tests an_early_failure_waits… and a_failing_main_line_call_waits… (2026-12-07, f775f00e).`
