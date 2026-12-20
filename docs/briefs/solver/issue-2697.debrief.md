1. **Most cost:** two builds of the instrumented compiler. One was lost to a type slip: `String` in the generated Rust is `Text`, not `std::string::String`. The `sv_strategy` run took 85 s. Everything else was quick.
2. **Looked up:** the trial walk state from #2918 and #3111 (`past_trial`, `past_skipped`, `trial_settled`), which the issue's *Today* does not name; that `logic::TermArena::text(id)` writes a term out as text; that the lowered `BoundsMark` derives `Debug`; and the fresh-name forms (`code#N`, `result#N`, `{length}#N`).
3. **Checks run:** loops3 through the probe; the counter on loops3, on a nested shape and on `sv_strategy`; a rebuild from HEAD. Nothing was wasted. Running the nested shape added no information once `sv_strategy` gave its figure.
4. **One change:** issues dated before a large refactor of the same function should carry an "is the cost still there?" step first. Builder.md could say: re-measure the issue's key figure on HEAD before building, when commits that name the function landed after the issue was measured.
5. **What the issue lacked:**
   - `wrong I7`: the 32 % repeats within a pass were true at 15c267871 but are at most 1.4 % at c5e937598, after the trial walks of #2918 and #3111.
   - `broke I3`: *Today* leaves out the `past_trial`, `past_skipped` and `trial_settled` state that a complete key needs.
   - `rules-gap`: no rule asks an issue whose figure is old to be re-measured, or its date checked against later commits to the same function, before it is set `ready`.
6. Fact: Prover | A counter in the generated `bounds_walk.rs` must name `std::string::String` explicitly, since `String` there means nikaia_std's `Text` and rustc refuses the mix (E0308).
   Fact: Prover | `logic::TermArena::text(id)` writes a term out as text, which gives a structural key for terms whose ids differ (the arena is not hash-consed).
7. Fact: Ledger and bounds proofs | At c5e937598 (2026-12-07), `nikaia check --bounds packages/logic/src/sv_strategy.nika` makes 3271 calls of `bounding_past_loop` in 872 passes, at most 47 of them (1.4 %) repeat within a pass, and it took 85 s wall with an instrumented fast build.
   Fact: Ledger and bounds proofs | At c5e937598 (2026-12-07), loops3 from #2697 runs 14 passes of 7 calls each, with no repeats within a pass and a near-zero memo upside.
