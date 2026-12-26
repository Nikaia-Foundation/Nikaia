1. **Most cost:** the shared user walk cache. A minor WALK_VERSION raise keeps old kept walks, so my first fixed build still reported `checked` for the site. I spent several trace cycles (and eprintln edits in Rust, since reverted) before trying a fresh `NIKAIA_CACHE_DIR`. Second: a soundness slip that only the `it` test `fold_counters::a_method_also_called_outside_the_fold_keeps_its_checks` caught. My first cut keyed only by the accumulator's struct, but the walk also follows into other structs' methods (`Stats` inside `Summary`). Then two extra lower-std cycles went on NK1350 warnings I had added.
2. **Looked up:** how `FbWalk`, `FbMerge` and `FbUses` record sites and touches; that a fold owner id is `-2 - at`; walk-cache rule D19 (major vs minor version); that `.bounds` blessing needs a placeholder file first.
3. **Checks:**
   - Useful: probes va–vf on both binaries with a fresh cache; the two new tests on `$NIKAIA_OLD` (they failed there, as they should); `it` `fold_counters::`, `parallel_folds::`, `fold_lambdas::`; tests/compiler filters `fold` and `counter`; pre-push.
   - Wasted: the probe runs against the shared cache, and the Rust traces.
4. **Change to the brief or builder.md:** "A prover probe after a WALK_VERSION minor raise needs `NIKAIA_CACHE_DIR=<fresh dir>`; the shared cache keeps the stale result."
5. **What the issue lacked:**
   - `rules-gap`: it did not name the existing `it` test that guards against the opposite error (a method also called outside the fold keeps its checks).
   - `knowledge: Ledger and bounds proofs | the fold walks key k and sites by field name and follow the step into methods of nested structs, so the alone check must cover every struct those walks grow the field on.`
6. Facts:
   - `Fact: Ledger and bounds proofs | after a WALK_VERSION minor raise, check --bounds still reads old kept walks from the user cache (D19), so probe with a fresh NIKAIA_CACHE_DIR.`
   - `Fact: Core | pre-push's warnings census counts NK1350 per file, so a `.clone()` you add that only lends turns it red; drop the clone when the callee does not keep the value.`
7. Facts for the work area:
   - `Fact: Ledger and bounds proofs | fold counters: crates/nikaia-compiler/src/fold_bound.nika (FbUses touches keyed Type::field, fb_fold_counters' alone check uses touching_any); guard tests are it fold_counters:: and tests/compiler --filter fold or counter (20 and 45 pass, 2026-12-21, commit 6e95b0f6).`
   - `Fact: Ledger and bounds proofs | WALK_VERSION is 10.8 since 6e95b0f6 (2026-12-21).`
