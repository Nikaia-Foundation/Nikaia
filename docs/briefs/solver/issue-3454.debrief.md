1. **Most time:** the two re-proving `lower-std` cycles (about 8 minutes each). After those, building a test that fails on the old binary: my first two probe shapes did not show the order dependence. In the first, `put` read nothing that gave it claims; in the second, `put` read `marks[v]` itself, so it kept the rule without its derived precondition.
2. **Looked up:** the walk loop (`bounds_proven.nika`, the walk loop of `bounds_proven` and `bp_rules_again`) and the walk order (`derived_callers_first`). Also why the heap test's `up` derives nothing: its name is defined twice in the file, which is the D11 gate. A brief line naming `bp_rules_again` as the place where renoting was missing would have saved this.
3. **Checks:** the old/new diff over all `.bounds` tests (cheap, and it found all 7 changed tests), the work gate run over `ledgers --check`, and clippy. All were useful. Wasted: the trace probes on the heap test before I found the duplicate-name gate.
4. **One change:** a builder.md line: "to find which tests a prover change touches, diff `check --bounds` between `$NIKAIA_OLD` and the new binary on every `*.bounds` test; this takes minutes, a bless run per test takes much longer."
5. **The issue:**
   - `wrong I7`: the issue says `derived_note`'s intersection is what blocks the claim of `up`. In fact `bp_rules_again`'s re-walk never noted its answers at all.
   - `knowledge: Prover | the heap test's up gets no derived precondition because Heap and Loose both define up (D11's "defined more than once" gate), not because of the walk order.`
   - `rules-gap`: the issue's sv_sat example did not say that its argument is the inline element read `self.place[v]`. That is a second gap, and a `let` binding of the argument already proves it.
6. **Traps:**
   - `Fact: Prover | a derived-precondition change in bounds_derived.nika also lets recursive functions derive (a call in their own body is answered by a walk of the body), so .bounds tests with recursion change.`
   - `Fact: Prover | an argument written inline as an element read (self.f(self.place[v])) goes through rules_element_read as "every element", not the pair rule's instance; bind it with let to get the instance.`
7. **Same work area:**
   - `Fact: Ledger and bounds proofs | the round loop is the loop over bp_rules_again in bounds_proven (bounds_proven.nika); derived_renote and derived_settle are in bounds_derived.nika.`
   - `Fact: Ledger and bounds proofs | work gate measured 2026-12-07 on 27ec21231: sv_sat.nika walks 2322 (baseline 1614), asks 9332 (baseline 9124), Work: green.`
   - `Fact: Ledger and bounds proofs | check --bounds packages/logic/src/sv_sat.nika takes 1m6s (2026-12-07, f0f18b48d and 27ec21231).`
