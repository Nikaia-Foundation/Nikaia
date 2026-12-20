1. **What cost the most:** the program's own methods. I didn't know that `method_callees` holds `T::m` for them, or that a method's ledger signature lists `self` among its parameters. Finding that took three build cycles of about 3–5 minutes each, two of them with temporary `eprintln` traces. Finding out that #714's commit (709e892e5, made the same day) had already built half of the issue also cost turns.
2. **What I looked up:** ADR-369 D2; the checker's `field_owners`, `method_callees` and `mut_args`; `prover_mut_params`; `Seek::ElementsChanged` / `elements_stay`; and how methods appear in `Item::Impl`. A pointer to 709e892e5 and to `prover_rule_changed_lists` would have replaced most of the reading.
3. **Checks run:** probes p1–p6 and q1; the program tests filtered by `dependency`, `rule` and `mut_param`; `cargo test it type_rules::`; clippy; `cargo fmt`; pre-push; the `lower-std` fixpoint; and the fails-before run on `$NIKAIA_OLD`. Wasted: the build that only tried name-based method lookup, and the cycle where an inline `.collect()` in a trace drew NK1245.
4. **Change that would save the most:** when the driver writes a brief, it should list the commits since the issue was filed that touch the issue's files (`git log --since=<filed> -- <files>`), not only the ones whose message names `#N`.
5. **What the issue lacked:**
   - `broke I4a`: To build items 1 and 4 were already built by 709e892e5 when the run began.
   - `broke I8`: "refused when shown false, passes when proved" cannot hold for a field handed to a `mut` parameter, since the callee's value is unknown.
   - `knowledge: Probes | a 'mut x: i64' parameter, a 'mut self' and a 'let mut' struct's field paths are no prover names, while a 'let mut' whole number is`.
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | method_callees holds T::m for the program's own methods too, and that entry's ledger signature lists self first, so argument positions shift by one.`
   - `Fact: Core | a temporary trace in a .nika compiler file cannot use an untyped .map().collect() inside an f-string (NK1245); build the list in a loop first.`
   - `Fact: Ledger and bounds proofs | a change to which names the prover reads reshuffles crates/nikaia-std/src/compiler/nikaia.proofs, which is then committed with the lowered files.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | dependency-type rules in the consumer are prover_rule_kept, prover_rule_changed_lists/_field/_args (prover_walk.nika) and the library's open filter tr_declared_rules (type_rules.nika); 2026-12-06, 31d0f574.`
   - `Fact: Ledger and bounds proofs | the test a_dependency_types_rule_is_kept_by_its_consumer_and_a_fact_in_its_package prints 2 library reads by the rules at 31d0f574 (1 at 709e892e5), 2026-12-06.`
