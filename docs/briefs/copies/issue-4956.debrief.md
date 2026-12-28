1. **Cost:** The checks after the code was finished took the most time. A full `pre-push.nika` was killed at the 10-minute background default and had to run again. Then `walk-version` and `derived` turned red, which meant another rebuild and four ledger builds. Reviewing the roughly 226 changed paths two earlier runs had left uncommitted, and sorting the 120 unnamed sites, came next.
2. **Looked up:** `WALK_VERSION`'s x/y rule (ADR-prover-loops-v1 D19), which packages keep their own `nikaia.derived`, and ADR-views-v5 D5, D9 and D11. The brief also did not say that the tree already held two earlier runs' work.
3. **Checks:** `lower-std` to its fixpoint, clippy, fmt, the touched test filters with `--both-settings`, package tests, `it units::` and pre-push. The killed pre-push run was wasted. The touched tests ran before the last edit (`WALK_VERSION` 59.2 and the ledgers) and were not repeated; only the guards were.
4. **One change:** `builder.md` should say: after a change to a walk file or a package's `.nika`, raise `WALK_VERSION` and rebuild the ledgers first, then run pre-push once with `timeout: 3600000`.
5. **Issue lacked:**
   - `wrong I8a`: 110 of the listed sites copy a call's result or a bracketed `??`, not a field; my copy of the list holds 162 sites, not 163.
   - `knowledge: Core | A walk file that only loses copies still needs WALK_VERSION's y raised.`
6. **Traps:**
   - `Fact: Core | Run a full pre-push.nika in the background with timeout 3600000: after a compiler change it takes over 20 minutes, and the 10-minute default kills it.`
   - `Fact: Core | A changed .nika in packages/logic also makes nikaia.derived stale in logic-sound, logic/competition and logic/rod; build each before pre-push.`
7. **Same area:**
   - `Fact: Needless copies (NK1350) | The rule is in check_takes.nika (place_clone_root decides what counts as a place), with check_flow.nika, check_walked.nika and view_changes.nika.`
   - `Fact: Needless copies (NK1350) | Measure with nikaia fix --dry-run --only NK1350 crates/nikaia-compiler/src.`
   - `Fact: Needless copies (NK1350) | Of 162 sites listed at #1412, 42 are gone and 120 left: 58 copy a call's result, 52 a bracketed ??, 10 are single cases (2026-12-26, f0c8457bd3).`
