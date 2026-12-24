1. **Most turns:** finding the cause. It was in the checker's lending rule (`a_coalesce_that_may_lend`), not in the lowering the issue suspected. My first, broader fix lent every `??` left side beside a jump. That cost a whole cycle: the fixpoint build failed with E0308 (`&&T`) on locals bound from `std` map reads, which are already `Option<&T>`.
2. **Looked up:** ADR-279 D5, D7 and D10 (when a `??` lends or takes). Also how arm bindings become `ref` (`parts_lent` → `lent_bindings` → `emit_match_bound`) and where `arm_bound` is set (`check_core_flow_frame`).
3. **Checks run:**
   - Useful: the issue probe and its variants on the old binary, the new test on the old binary (fails before), the lower-std cycle with fixpoint, `--filter coalesce` (38 passed), clippy, fmt, pre-push.
   - Wasted: the first broad-fix cycle, and the first probe without `.drain()` (NK1102). `probe.nika` refused my scratchpad path.
4. **One change:** builder.md should say that a fix which widens lending must expect locals already holding `Option<&T>` (from `std` map reads) to become `&&T`. It should also say to narrow the fix by binding kind before the first cycle.
5. **What the issue lacked:**
   - `wrong I7`: the suspected lowering of the match binding was not the cause. The cause was the checker rule check_boundary.nika `a_coalesce_that_may_lend`, which leaves out the jump fallback that ADR-279 D7 allows.
   - `broke I7`: the issue named no check that would settle its suspected cause.
   - `knowledge: Lowering | an arm part is bound with ref only when state.parts_lent, which skips parts in self.handed, puts it in facts.lent_bindings.`
6. Facts:
   - `Fact: Lowering | Lending a ?? left side that came from a std map read (already Option<&T>) lowers to .as_ref() and gives &&T (E0308), so a lending change must exclude locals that already hold a view.`
   - `Fact: Core | scripts/probe.nika refuses a snippet file outside the working directory, so probes kept in the scratchpad run with nikaia run from the scratchpad directory.`
   - `Fact: Lowering | A match arm part taken by let, followed by a use of the matched value, still passes the checker and reaches rustc as NK1343 (reported as Found by #3065, 2026-12-06).`
7. `Fact: none` (no topic section named; this was checker lending work, files check_boundary.nika, check_core_ops.nika and check_compare.nika `parts_lent`).
