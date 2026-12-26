1. **Most turns.** Two things cost the most:
   - Finding out why `fresh` never kept the map index rule. The `typed` (std_receivers) check never matches a map, because maps are not recorded.
   - The TermArena length rule that broke once map fields joined `fields`. Each round of these cost a 10-minute re-proving `lower-std`.
2. **Looked up that the brief could have handed me:** how a rule's shapes are collected, i.e. the `rules_candidates`, `rules_at_call` and `rules_shape` call path in bounds_rules.nika. I also had to look up the reason text at bounds_reasons.nika:458, which shows the issue's own probe shape (`if known != null { return known ?? 0 }`) has an undecided `??` gap.
3. **Checks run:**
   - The probe matrix p3 to p7, which was useful.
   - Two lower-std cycles plus the fixpoint check.
   - The new test on HEAD and on the old binary 4a6537d0387e.
   - Five `--filter` runs with `--both-settings`, all green.
   - pre-push and clippy on nikaia-std.

   Wasted: the first cycle, built on the `typed` map check that could never fire.
4. **One change that would have saved the most:** builder.md should say that a change to a `bounds_*.nika` re-proves std, so the rule logic should first be tried with a standalone `check --bounds` on a probe before a lower-std cycle.
5. **What the issue lacked:**
   - `wrong I7`: the issue said sv_simplex 866-899 were map sites; they are D11 parameter sites ("a parameter whose callers do not prove a bound").
   - `broke I5`: the issue's probe passes only once a second, undecided gap is closed (no fact for a value taken out of an optional with `??` after a null guard), and the issue does not name that gap.
   - `knowledge: Ledger and bounds proofs | std_receivers records only whole numbers, Bytes and Mask, so a map receiver cannot be recognized through typed.`
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | Adding non-list fields to rules_candidates' fields feeds them into rules_length_may's first-by-name scan, which can steal a list's length rule (TermArena var_names/var_nodes, 2026-12-07); keep such fields out of that scan.`
   - `Fact: Ledger and bounds proofs | A 2-argument insert puts its second argument in a map and in a Vec alike, so checking args[1] through rules_position is sound without knowing the receiver's type.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | Map-field index rules live in bounds_rules.nika: rules_candidates, rules_at_call, rules_keeps_map and rules_read_base; the test is tests/compiler/tests/a_map_field_of_positions_bounds_its_values_by_a_list_field (2026-12-07, 9b837f83).`
   - `Fact: Ledger and bounds proofs | After this change, sv_simplex proves 3 more sites, rb_has and rb_val around lowered line 1019 (2026-12-07, 9b837f83); the null-guard shape of form_var 688-691 stays checked.`
