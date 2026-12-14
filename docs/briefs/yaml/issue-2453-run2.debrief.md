1. **Most cost:** the two compiler cycles after the prover change. Each `lower-std` re-proves std, and a `_ =>` catch-all arm (Nikaia writes `else =>`) made me run a second one. After that, the full `bench.nika` run (about 25 min) and its wait.
2. **Looked up:**
   - `@inline` and ADR-370.
   - That `--bounds-trace LINE` needs `--bounds` as well.
   - How `.bounds` expectations are written: `--bless` does not create them.
   - `bench.nika`'s build table, to make my own before/after `events.off`.
3. **Checks:**
   - Useful: the bounds probes on the reduced shapes (a–e), the trace, the 164-file `.bounds` comparison old vs new, callgrind before/after (it caught the inlining regression), cmp of outputs, the package tests, pre-push.
   - Wasted: the first cycle (the match syntax slip), and a few polling waits on background tasks.
4. **Change that saves the most:** the brief should say that a prover dependency's fix is checked on the consumer's exact code (`check --bounds packages/yaml/src/main.nika` after the edit), not on the dependency's reduced probe. #2455's probe passed while `fold` still failed.
5. **What the issue lacked:**
   - `wrong I7`: from_utf8 under fold and block was not 5 % of large; fold returns `raw.clone()` there.
   - `broke I7`: the Done when did not name the yaml bounds test (no index stays checked) as a constraint.
   - `knowledge: Measuring | when a helper gains a second caller, rustc can stop inlining it and the first caller gets slower; count before and after, and mark it `@inline(always)` (ADR-370).`
6. **Traps:**
   - `Fact: Core | A catch-all `match` arm in Nikaia is `else =>`, not `_ =>`; the first lower-std refuses `_` and costs a cycle.`
   - `Fact: Probes | `nikaia check --bounds-trace LINE F` prints nothing unless `--bounds` is given too.`
   - `Fact: Probes | `nikaia test --bless` does not create a missing `.bounds` file; write it from `check --bounds` output, without the ` - written without their check` suffix.`
   - `Fact: Probes | A prover fix proved on a reduced probe can still miss the real code (`let start = i; let mut j = start` vs `let mut j = i`); run `check --bounds` on the consumer file itself.`
