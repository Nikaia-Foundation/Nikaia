1. **Most cost:** working out why the loops at prover_walk:9255 and threads:439 still lent under `lower-std` when my standalone probes passed. I went through about 10 probe variants before I found the sibling-list cause. The builds took a long time too: two cycles of about 10 minutes each, plus about 9 minutes for the yaml and logic package tests.
2. **Looked up:** the text of ADR-views-v5 D34 (does `let mut` count?), and how D34 is built (`a_list_viewed_after`, `check_function_kept_params`). I also had to find out that a removed `mut` gives a warning, and that `nikaia check FILE` on a compiler file checks the whole package (2.5 min) but not test blocks.
3. **Checks:** two lower-std/build cycles, the four `for_takes_*` tests, the yaml and logic package tests, pre-push and the commit dry runs. Wasted: the first cycle (two sites lent) and the single-file and project copies of the threads test, which all passed and explained nothing.
4. **One change:** the issue's site list should say how each site is used, not just its line. Better, the issue's author should drop `.drain()` once and run `lower-std` and the package tests, then list the sites that still lend as known exceptions. That would have saved the first cycle and most of the probing.
5. **What the issue lacked:**
   - `broke I7`: "12 of them drain a `let` at its last use, which D34 takes" was a claim nobody had run. 4 of the 12 still lend, and only 1 of those is the item-2 case (a callee that keeps only by inference).
   - `rules-gap`: the issue's probe was a grep. It never checked that removing `.drain()` builds at each site.
   - `knowledge: Core | nikaia check of a crates/nikaia-std/src/compiler file checks the whole package (2.5 min) and skips test blocks; only lower-std checks those.`
6. Traps for the next builder:
   - Fact: Core | `nikaia fmt` of a compiler `.nika` now rewrites hundreds of unrelated lines (fmt changed in 074fd9010 and the tree was not re-formatted), so keep only your hunks.
   - Fact: Probes | A D34 shape that passes alone can still lend in the tree: a sibling list pushed the same names (fixed in 86b6721d), a callee in another package, or a field handed out of an element.
   - Fact: Core | The `packages/logic` test "refuted by the GCD test" overflows its stack in a fast build on develop at 4e7c00dc3 (2026-12-14).
7. Facts for the next builder in this area:
   - Fact: Ledger and bounds proofs | D34's take decision for a non-text list is `check_core_stmt_a_name_handed_whole` (check_core_stmt.nika); for a text list it is `a_taking_text_walk` and `a_list_viewed_after` (check_takes.nika); both are probed fastest with `nikaia check` on a scratch file.
   - Fact: Ledger and bounds proofs | `nikaia test` in `packages/yaml` rewrites its contracts, derived, lock and proofs files, and in `packages/logic` its `nikaia.lock`: commit only the ones your source change caused.
