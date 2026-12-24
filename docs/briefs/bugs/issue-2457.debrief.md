1. **Most cost:** the cause had three layers, and each showed up only after a full cycle (about 5 cycles in total). The fix to `bounding_leave` was not enough; next the if/else join dropped `i`; next each branch's own snapshot (`i#1`, `i#2`) lost `start == i`. I found the last one only when I wrote a straight-line probe with a goal after the join. A collecting loop walk prints no trace.
2. **Looked up:** how `.bounds` expectations are compared (spec 30-nikaia-tooling §14.1). `nikaia test --filter` only runs the compiler's own test blocks, and `run` refuses a test program. That `nikaia.proofs` is tracked and should be committed when I caused the change.
3. **Checks:** cycles, probes c1 to c5, and a script comparing all 186 `.bounds` files (cheap, and it caught the one changed expectation). Filtered tests, `test --std --filter bound`, pre-push. Wasted: the first `test --filter` runs without `--project` and without `--std`, and the c3 `assert` probe. The assert checker is a separate path, so its NK1300 told me nothing about the facts.
4. **One change:** builder.md should say how to see the facts at a point a loop's collecting walk passes: put a goal (an index such as `bs[i - j - 1]`) right after the statement in a loop-free copy, then `--bounds-trace` that line.
5. **What the issue lacked:**
   - `wrong I7`: it said the plain `i = j + 1` shape is proved; on c670e4a3c it gave 1 index, 0 proved. It suspected `bounding_loop_invariant`; the cause was `bounding_leave` plus `bounding_if_join` and the per-branch snapshots.
   - `knowledge: Ledger and bounds proofs | a fact a collecting walk loses is seen only through a loop-free copy of the turn's body with a goal placed after it.`
6. **Facts:**
   - `Fact: Ledger and bounds proofs | each branch of an if renames a changed name to its own snapshot (i#1, i#2), so a fact over the pre-if value survives the join only through a snapshot taken before both branches (bounding_if_leaves, #2457).`
   - `Fact: Core | a negative literal match arm (-1 =>) is a parse error ("Expected } here, but found -"); write an if chain.`
   - `Fact: Core | nikaia test --project tests/compiler --filter NAME runs one test program; nikaia test --std --filter X runs the compiler's own test blocks.`
7. **Work area:**
   - `Fact: Ledger and bounds proofs | key file crates/nikaia-std/src/compiler/bounds_walk.nika: bounding_leave, bounding_leave_by_bounds, bounding_if_leaves, bounding_if_join, bounding_hull_join.`
   - `Fact: Ledger and bounds proofs | every .bounds file is checked in minutes, without the suite, by comparing each tests/compiler/tests/*.bounds against the check --bounds section for its program, run from tests/compiler with the " - written without…" tail cut; 186 files, 1 difference, 2026-11-23, commit 47a26173.`
