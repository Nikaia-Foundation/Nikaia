1. **Most cost:** working out where the clones come from in callgrind. `--tree=caller` cut the `ProverScope::clone` block off at the default threshold, so I had to switch to `--tree=both --threshold=100` and write an awk extractor for each function's callers. Second: telling which `if`s actually join their arms. That took comparing `prover_join` calls (534) with `prover_join_arms` calls (162).
2. **Looked up:** the fields of ProverScope and that `rebind` removes names from almost all of them. Also the OutsideProof save/restore code, how `nikaia test --filter` takes several filters, and that `lower-std` rewrites `nikaia.proofs`, so it belongs in the commit.
3. **Checks run:** the build and `lower-std` cycle once plus one fixpoint build; `check --bounds scripts/gate.nika` compared with the base output; callgrind on base and new; the five filters with `--both-settings` (495 tests); `test --std`; `cargo fmt`; pre-push. Nothing was wasted. The extra fixpoint build was a no-op (0.07 s).
4. **Change that saves the most:** builder.md could give the callgrind recipe for a caller split: `callgrind_annotate --tree=both --inclusive=yes --threshold=100`, then take one function's block, whose `<` lines are its callers with call counts.
5. **What the issue lacked:**
   - `wrong I7`: the cause, "the copy is only added to and thrown away", is false for 162 of the 534 `if`s that reach the join. There both arm scopes are alive at once, with names removed by `ProverScope::rebind`.
   - `rules-gap`: the issue did not give the count of scope write sites (about 195 in `prover_walk.nika`), which decides whether a trail fits one run.
   - `knowledge: Lowering | lower-std re-proves a changed compiler .nika and rewrites crates/nikaia-std/src/compiler/nikaia.proofs, which goes into the same commit.`
6. **Traps for the next builder:**
   - Fact: Core | `nikaia test --filter X` can be given several times; a test runs if its name holds any of them.
   - Fact: Core | Wait for a background cycle with `tail --pid=<pid> -f /dev/null` in one foreground call, not repeated polls.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Measure with `valgrind --tool=callgrind target/fast/nikaia check --bounds scripts/gate.nika`. On 2026-12-06, at dd9082cb8, that run gave 855,728,482 Ir and 164,540 allocations from clone_subtree<Text,Set|i64|Text> (base 11cc0773e: 862,304,157 Ir, 189,928 allocations).
   - Fact: Ledger and bounds proofs | On 2026-12-06 at dd9082cb8, ProverScope::clone ran 1,446 times (8.50M Ir inclusive): 1,068 at if/match arms, 162 joins with both arms alive, the rest (prover_for, prover_calls_in, prover_a_call, prover_block) thrown away.
   - Fact: Ledger and bounds proofs | Copies still left after dd9082cb8 (2026-12-06): `outside_fills_block`/`outside_fills` make 3,696 set copies (1.30M Ir), and `ProverWhere::inside` copies params 2,220 times (0.56M Ir).
