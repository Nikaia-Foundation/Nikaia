1. **Most time:** waiting on builds. Two full cycles ran because `pre-push`'s `walk-version` step (a `bounds_*.nika` raise) appeared only after the first build. Finding the cause took about 8 turns, mostly because the issue pointed at `bounds_*.nika`.
2. **Looked up:** where NK1207 "every time it is reached" is emitted (`prover_walk.nika`, `prover_refuted_check`). Also the helpers `changes_length_in_expr` and `check_visit_children`, `holes_of` and its stable ids, the `WALK_VERSION` x/y rule, and that `commit.nika` refuses a report outside the repo.
3. **Checks:**
   - Run: probe matrix (5 shapes) on old and new binaries, `nikaia test --known`, `--filter` on both tests with `--bless-stderr`, fails-before on `$NIKAIA_OLD`, `pre-push` twice, clippy, `cargo fmt`, fixpoint build.
   - Wasted: the first `pre-push`. It stopped only on `walk-version`, which a rule known up front would have avoided.
4. **Biggest saving:** builder.md should say that any change to the prover's walk files (`prover_*.nika`, `prove_run.nika`, `bounds_*.nika`) needs a `WALK_VERSION` raise in `bounds_proven.nika`, made before the first build cycle.
5. **What the issue lacked:**
   - `wrong I7`: the suspected `bounds_*.nika` was the wrong place. The refusal is `prover_walk.nika`'s `prover_unwritten_check`, which asks against the facts at the statement's start.
   - `knowledge: Core | NK1207 "shown false" comes from the prover (prover_walk.nika), not from the bounds walk (bounds_walk.nika), which only proves.`
6. Fact: Core | A change to the prover's or bounds walk's files needs `WALK_VERSION` in `bounds_proven.nika` raised (x if a kept walk may now be wrong, y if it only proves more), or `pre-push`'s `walk-version` step is red; it touches a `bounds_*.nika`, so plan the longer `lower-std`.
   Fact: Core | `commit.nika` refuses a report outside the repository (`Outside(...)`); put step reports under `docs/briefs/<lane>/`.
7. Fact: Ledger and bounds proofs | The prover asks a statement's index checks in `prover_unwritten_check` (`prover_walk.nika`) against the facts at the statement's start; `prover_follow_lengths` updates list lengths only after the statement, and `prover_reshaped_reads` (since ba8e491c, 2026-12-19) marks the reads an earlier part of the same expression may have reshaped.
   Fact: Ledger and bounds proofs | `WALK_VERSION` is 8.0 since ba8e491c (2026-12-19).
