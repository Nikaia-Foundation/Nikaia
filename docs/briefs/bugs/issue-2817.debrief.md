1. **Most turns:** peeling back the causes one at a time. Each fix uncovered the next unproved call in `fast.nika`, and I found three causes in sequence: `Mask::first` under `??`, a loop guard read part by part, and loop facts lost after an `if`. Reading `prover_loops.nika` and `prover_walk.nika` to learn how loop records and the turn and exit conditions work also took many turns.
2. **Looked up:** how the prover finds loop invariants (ADR-361 D5, `loop_record` and `loop_candidates`), that a std ensures without `result == null ||` is said of the number the option holds (ADR-377 D7), `claim_term` against `claim_parts`, and that `nikaia run` refuses a file in `tests/compiler/tests`, so `nikaia test --filter` is the way.
3. **Checks:** reduced probes through `v.sh` with `check --asserts`; both new tests run with `--both-settings`; clippy; `lower-std` and its fixpoint; pre-push; the dry run of `commit.nika`. Wasted: one probe broken by `\&\&` escaping, one that put `assert(...)` inside `assert(...)`, and a first try of each test without `throws` on `main`.
4. **Change that would have saved the most:** when a run reports NK1300 against a bench, the issue should list *every* unproved site with its line (`check` prints them all at once), split into one reduced probe per site. I would have seen three separate causes at the start instead of one by one.
5. **What the issue lacked:**
   - `broke I5`: the Found named only "no longer builds", with no failing lines and no reduced probe per refused claim.
   - `rules-gap`: no rule asks for the last commit at which the bench still built. Bisecting was impossible because the history starts on 2026-11-15.
   - `knowledge: Ledger and bounds proofs | a std ensures without `result == null ||` is read of the option's number only in the bounds walk, not in prover_found_facts, until 0a351523.`
6. Traps the next builder will meet:
   - `Fact: Ledger and bounds proofs | facts a loop inside an `if` branch proves are lost after the join (forget in prover_scope.nika drops the LoopRecord), so `if c { while ... }; assert(...)` is refused.`
   - `Fact: Core | `x ?? text.clone()` on a view of a String draws NK1185; write `?? text`.`
   - `Fact: Core | a tests/compiler program that prints needs `fn main() throws` (NK2605).`
7. For the next builder in this area:
   - `Fact: Ledger and bounds proofs | loop invariants: prover_loops.nika loop_record, loop_record_of (turn condition against way_out exit), loop_candidates; probe with `nikaia check --asserts FILE`, which prints each assert's invariant.`
   - `Fact: Ledger and bounds proofs | benches/brc/fast.nika at 0a351523 (2026-12-01): 3 unproved calls, lines 143 (slot_of in run), 174 and 178 (run in scan).`
