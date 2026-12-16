1. **Most time:** each `lower-std` pass re-proved std for about 13 minutes, because another agent's uncommitted `bounds_walk.nika` was in the tree. Before compaction, a `nikaia check` on one compiler file checked the whole package for more than 10 minutes and had to be killed.
2. **Looked up:**
   - The `BoundsRule` kinds and where index rules are proposed, proved and given (`rules_candidates`, `rules_position`, `rules_give`).
   - D14: a `pub` method gets no derived precondition, so the test's methods had to be private.
   - How a `.bounds` test is blessed.
   - How the lowered digest is checked.
3. **Checks run:** the probe; the old binary on the new tests; the cycle; bless; 137 found-rule `.bounds` tests with both settings; sv_sat `--bounds` and its trace; clippy, fmt and pre-push. The wasted ones were the first test run with `pub` methods and the `check` of the whole compiler package.
4. **One change:** builder.md should say that when another agent's lowered file is uncommitted, the staged `lowered.rs` needs the digest pre-push prints for the staged set (`git hash-object` + `update-index --cacheinfo`), and the file goes under `Partial:`.
5. **What the issue lacked:**
   - `wrong I7`: the Done-when assumed D15 gains sv_sat lines 345-347, 361 and 369. The trace shows that no rule bounds `assign`'s literal sources (`arena`, the watch lists).
   - `broke I5`: there was no trace output for the sv_sat sites, which would have shown this before building.
   - `knowledge: Ledger and bounds proofs | a .bounds test of a D11 derivation needs private methods, since D14 derives nothing for pub ones.`
6. **Traps for the next builder:**
   - Fact: Core | `nikaia check FILE` on a file under `crates/nikaia-std/src/compiler/` checks the whole package (more than 10 minutes); read refusals from the first `lower-std` pass instead.
   - Fact: Lowering | with another agent's lowered file uncommitted, the working-tree `LOWERED_DIGEST` is wrong for your staged set; stage the digest `pre-push --only lowered-digest` prints, with `lowered.rs` under `Partial:`.
   - Fact: Ledger and bounds proofs | a `.bounds` test that checks a D11 derived precondition must use private methods (D14 exempts pub ones).
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | an index rule now carries `times`/`plus` (end `c*b.len()+d`, D15); its candidates come from `rules_ends` in `bounds_rules.nika` (2026-12-05, 32ec7a33).
   - Fact: Ledger and bounds proofs | `cd packages/logic && nikaia check --bounds src/sv_sat.nika` gave 159 indexes, 82 proved; 132 operations, 70 proved, in about 40 s (2026-12-05, 32ec7a33 build).
   - Fact: Ledger and bounds proofs | `--bounds-trace sv_sat.nika:345` lists the type's found rules: there is no length rule over `value`, and no rule bounds `arena` or the watch lists (2026-12-05, 32ec7a33).
