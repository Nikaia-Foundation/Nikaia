1. **Most turns:** finding the cause. The issue pointed at the checker, but `keeps.nika`, `hb_fn` and `hb_roots` were all dead ends. About 8 probe variants narrowed it to the static-argument shape. The build cycle (about 10 minutes) and the touched tests took the most wall time.
2. **Looked up:** ADR-views-v5 D2, D9 and D12, and ADR-text-representation-v2 D29. I also had to find that the lend decision is `lent_parameters` in `text_tiers.nika`, and that `check --tethers` shows the tier decision per position. The brief could have named `--tethers` as the first diagnostic.
3. **Checks run:** the probes on `$NIKAIA_OLD`, one cycle plus the fixpoint build, `it` `text_tiers::` and `views_handed_back::`, four filtered `tests/compiler` runs, `--known`, clippy, fmt and pre-push. Wasted: reading the ledger `keeps` of the literal-only probes. Those keeps were real but irrelevant, because the tiers later make them views.
4. **Change:** in builder-facts *Checker and views*, say that an NK2105 "which keeps it" on a `String` parameter comes from the text-tier pass first: `check --tethers` shows the parameter's tier.
5. **What the issue lacked:**
   - `wrong I7`: the suspected `check_takes.nika` `hands_over_path_of` was not the cause. The keep came from `lent_parameters` in `text_tiers.nika`.
   - `broke I5`: the probe did not say which argument shape is needed (one argument given only literals). The two-owned-arguments shape passes.
6. Traps for the next builder:
   - Fact: Checker and views | A `String` parameter whose callers give only literals is tiered `&'static str`, never lent, and before #3717 it unlent every parameter returned beside it, so probe the literal-argument and owned-argument callers separately.
   - Fact: Probes | `nikaia check --tethers F.nika` prints each text position's tier and why, which separates a tier cause from a checker cause in one call.
7. Fact: none
