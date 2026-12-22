1. **What cost the most:** waiting on builds. That was three cycles of `lower-std` and build: the fix, the fixpoint check, and one more after pre-push's `walk-version` check asked for a `WALK_VERSION` raise. The `nikaia fmt` detour also cost two turns: it reformatted two whole files, so I reverted them and reapplied my edits.
2. **What I looked up:** where `ProverOutside` and `OutsideProof` are built and how `prove_outside` settles its rounds. I also had to find that pre-push has a `walk-version` check, and how the earlier #2919 test records its `.stderr` (written from `nikaia check` run inside `tests/compiler`; `--bless` does not create it).
3. **Checks run and wasted:**
   - Ran: the probe on both binaries, the new test on old and new, the #2919 test, clippy on `nikaia-compiler`, pre-push (all steps, then `walk-version` and `lowered-digest` alone), and the fixpoint comparison.
   - Wasted: the first fmt pass on all three files, and the first `--bless` run, which wrote no `.stderr`.
4. **The change that would save the most:** builder.md could say that a change to the prover or walk files must raise `WALK_VERSION` in `bounds_proven.nika` before the first cycle. That would have saved one full cycle.
5. **What the issue lacked:**
   - `wrong I7: the suspected prover_start is correct (a "" start of -1 is right); the gap was that raw_sink_may_be_empty and OutsideProof::starts_nothing do not recognise calls.`
   - Otherwise the issue was complete: the probe, the ADR item and the settling check were all there.
6. **Traps the next builder will meet:**
   - Fact: Core | An edit to prover_calls/prover_walk/prove_run.nika turns pre-push's `walk-version` red until `WALK_VERSION` in bounds_proven.nika is raised (x for soundness), so raise it before the first lower-std.
   - Fact: Core | `nikaia fmt` rewrites all of prover_calls.nika and prover_walk.nika (HEAD 9db72707a is not in its style), so format a copy and keep only your own hunks.
   - Fact: Probes | A test's `.stderr` is not written by `nikaia test --bless`; write it with `nikaia check tests/NAME.nika 2> tests/NAME.stderr` from `tests/compiler`.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | The raw-sink start logic sits in prover_calls.nika (`prover_start`, `OutsideProof::first_part`/`starts_nothing`/`ends_empty`, `ProverOutside`) and prover_walk.nika (`raw_sink_first_part_seen`, `raw_sink_may_be_empty`); `prove_outside` in prove_run.nika repeats rounds until each set settles (526dc6f4, 2026-12-19).
   - Fact: Ledger and bounds proofs | After a prover edit, a cycle of lower-std, fast build and lower-std, plus the expectations step (941 tests), all finished without errors (526dc6f4, 2026-12-19).
