1. **Most cost:** measuring. I edited the lowered `bounds_rules.rs` and `bounds_walk.rs` twice by hand to add timers. That took two builds, a type error between `Text` and `String` in lowered code, and two cold `check --bounds` runs of about 4 minutes each. Reading the 7k-line `bounds_rules.nika` and the 19.7k-line `bounds_walk.nika` to find where rounds start and where companion rules enter also cost a lot.
2. **Looked up:** the round structure (FA, FC, R0, RK, RC and the proven searches) and where `rules_held_clear` runs. I also looked up the batches with their index/inner companions (#3259), the `rule_failed` feedback inside one walk, and the cache key in `rules_check_once`. The brief could have given these as line ranges.
3. **Checks:** both instrumented runs were needed; the second (time per round) is what found round 0's share. I could have answered from the code, without a build, whether the companions can go unchecked (they cannot, line 5125). I ran no tests because nothing was committed.
4. **Change that would have saved most:** a builder.md recipe for timing a phase without a build. Either the compiler gets an env-var timer per phase and per round of the rule search, or the bounds topic section holds a split already measured.
5. **What the issue lacked:**
   - `wrong I7`: item 2a assumes a carried held set is exact, but the held sets do not only shrink (R0 98, RK0 59, RC0 98).
   - `broke I5`: the issue gives no per-phase or per-round split to aim at, and no probe of the walk count in round 0.
   - `rules-gap`: an issue whose expected size is more than one run should be split before it reaches a builder (here items 1–3).
   - `knowledge: Lowering | in a lowered file, String is Nikaia's Text; temporary Rust there needs std::string::String.`
6. Fact lines:
   - `Fact: Lowering | timing code hand-edited into a lowered .rs needs std::string::String (String there is Text); save a copy and restore the file by name afterwards.`
   - `Fact: Ledger and bounds proofs | a rule that fails stops being assumed later in the same walk (rules_ordered, bounds_rules.nika:5125), so the companion rules of a batch cannot go unchecked without changing results.`
7. Bounds topic lines:
   - `Fact: Ledger and bounds proofs | measured on packages/logic with NIKAIA_NO_CACHE=1 check --bounds src/sv_simplex.nika: 169 rule searches in 3m57s, SvSimplex RC 37.9 s, FA 34.9 s, R0 14.6 s, RK 8.7 s (2026-12-19, develop HEAD, issue-4041 run 5).`
   - `Fact: Ledger and bounds proofs | each rule search starts from 981 candidates and round 0 is about 80 % of it; a round-0 walk is given up to 632 rules, 24 of its own plus about 608 index/inner companions (2026-12-19, issue-4041 run 5).`
   - `Fact: Ledger and bounds proofs | key places: rules_holding_why bounds_rules.nika:3312, rules_check :3960, bounds_fields bounds_walk.nika:1002, bounds_returns :17521, bp_pre_walks bounds_proven.nika:~1180.`
