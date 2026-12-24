1. **Cost:** three build cycles (the first over 20 minutes beside another lane's test run, the others about 11 and 5) and two pre-push runs with `expectations` (one passed the 600 s foreground limit). The second and third cycles were for the lambda defect, not the issue's own.
2. **Looked up:** how the checker says which binding a name reads (`CheckFacts::declared`, `bound_at`), its precedent `emit_stmt_a_kept_name`, the 13 callers of the by-name lookup, and that the shorthand gap is already #4940.
3. **Checks:** the probe matrix on the old and new binaries, `lower-std` fixpoint, clippy, filtered tests, `--both-settings`, `test --known`, pre-push. Wasted: several probes of mine were invalid Nikaia (`self` after a parameter, `len()` on text, `Seq` as a written type). `lent_`, `index` and `drain` ran only on the first fix's build, not the last.
4. **One change:** builder.md should say to probe a by-name emitter defect in a lambda, a kept lambda and a lazy step before the first build; I found the lambda shape while the first cycle ran, and the lazy-step cause only after the second.
5. **Issue lacked:**
   - `broke I7`: it named only the assignment; reads, `+=`, arguments, `for`, pattern and lambda bindings failed by the same cause.
   - `knowledge: Lowering and lower-std | The emitter learns which binding a name reads from facts.declared (node to Binding(id)), never from the name alone.`
6. **Traps:**
   - Fact: Lowering and lower-std | Inside a lambda `EmitScope.function` is empty, so an emitter question asked by function and name silently answers no there.
   - Fact: Lowering and lower-std | A struct literal's shorthand field has no node, so facts keyed by `node_key` miss it; use `field_key` (#4940).
   - Fact: Probes | A `mut` parameter defect is probed in a plain lambda, a pausing one, a kept one and a lazy `map` step, since each is lowered by its own path.
   - Fact: Core | Run `pre-push.nika` in the background when compiler sources are staged: its `expectations` step (1105 tests on 2026-12-24, run of issue-4971) can pass the 600 s foreground limit.
7. Fact: none
