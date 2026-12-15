1. **Most cost:** little. Finding that the fix had already landed under #3105 took about 4 turns: `where.nika`, then a grep for `bits_result_name`, then reading `loop_bits`. Before that, two turns went on probe mechanics: `probe.nika` refused my scratchpad path, and `or` failed to parse where `||` was needed.
2. **Looked up:** where `shift_facts` and `loop_bits` are and which commit added them. The decision comment says the literal probe "is already proved on develop" but doesn't name d16974b8d or say the general case was built too.
3. **Checks:** the probes on HEAD's build, a `d / 2` twin to show the test tells the readings apart, the new test with `--both-settings`, `pre-push`, and the commit dry-run. Nothing was wasted. There was no fails-before run because no binary older than d16974b8d exists.
4. **One change:** a driver step that, before queuing, runs a decision issue's *To build* against `git log --grep` for the names it lists (`shift_facts`, `#3105`). It would have flagged this issue as pinning only.
5. **What the issue lacked:**
   - `wrong I7`: the traced cause ("`lin_term_in` has no `Shr`", "`loop_whole_let` follows only a declared or cast whole number") no longer held. `bits_result_name` and `loop_bits` handle the shift since d16974b8d, under #3105.
   - `broke I13`: the decision comment's *To build* orders a change that had already landed under #3105, and doesn't name that commit.
   - `knowledge: Probes | scripts/probe.nika --file takes only a path below the working directory; run a scratchpad probe with target/fast/nikaia run FILE from the scratchpad.`
6. **Traps for the next builder:**
   - `Fact: Probes | Nikaia's logical or is ||, not or; "if a or b" is a parse error ("Expected { here").`
   - `Fact: Core | target/bins keeps only the last few HEAD binaries, so a fails-before run for a fix older than them is impossible without a rebuild; a twin probe that must be refused (d / 2 for d >> 1) shows what the test tells apart.`
7. **Same work area:**
   - `Fact: Ledger and bounds proofs | The loop walk reads x & c and x >> k (k in 1..=62) as fresh names in prover_loops.nika loop_bits, with mask_facts and shift_facts from prove_terms.nika; the straight walk does the same in prover_walk.nika near line 2396 (since d16974b8d, under #3105; seen 2026-12-06 at c7b8cec8b).`
