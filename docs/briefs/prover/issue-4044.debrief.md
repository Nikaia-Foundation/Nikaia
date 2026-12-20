1. **What cost the most:** I built and measured items 2 and 3 before running the tests that cover book adoption, so three test failures and a +16.9 % measurement came only after two full cycles. The NK1343 lent-arm detour in `proofs_answers.lowered` also cost a cycle.
2. **What I looked up:**
   - ADR-prover-graph-v1 D6, D8 and D9.
   - ADR-270 D19 as amended on 2026-11-30 (trace adoption).
   - ADR-369 D4 as amended on 2026-12-16.
   - How `proofs_unsearched`, `proofs_trace_adopted` and `bounds_found` work.
   - The perf baseline row for check.drive.
3. **Checks run:**
   - Useful: three cold callgrind runs of check.drive (HEAD, items 2+3, item 2 alone), the counter comparison, the test filters `book`, `locked`, `trace`, `stale` and `unproved`, and the trace-scenario repro.
   - Wasted: the first fixpoint cycle with item 3 in, and the rewrite of the cached-lowering test (dropped with item 2).
4. **One change that would have saved the most:** builder.md should say: before building a change to the prover's answers, run `nikaia test --filter book|locked|trace` on a scratch toggle, and measure check.drive on the smallest change first (item 3 alone).
5. **What the issue lacked:**
   - `wrong I7`: item 1 assumes a second walk answers sites. The found walk (`bounds_found`) answers none; `proven_for_lowering`'s walk is the only one.
   - `broke I8`: no cost limit for item 3, although the cap of 48 against perf.baseline's 2 % row was foreseeable; commit 5b1c3c3e7 had already measured a cap of 40 over the limit.
   - `rules-gap`: the issue doesn't say how D6's cheap answers interact with trace adoption (ADR-270 D19) and ADR-369 D4, which tests `a_bounds_trace_line_leaves_the_verdicts` and `a_locked_build_with_missing_entries_searches_nothing` guard.
   - `knowledge: Lowering | a let over an if/match mixing a lent param with a fresh value draws NK1343 for non-Text types.`
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | An answer given without a book entry changes a book-only walk's path, so its trace isn't adopted and the walk searches again (rules too); check NIKAIA_BOUNDS_COUNT book.search on the Pair program of a_bounds_trace_line_leaves_the_verdicts.`
   - `Fact: Lowering | `let x = if c { lent_param } else { Fresh }` draws NK1343 for enums, structs and Vec; choose inside a callee or use `let mut x = p; if !c { x = ... }`.`
   - `Fact: Core | Restoring the tree after an uncommitted lower-std also needs the nikaia.proofs books reverted, since they keep the entries searched in the meantime and lowered files read them.`
7. **For the next builder in Ledger and bounds proofs:**
   - `Fact: Ledger and bounds proofs | Measure: cold callgrind `NIKAIA_CACHE_DIR=$(mktemp -d) valgrind --tool=callgrind target/fast/nikaia check --bounds scripts/drive.nika`; at HEAD 87f48d12f (2026-12-20, fast profile) 37,595,354,050 Ir.`
   - `Fact: Ledger and bounds proofs | most_facts 48 asked once (no most_facts_again) costs 43,951,048,495 Ir on that measure, +16.9 % (2026-12-20, wip/issue-4044 a8ce771ee).`
   - `Fact: Ledger and bounds proofs | The cheap tier on unsearched questions alone is flat: 37,591,994,473 Ir (2026-12-20, wip/issue-4044 without the bounds_walk.nika change).`
   - `Fact: Ledger and bounds proofs | Key files: proofs_answers.nika (proofs_ask_normal, proofs_unsearched, proofs_trace_adopted), bounds_walk.nika (most_facts, bounding_proves_asked), packages/logic/src/sv_ask.nika.`
