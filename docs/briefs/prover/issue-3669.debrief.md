1. **Most time:** waiting on two build cycles. The second came only because `pre-push`'s `walk-version` check asked for a `WALK_VERSION` raise in `bounds_proven.nika`, and that file re-proves std. Doing the raise in the first cycle would have saved one. Smaller costs: `nikaia fmt` rewrote about 400 of other people's lines (I restored HEAD and re-applied my edit), and `--bless-stderr` created a `.stderr` I didn't want for a sibling test.
2. **Looked up:** how lambdas are tallied (`bounds_body.nika`, `Ask::*`), and that a `mut` list takes a length precondition only when `changes_length_in` says the body keeps the length (`prover_walk.nika`, the #3010 comment). The brief could have named both.
3. **Checks run:** old-binary probes of 4 shape files, a fails-before run on `$NIKAIA_OLD`, the 73 `raw::` tests, `pre-push` (expectations over 929 tests), `--only walk-version/fmt/lowered-digest`, clippy. Wasted: `--bless-stderr` over three filters at once, which made an unwanted `.stderr`.
4. **Change to builder.md:** "a change to a walk file (`prover_*`, `bounds_*`) raises `WALK_VERSION` in `bounds_proven.nika` in the same cycle" would have saved one full cycle.
5. **What the issue lacked:**
   - broke I5: no runnable probe with its output.
   - rules-gap: it didn't say that an `if` branch or a loop body holding the hand-over was unsound too, the same cause.
   - wrong I3: *To build* 3 asks for `buf[0] == 1` to be unproved, but the prover never reads element comparisons, so the test proves nothing there.
   - knowledge: Ledger and bounds proofs | a hand-over counted as a length change also drops the `mut` parameter's caller-derived length precondition.

6. Traps the next builder will meet:

Fact: Ledger and bounds proofs | Changing `prover_walk.nika` or `bounds_body.nika` makes `pre-push`'s `walk-version` red until `WALK_VERSION` in `bounds_proven.nika` is raised (x when the walk proves less); raise it before the first `lower-std`, since `bounds_proven.nika` re-proves std.
Fact: Tests and the gate | `--bless-stderr` with several `--filter`s writes a `.stderr` for any filtered test that only warns; bless a new test alone.
Fact: Core | `nikaia fmt` on `prover_walk.nika` and `bounds_body.nika` rewrites hundreds of untouched lines at HEAD a1eec4948 (2026-12-18), so format your own lines by hand there.

7. For the next builder in this work area:

Fact: Ledger and bounds proofs | A place handed to `raw::address_mut` is ended in three spots: `prover_pointed_here` (statement, `unsafe` block, lambda) and `prover_changes_here` in `prover_walk.nika`, and `tally_here`'s `Ask::Assigned`/`Ask::Changes` in `bounds_body.nika` (commit e1735aeb, 2026-12-18).
Fact: Ledger and bounds proofs | The cycle after a `WALK_VERSION` raise (`lower-std`, build, `lower-std`) finished in one background run with no `.nika` refusals (2026-12-18, e1735aeb).
