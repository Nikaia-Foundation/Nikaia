1. **What cost the most:** fixing my test's ADR citation. I copied `D32` from the older #1757 test. Since the 2026-11-29 merge into `adr-prover-found-facts-v1`, that decision number no longer exists. pre-push failed on it, and I spent about 5 turns finding where the "result has a floor of -1" rule lives now (ADR-prover-walk-v1 D8). Second was finding the bounds report: `check --bounds packages/logic` fails with "Is a directory"; it takes a file.
2. **What I looked up:** the ADR numbers after the merge, how to call `check --bounds` on a package, and how `.bounds` files are recorded (`touch NAME.bounds`, then `test --bless`). The brief could have said that #1757 had already built the fact.
3. **Checks:** the probe matrix (4 shapes plus the issue's exact shape), `check --bounds` on sv_simplex (28 s), the two tests under both settings, pre-push twice, and the commit dry-run. Wasted: the first pre-push and the first wrong `--bounds` call. No build was needed.
4. **One change that would save the most:** have the driver look for an existing test of the issue's shape (`git log --grep` on the topic, or a test name containing the probe's words) and write "already built by commit X" into the brief. This issue was filed a week after its fact landed.
5. **What the issue lacked:**
   - `wrong I7`: it says the walk can only state one linear range, so "-1 or an index" needs a disjunction. In fact #1757 states it as `result < len` plus a floor of `-1`, and it already proved.
   - `broke I5`: the issue's probe was not run on develop when the issue was filed; it would have passed.
   - `knowledge: Probes | the "result < len, floor -1" fact for a "-1 or a position" search was built under #1757; a probe of that shape proves today`.
6. **Traps:**
   - `Fact: Core | ADR decision numbers changed when ADRs 306/385/391/395/396 were merged on 2026-11-29; a citation copied from an older test (e.g. "D32") fails pre-push adr-refs, and a whole-number result's interval is now ADR-prover-walk-v1 D8.`
   - `Fact: Probes | nikaia check --bounds takes one .nika file and reports its whole package; a directory argument fails with "Is a directory (os error 21)".`
   - `Fact: Probes | a new test with a .bounds file is recorded by creating an empty NAME.bounds and then running nikaia test --filter NAME --bless in tests/compiler.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | target/fast/nikaia check --bounds packages/logic/src/sv_simplex.nika takes 28 s wall; on 2026-12-05 at be811eabc sv_simplex had 417 indexes with 150 proved and 143 operations with 67 proved.`
   - `Fact: Ledger and bounds proofs | bounding_followers (ADR-361 D13, #1516) in bounds_walk.nika is called only from bounding_for; a while loop's "-1 or the counter" local stays checked (sv_simplex 1672/1680/1682, be811eabc).`
