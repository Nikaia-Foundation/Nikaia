1. **Most cost:** finding where the allocations come from. callgrind gives only direct callers, so I wrote my own awk scripts (callers, callees, inclusive counts) before choosing any site. The cuts I made after that were small and spread over many sites.
2. **Looked up, could have been handed:** how the issue counted 1,073,539 allocator calls; that every `Text` clone and every `f"..."` allocates; that `String` has no `clear`; and the lower-std keep-plan defect that rules out the `_into` form in `emit_walk` and `check_visit_stmt`.
3. **Checks run:**
   - callgrind baseline and after-run
   - the lower-std / build / lower-std cycle, twice
   - a fixpoint check
   - `test --std` (155 passed)
   - two filtered `tests/compiler` runs (11 and 325 passed)
   - pre-push and the commit dry run

   Wasted: the first cycle, which died on `String.clear` (NK1171). The edit was in a `bounds_*.nika` file, so that cycle risked a full re-prove of std for a saving of about 6k calls.
4. **Change that would save the most:** the issue should hold its measure as a script, the exact command plus the counting method, so builders compare like with like.
5. **What the issue lacked:**
   - `broke I5`: "at most 800,000 direct allocator calls" names no counting method. I count 1,469,141 calls to `__rust_alloc` at f0fc69db; the issue says 1,073,539 at dac6404f.
   - `rules-gap`: the issue does not say whether 800k is reachable without shared or lazy prover sets, which is a design decision. `BTreeSet<Text>` clones alone are about 155k calls.
   - `knowledge: Lowering | in a tools/compiler .nika, every f"..." and every Text clone is one heap allocation, while str.find with a literal allocates nothing.`
6. Traps the next builder will meet:
   - `Fact: Core | String has no clear() (NK1171), so a reused text buffer cannot be written.`
   - `Fact: Lowering | an _into helper taking mut out: Vec[ref Expr], called with match-bound values, gets __keep from lower-std and fails in rustc, so emit_walk and check_visit_stmt keep their list-returning form.`
7. For the next builder in this area:
   - `Fact: Performance | measure: valgrind --tool=callgrind target/fast/nikaia check --bounds scripts/gate.nika, then sum calls= to __rust_alloc per caller; 2026-12-05 at 0b10bb7b: 1,390,224 calls, 884,421,589 Ir (898,872,750 Ir and 1,469,141 calls at f0fc69db).`
   - `Fact: Performance | sites left at 0b10bb7b (2026-12-05): BTreeSet<Text> clone_subtree 155k (ProverScope::clone, prover_outside_block, outside_fills_block, ProverWhere::inside), list::grown<i64> 89k, Text::write_str 83k, Ty::clone 79k, visited_in_expr'2 32.5k.`
