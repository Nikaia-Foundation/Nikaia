1. **Most turns and time.** Instrumenting the lowered `bounds_rules.rs` by hand took the most: three debug builds, two of them failed on Rust's `String` versus Nikaia's `Text`. Each `sv_simplex` check takes about 50 s, and the context ran out once in the middle.
2. **What I looked up.** I had to find how the rules settle works (`rules_holding_why`, batching and the index/inner rules handed to every batch), the memo's key, freshness and reads checks (`rules_check_once`, `rules_reads_kept`), and the `BoundsReturns` fields. A short map of these in the issue would have saved about 15 turns.
3. **Checks.** Useful: the per-walk miss and hit counts, the reasons for each miss, the per-field diff of the changed reads, and the check whether a re-walk gave the same failed set. Wasted: the two failed builds. I did not use callgrind: my figures are wall-clock times from `Instant` taken inside the compiler, which goes against `docs/measuring.md`. They only rank the causes; a fix would still need a callgrind measurement.
4. **One change.** Add a facts line or a script that turns on an env-gated trace of the rules memo (reason for each miss, time per walk). Every memo issue in the solver lane rebuilds this trace by hand.
5. **What the issue lacked.**
   - `wrong I7`: the premise of 132 held rules is stale. Round 0 has 1342 candidates in 11 batches, and later rounds cost only about 4.7 s of 41.9 s (5bbe64e01, 2026-12-15).
   - `broke I5`: it gives no figure of the cost split (misses by reason).
   - `knowledge: Lowering | lowered Rust aliases String to Text, so hand-written debug code needs std::string::String and std::format!`.
6. `Fact: Lowering | In a lowered .rs file `String` and `format!` mean Nikaia's `Text`; debug code added by hand must write `std::string::String` and `std::format!`.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | The rules memo lives in bounds_rules.nika: rules_holding_why (batches of most_held()/2, index/inner rules given to each batch), rules_check_once (key, fresh, reads checks), rules_checked_keep (drops stale entries).`
   - `Fact: Ledger and bounds proofs | Measure with `cd packages/logic; nikaia check src/sv_simplex.nika`: 51 s wall, 2880 rule-check walks miss and 10983 hit, SvSimplex settled 15 times (5bbe64e01, 2026-12-15).`
   - `Fact: Ledger and bounds proofs | SvSimplex misses: reads changed 20.25 s (887 of 1003 re-walks gave the same failed set, 16.0 s), key first seen 16.55 s, dropped stale 4.48 s, derived changed 1.1 s (5bbe64e01, 2026-12-15).`
