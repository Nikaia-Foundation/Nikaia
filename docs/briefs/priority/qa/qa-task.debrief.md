1. **Cost:** tracing the NK2302 refusal to the merge with `develop`'s #4968 took most turns; the two build cycles (5 and 6 min) took most time.
2. **Lookups:** that `rsrc_passes_whole` in `views.nika` decides whether a kept text parameter stays movable or is refused, and which unpushed merge brought #4968.
3. **Checks:** I ran the filtered program tests at both settings, the `it` view and keeps modules, `unproved --check`, clippy and pre-push. The `it` run was repeated twice only because my `grep` hid the summary. I skipped `nikaia fmt` on `views.nika`.
4. **Brief change:** `qa-input.txt` should name, per red step, the `develop` commits merged since the test or ledger was last green.
5. **Issue:** `knowledge: Core | target/bins/<sha>/nikaia holds earlier lane binaries, so running a red test on each bisects a merge break without a build.`
6. `Fact: Probes | A failed nikaia lower leaves the previous a.rs and nikaia.contracts in place, so lower each binary's probe into its own fresh directory.`
6. `Fact: Lowering | A new way of keeping a parameter in keeps.nika needs the matching form in rsrc_passes_whole (views.nika), or a text moved into either text is refused NK2302.`
6. `Fact: Every run | Filter cargo test summaries with '^test result:' because '^test result' also matches every result_source:: line.`
7. `Fact: none`
