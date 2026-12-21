1. **What cost the most.** About 15 turns went on old/new comparisons that contradicted each other. `check --bounds` takes kept walks from `~/.cache/nikaia/walks`, and that cache key leaves out the compiler. Two env-gated instrumented builds of `lowered/bounds_rules.rs` cost most of the time, but they found the cause.
2. **What I looked up.** ADR-369 D4 and its amendments; that `floor` rules come from `rules_candidates`; `BoundsBeside` (`changed`, `frames`, `#self`); `WALK_VERSION` and its x.y rule (ADR-prover-loops-v1 D19); how cross-file tests are written (`fs::scratch` plus `process::run`).
3. **Checks.** Useful: `--bounds-trace`, `--asserts`, the two-file scratch packages, and the instrumented `eprintln!` builds. Then `--filter rule` / `another_file` / `beside`, clippy, pre-push and the commit dry run. Wasted: every untraced `check --bounds` comparison run without `NIKAIA_FRESH_WALKS=1`, and the first `two` package result I could not reproduce.
4. **One change.** The Probes facts should say: compare binaries on bounds only with `NIKAIA_FRESH_WALKS=1`, and test a field-rule probe with `pub` methods. A private method with one caller is proved by derived preconditions alone.
5. **What the issue lacked.**
   - `wrong I7`: the suspected `continue`/`break`, early-`return` and `fl` paths were not the cause. The causes were `SvSat`'s methods in other files and the constructor.
   - `broke I5`: the small shape passes only because `main` is its one caller, so it does not show the defect.
   - `knowledge: Ledger and bounds proofs | --asserts shows "not looked for <Type>" when a type's rules are dropped whole, and is the first check for a field index left checked.`
6. **Traps for the next builder.**
   - `Fact: Probes | check --bounds reuses walks from ~/.cache/nikaia/walks, keyed without the compiler, so compare binaries with NIKAIA_FRESH_WALKS=1.`
   - `Fact: Ledger and bounds proofs | a private method called from one place is proved by its callers' derived preconditions, so a field-rule probe needs pub methods (ADR-prover-found-facts-v1 D14).`
   - `Fact: Ledger and bounds proofs | a prover change that proves more raises WALK_VERSION's y in bounds_proven.nika, and pre-push walk-version checks that.`
7. **For the next builder in this area.**
   - `Fact: Ledger and bounds proofs | the candidate pass is rules_candidates in bounds_rules.nika; a field written in another file is in BoundsBeside.changed and dropped as lost (#1755); frames come from beside_methods in bounds_frame.nika.`
   - `Fact: Ledger and bounds proofs | NIKAIA_FRESH_WALKS=1 nikaia check --bounds --search-unproved src/sv_sat.nika in a packages/logic copy took 3m12s (2026-12-21, on be709b2a3's parent plus the change) and gave sv_sat 149 indexes, 63 proved; 143 operations, 76 proved.`

Also: the driver says the new test file changed on disk after my commit. Another agent may have edited it; I did not touch it.
