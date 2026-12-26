1. **Most time:** two re-proving cycles of about 13 min each. The second was needed only because the new compiler repeated a stale `proved` until I raised `WALK_VERSION`. Next was following an NK1300 in my own probe that turned out to be by design.
2. **Looked up:** the `WALK_VERSION` rule (ADR-prover-loops-v1 D19) and which versions other queues had taken; the checker's `failure_leaves` and `fallible_loops`; ADR-369 D2/D3 on when a type's rule is a fact.
3. **Checks:** the probe, `nikaia test --known`, new tests on old and new binary, `--filter rule` in both settings, the other `.asserts`/`.bounds` goldens (341), Rust `it` modules (189), clippy, fmt, warnings, pre-push, and `check --locked` on one file each in 11 places. Wasted: a first package loop that called `nikaia check` without a file and checked nothing, and a commit dry run whose hunks I had filtered out.
4. **One change:** say in builder.md's cycle: "a change to the walk's files raises `WALK_VERSION` before the first `lower-std`; look at the other queues for the next free major."
5. **Issue:** `complete`. `knowledge: Ledger and bounds proofs | The checker already records where a failure leaves a function (`failure_leaves`, `fallible_loops`), so the prover asks it and does not guess from the callee.`
6. **Traps:**
   - `Fact: Core | nikaia check needs a file argument; a loop over package directories without one checks nothing.`
   - `Fact: Ledger and bounds proofs | A soundness fix in the walk shows no effect in --bounds until WALK_VERSION's major is raised, because kept walks in the user cache are trusted across compilers.`
   - `Fact: Ledger and bounds proofs | When one method can leave with its type's rule broken, the rule is no fact at any other method's entry (ADR-369 D3), so an NK1300 in an untouched method may only follow from that one.`
7. **Same area:**
   - `Fact: Ledger and bounds proofs | A type's rule before a failing call: claims are placed in type_rules.nika (tr_calls_here, tr_before_steps, tr_leaving), kept or dropped in prover_walk.nika (prover_block, prover_may_leave), and fed by prove_run.nika (ProveFailures).`
   - `Fact: Ledger and bounds proofs | Measure with nikaia check --asserts FILE (each claim and its reason) and --bounds; a cycle that re-proves std took about 13 min (2026-12-25, run of cbbe7aba).`
   - `Fact: Ledger and bounds proofs | Still open: tr_calls_nested and tr_calls_nested_in skip blocks inside a call's argument, an assignment's value and a return's value (2026-12-25, cbbe7aba, reported as Found).`
