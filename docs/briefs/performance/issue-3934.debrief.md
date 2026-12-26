1. **Most time:** two build cycles. The first fix widened `keeps_held_by_a_literal` and passed its own probe, but `migrate_views3_a_copy_parameter_keeps_nothing` then failed. Reading ADR-views-v5 D2 showed that a struct handed back must keep what it holds. That needed a second change (the `held` map) and a second cycle.
2. **Looked up:** the #3930 fix commit (`keeps_uses_lending`, `literals_lend`); D2's wording "a struct or collection handed back"; how `hand_over`/`reached_of`/`keeps_viewed_of` treat `return`. The brief could have named the #3930 commit and D2 next to D5.
3. **Checks run:** the issue's probe and its neighbours (`return`, `push`, the text twin) on the old and new binaries; `--filter keep`, `struct_literal`, `migrate` in both settings; fails-before for both tests; pre-push. Wasted: the first `keep` run, since a probe of the returning shape before the first build would have caught the gap.
4. **One change:** builder.md: "a keep fix probes the four ways out (stays, returned, tail expression, pushed or stored) on the old binary before the first build."
5. **The issue:**
   - `broke I5`: it named D5 but not D2, which decides the returned case.
   - `rules-gap`: no rule asks a Found to say what the caller-reads-again variant should print. The issue left `h3` (NK2105) open, and it is still open.
6. **Traps:**
   - `Fact: Lowering and lower-std | keeps.nika's lending walk (literals_lend) keeps a struct's view-field parameters on return as D8's result source, so a field that holds the value whole needs KeepsWalk.held (keeps_held_of) to be kept where the struct is handed back (D2).`
   - `Fact: Core | nikaia test --bless does not create a missing .stderr: write an empty one first, then bless.`
7. **Same work area:**
   - `Fact: none` (no topic section named, no figures measured).
