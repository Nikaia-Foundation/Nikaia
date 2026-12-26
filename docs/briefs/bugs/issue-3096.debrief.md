1. **What cost the most:** the two callgrind runs on packages/logic, about an hour each. Before compaction, a 600 s foreground wait also timed out and moved to the background, where its 10-minute cap killed it. The real job was not affected.
2. **What I looked up:** that `ProofsThread` is `thread_local` in `crates/nikaia/src/proofs.rs:105`, so every cache is per worker. Also how `proofs_ask_as`, `proofs_ask_normal` and the `normals` table (#3030, 5df9ad2b0) fit together, and that `t.known` already is the issue's way B.
3. **Checks:**
   - Ran: lower-std, the build and the fixpoint check; the compiler tests filtered on book, locked, walk and trace; pre-push; `cargo fmt --check`; the before and after callgrind runs.
   - Wasted: the first foreground wait and the copy of `$NIKAIA_OLD`, which I removed again.
4. **One change that would save the most:** the brief should quote the latest profile of the hot path (the inclusive Ir of each callee of `proofs_ask_as`). The issue's split came from before #3030 and pointed at the wrong cost.
5. **What the issue lacked:**
   - `wrong I7`: the issue puts the cost in a 2.6 % `proofs_known` tail. On c0268e016 that tail is 0.07 %, and the repeat cost is `proofs_normal` on questions the book has no entry for (9.16 %).
   - `broke I5`: the issue gives no measured callee breakdown on today's develop (it was measured before #3030).
   - `knowledge: Ledger and bounds proofs | the proofs caches (known, normals, trail) live on a thread_local ProofsThread, so a repeat on another worker is never caught by them.`
6. Fact: Ledger and bounds proofs | `t.known` caches only questions the book answers (read success or search found an entry), so a question with no book entry, the most common case in a walk, is normalised on every ask unless another table holds it.
7. **For the next builder in this area (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | Measure: `git archive` packages/logic to the scratchpad, `rm -rf target`, then `valgrind --tool=callgrind nikaia check src/main.nika` (about 1 h).
   - Fact: Ledger and bounds proofs | 2026-12-14, c0268e016, logic: 637,350,521,829 Ir. `proofs_ask_as` 81.97 G (311,330 calls), `proofs_normal` 58.4 G (205,757), `lg_normal_of` 45.7 G, `proofs_read` 9.9 G (49,689), `proofs_written` 7.18 G, `proofs_known` 0.44 G.
   - Fact: Ledger and bounds proofs | 2026-12-14, 9b450c7f, logic: 627,743,938,163 Ir, `proofs_normal` 171,099 calls (48.7 G). Most of these are a question's first ask on its thread; a table shared across threads would save at most about 1.7 % more.
