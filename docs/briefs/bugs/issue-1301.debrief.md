1. **Most cost:** working out that there was nothing to fix. The probe gave NK1102, not the rustc error the issue shows, so I had to find the commit that changed it (the fix for #1997) and the ADR that makes the refusal intended (ADR-views-v4 D5). That took about 6 turns.
2. **Looked up:** ADR-views-v4 D5 (`let n = config.name` binds a view); the commit "A let over a field or element of a local is a view for every type that moves"; that `sv_sx_lemma` is in `packages/logic/src/sv_simplex.nika`, not under `crates/nikaia-std/src/solver/` as the issue says; and that its workaround was already removed (commit e180d4511, found with `git log -S`).
3. **Checks run:** the probe, three shape variants, `--bless-stderr`, `--both-settings` on the two tests, pre-push, and the commit dry run. None was wasted. I built nothing and skipped the solver tests.
4. **One change:** the driver should run the issue's probe on HEAD before sending the brief, and paste the output in if it differs from the one in the issue. "The rustc error is now NK1102" would have saved the search.
5. **What the issue lacked:**
   - `wrong I7`: it says the probe fails in rustc; on develop, check refuses it with NK1102.
   - `wrong I7`: "Done when: prints 1" goes against ADR-views-v4 D5, which makes the binding a view on purpose.
   - `wrong I7`: it points at a workaround in `crates/nikaia-std/src/solver/sv_simplex.nika`; that is the wrong path, and the workaround was already gone.
   - `rules-gap`: no rule asks an issue to cite the ADR that governs the behaviour it wants (here, whether `let` over a field binds a view or takes the value).
6. **Traps:**
   - `Fact: Checker and views | A let over a field or element of a local is a view for every type (ADR-views-v4 D5, the fix for #1997), so handing it to a keep parameter is NK1102 by design, while handing the field expression itself moves it.`
   - `Fact: Core | An older issue's rustc-error probe may already draw an NK code on HEAD; run it first and look up the commit that changed it with git log -S on the message before planning a fix.`
