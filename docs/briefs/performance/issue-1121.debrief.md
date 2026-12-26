1. **What cost the most:** finding out whether this was a decision or a build. That took about 6 turns: the `keep` probe, then grepping the ADRs, then reading ADR-277 D8/D11/D17. Nothing ran long.
2. **What I looked up that the brief could have handed me:**
   - the ADR that decides run or kept for a code parameter (ADR-277 D8/D11/D17);
   - where the `Kept` lowering lives: `emit_core_types.nika` `emit_code_part` on the type side, `emit_expr.nika:696` and `emit_core_flow.nika:440` on the argument side;
   - that `git log --grep='Fixes #1120'` finds nothing, even though the fix for #1120 has landed.
3. **Checks:** the binary-vs-HEAD check, the issue's probe, the `keep` probe and the disk figures. None was wasted. I did no build or test run, which fits a blocked run.
4. **One change that would save the most:** before filing, the issue writer runs a probe that tries to break the claimed property, here "a lambda of this type keeps its inner function". That shows a kind-2 gap before any builder starts.
5. **What the issue lacked:**
   - `broke I6`: "only run (not stored)" is a language decision with no ADR behind it, so the issue should have been labelled `decision`, not `ready`.
   - `knowledge: Probes | a function type's code parameter has no run-or-kept rule (ADR-277 D8 and D17 cover a body and a trait method), and a lambda of that type may keep it today`.
   - `rules-gap`: the dependency on #1120 is written as "Probe (after #1120 is fixed)", which none of the dependency phrasings matches.
6. **Traps for the next builder:**
   - `Fact: Core | A fix can land without a "Fixes #N" commit (the fix for #1120 has none), so to see whether a dependency is in, run its probe rather than relying on git log.`
   - `Fact: Probes | Before building a lowering an issue calls "only run", probe a lambda that keeps the value (stores it in a struct field); if it compiles, the type cannot promise "run" and the issue needs a decision.`
