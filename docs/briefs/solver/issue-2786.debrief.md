1. **Most time:** waiting on builds. Two `lower-std` cycles that re-prove std (about 7 and 10 minutes) and one callgrind pair (about an hour, old and new run side by side). The logic package tests also took 8.5 minutes, and the ledger check ran past the foreground timeout.
2. **Looked up:** where the rules walk lives (`rules_holding_why`, `rules_give`, `bounding_hold`, `rules_exit`). Also that arena terms are not interned, so fact ids are unique, and that `.to_vec()` on a slice is not available. The brief could have named those functions.
3. **Checks:** the most useful was the experiment of raising `most_held` in the lowered `.rs` and rebuilding without `lower-std` (30 s build), which proved the cause at once. The batch-size experiments reused the same trick. The gdb samples told me only what I expected (checking walks dominate), so they were mostly wasted. Nothing else was.
4. **One change:** builder.md should say that a constant can be tried by editing the lowered `.rs` and doing a plain `cargo build`, then restoring the file by name. It is the cheapest way to try a cap or policy in `bounds_*` and avoids a 10-minute re-proving cycle per try.
5. **What the issue lacked:**
   - `rules-gap`: the decision asked for a callgrind count but gave no budget for an increase, so a doubling is reported rather than judged.
   - `knowledge: Prover | rules_holding gives every candidate of a type to one checking walk, so a type with many list fields (SvSimplex: 1414 candidates) loses rule facts to the 256 cap unless they are protected (BoundsWalk.rule_given).`
6. **Traps:**
   - `Fact: Prover | A checking walk's cost grows with every rule that survives round 0, so a fix that keeps more found rules multiplies later rounds' walks: measure check --bounds packages/logic before and after.`
   - `Fact: Lowering and lower-std | Running a package's tests rewrites its nikaia.lock with unrelated crate-version drift: leave the lock out of the commit, and commit only nikaia.proofs and nikaia.contracts.`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | Found-rule checking: rules_holding_why, rules_round and rules_batch (half of most_held) in bounds_rules.nika; rule facts are protected from the cap by rules_hold and BoundsWalk.rule_given (bounds_walk.nika bounding_hold).`
   - `Fact: Ledger and bounds proofs | check --bounds packages/logic/src/main.nika, callgrind Ir: 327.5 G at 58377be92, 659.7 G at b8527c08 (2026-12-05); wall 28 s -> 99 s; sv_simplex 150 -> 191 indexes proved.`
   - `Fact: Ledger and bounds proofs | lower-std re-proving std took 98 s with the old walk and 271-289 s with b8527c08's (2026-12-05, 4 cores).`
