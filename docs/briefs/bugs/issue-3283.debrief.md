1. **Most time:** the build cycle, which took one background wait of about 10 minutes. Reading `keeps.nika` was next: about 6 reads to work out how `walk.aliases`, `reached_of` and `declared_views` fit together.
2. **Looked up:** how `let t: Vec[ref String] = [s]` escapes being kept (`keeps_lent_into_declared` plus `declared_views`). I also had to find that `reached_of` has no `ListLit` case, so a returned literal list never keeps the parameter. The brief could have named `keep_method_arguments` as the place where std `push` keeps its argument.
3. **Checks run:** the issue probe; a matrix of 9 shapes on `$NIKAIA_OLD` and again on the new build; one negative probe; the new test in both settings and once on the old binary; program tests matching `views` (117) and `keep` (202); the `it` tests `text_tiers::` (56); the fixpoint check; pre-push. Wasted: one placeholder `sleep 1` call. The `keep` filter overlapped heavily with `views`.
4. **One change:** for a keep-inference issue, tell the builder to read a lowered probe's `nikaia.contracts` first (the `keeps = [...]` line). Doing that settled the hypothesis in one call.
5. **The issue:**
   - `knowledge: Checker and views | a std method's argument is kept by keep_method_arguments (keeps.nika) unless a rule exempts it; the contract's keeps line in a lowered probe's nikaia.contracts shows it.`
   - Otherwise the issue was complete: it had the probe, the expected output, the ADRs, and a suspected cause that turned out correct.
6. **Traps:**
   - Fact: Checker and views | `keeps_lent_into_declared` lends a parameter only when it is put into a list literal of a non-`mut` `let`, and a std `push` into a local list of views was kept until #3283 (KeepsWalk.view_lists).
   - Fact: Checker and views | `reached_of` has no `ListLit` case, so a list built from a lent parameter and then returned does not keep that parameter; it is handed back as a view (ADR-views-v4 D12).
7. **Topic section:** Fact: none.
